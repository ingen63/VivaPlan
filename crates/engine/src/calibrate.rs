//! #100 and #101: Suggested values for «Monte Carlo (parametrisch)» from the annual returns of the investment strategy.
//!
//! - **Stocks (#100):** From the whole annual series of the stock index (not only the years in common with the
//!   bonds). Degrees of freedom (6) and the spread of the jump size (15 %) stay fixed. For every combination of
//!   jump rate and jump size of a grid, μ and σ follow in closed form from the mean and spread of the
//!   annual returns; the combination whose 5 % quantile and geometric mean come closest to the series is
//!   chosen. The model's annual return is a Poisson mixture of lognormal distributions (the 252
//!   Student-t daily steps of a year are practically normally distributed together).
//! - **Bonds and inflation (#101):** Mean, spread and the 3×3 correlation (stocks, bonds,
//!   inflation) of the annual values from the same series the historical bootstrap uses. The years are
//!   independent of each other.
//! - **Inflation period (#279):** Mean and spread of the inflation and its correlation with stocks and bonds only
//!   from the years from `limits.inflationFrom` (default 1950); the war years drive the spread from 2.3 % to 5 %.

use serde::Serialize;

use crate::market::{DataSet, Freq, StockSeries};
use crate::model::ParametricParams;
use crate::montecarlo::Rng;

/// Degrees of freedom of the Student-t shocks in the suggested values.
pub const DF: f64 = 6.0;
/// Spread of the jump size in the suggested values.
pub const JUMP_SIGMA: f64 = 0.15;
/// Minimum number of years for suggested values.
pub const MIN_YEARS: usize = 10;

// ---------- Metrics of an annual series ----------

/// Metrics of annual returns; the spread as in the bootstrap (drawing with replacement, denominator n).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Moments {
    pub mean: f64,
    pub sd: f64,
    /// Geometric mean exp(mean of ln(1 + r)) − 1.
    pub geo: f64,
    /// 5 % quantile (linearly interpolated).
    pub q5: f64,
}

pub fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// Standard deviation with denominator n.
pub fn sd(x: &[f64]) -> f64 {
    let m = mean(x);
    (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

/// Pearson correlation; 0 for a constant series.
pub fn corr(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (mean(a), mean(b));
    let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = a.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = b.iter().map(|y| (y - mb).powi(2)).sum();
    if va <= 0.0 || vb <= 0.0 {
        0.0
    } else {
        cov / (va * vb).sqrt()
    }
}

/// Quantile with linear interpolation between the sorted values (like numpy).
pub fn quantile(x: &[f64], p: f64) -> f64 {
    let mut s = x.to_vec();
    s.sort_by(f64::total_cmp);
    let h = (s.len() - 1) as f64 * p;
    let (lo, hi) = (h.floor() as usize, h.ceil() as usize);
    s[lo] + (h - lo as f64) * (s[hi] - s[lo])
}

pub fn moments(x: &[f64]) -> Moments {
    Moments {
        mean: mean(x),
        sd: sd(x),
        geo: (x.iter().map(|r| (1.0 + r).ln()).sum::<f64>() / x.len() as f64).exp() - 1.0,
        q5: quantile(x, 0.05),
    }
}

// ---------- Annual return of the stock model ----------

/// Standard normal distribution (cumulative distribution function), relative accuracy about 1e-7.
fn phi(x: f64) -> f64 {
    let z = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.5 * z);
    let erfc = t
        * (-z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
            .exp();
    if x >= 0.0 {
        1.0 - 0.5 * erfc
    } else {
        0.5 * erfc
    }
}

/// Log annual return L of the stock model as a mixture: with k jumps (weight Poisson(λ)) normally distributed with
/// mean μ − σ²/2 + k·μJ and variance σ² + k·σJ².
#[derive(Clone, Debug)]
pub struct YearModel {
    comps: Vec<(f64, f64, f64)>,
}

impl YearModel {
    pub fn new(q: &ParametricParams) -> YearModel {
        let base = q.mu - 0.5 * q.sigma * q.sigma;
        let lam = q.jump_lambda.max(0.0);
        let mut comps = vec![];
        let mut w = (-lam).exp();
        for k in 0..=12 {
            if k > 0 {
                w *= lam / k as f64;
            }
            comps.push((
                w,
                base + k as f64 * q.jump_mu,
                q.sigma * q.sigma + k as f64 * q.jump_sigma.powi(2),
            ));
        }
        YearModel { comps }
    }

    /// Expectation and spread of L.
    pub fn log_moments(&self) -> (f64, f64) {
        let m: f64 = self.comps.iter().map(|(w, m, _)| w * m).sum();
        let e2: f64 = self.comps.iter().map(|(w, m, v)| w * (v + m * m)).sum();
        (m, (e2 - m * m).max(0.0).sqrt())
    }

    /// Metrics of the simple annual return exp(L) − 1.
    pub fn moments(&self) -> Moments {
        let e1: f64 = self.comps.iter().map(|(w, m, v)| w * (m + v / 2.0).exp()).sum();
        let e2: f64 = self.comps.iter().map(|(w, m, v)| w * (2.0 * m + 2.0 * v).exp()).sum();
        let (lm, _) = self.log_moments();
        Moments {
            mean: e1 - 1.0,
            sd: (e2 - e1 * e1).max(0.0).sqrt(),
            geo: lm.exp() - 1.0,
            q5: self.quantile(0.05),
        }
    }

    fn cdf_log(&self, l: f64) -> f64 {
        self.comps
            .iter()
            .map(|(w, m, v)| {
                if *v > 0.0 {
                    w * phi((l - m) / v.sqrt())
                } else if l >= *m {
                    *w
                } else {
                    0.0
                }
            })
            .sum()
    }

    /// Quantile of the simple annual return.
    pub fn quantile(&self, p: f64) -> f64 {
        let (mut lo, mut hi) = (-10.0, 10.0);
        for _ in 0..100 {
            let mid = 0.5 * (lo + hi);
            if self.cdf_log(mid) < p {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (0.5 * (lo + hi)).exp() - 1.0
    }

    /// Correlation between the simple return exp(L) − 1 and L.
    pub fn corr_simple_log(&self) -> f64 {
        let (lm, ls) = self.log_moments();
        let e1: f64 = self.comps.iter().map(|(w, m, v)| w * (m + v / 2.0).exp()).sum();
        let e2: f64 = self.comps.iter().map(|(w, m, v)| w * (2.0 * m + 2.0 * v).exp()).sum();
        let el: f64 = self
            .comps
            .iter()
            .map(|(w, m, v)| w * (m + v) * (m + v / 2.0).exp())
            .sum();
        let sd = (e2 - e1 * e1).max(0.0).sqrt();
        if sd <= 0.0 || ls <= 0.0 {
            1.0
        } else {
            ((el - lm * e1) / (sd * ls)).clamp(-1.0, 1.0)
        }
    }
}

// ---------- #100: Stock parameters ----------

/// Suggested values for the stock model.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockFit {
    pub mu: f64,
    pub sigma: f64,
    pub df: f64,
    pub jump_lambda: f64,
    pub jump_mu: f64,
    pub jump_sigma: f64,
}

impl StockFit {
    /// Sets the model parameters (number of paths and seed stay).
    pub fn apply(&self, q: &mut ParametricParams) {
        q.mu = self.mu;
        q.sigma = self.sigma;
        q.df = self.df;
        q.jump_lambda = self.jump_lambda;
        q.jump_mu = self.jump_mu;
        q.jump_sigma = self.jump_sigma;
    }

    pub fn params(&self) -> ParametricParams {
        let mut q = ParametricParams::default();
        self.apply(&mut q);
        q
    }
}

fn round_to(x: f64, step: f64) -> f64 {
    (x / step).round() * step
}

/// Suggested values from annual returns; `None` with fewer than [`MIN_YEARS`] years or without a fitting combination.
pub fn fit_stocks(years: &[f64]) -> Option<StockFit> {
    if years.len() < MIN_YEARS || years.iter().any(|r| !r.is_finite() || *r <= -1.0) {
        return None;
    }
    fit_moments(&moments(years))
}

/// Suggested values for target metrics of the annual return.
pub fn fit_moments(t: &Moments) -> Option<StockFit> {
    let js = JUMP_SIGMA;
    let mut best: Option<(f64, StockFit)> = None;
    for l in 0..=30 {
        let lam = l as f64 * 0.01;
        for j in 1..=10 {
            let jm = -0.05 * j as f64;
            if l == 0 && j > 1 {
                break; // without jumps the jump size does not matter
            }
            // E[1 + R] = e^μ · Φ and E[(1 + R)²] = e^(2μ + σ²) · Ψ (Φ, Ψ: contribution of the jumps)
            let phi1 = (lam * ((jm + js * js / 2.0).exp() - 1.0)).exp();
            let psi = (lam * ((2.0 * jm + 2.0 * js * js).exp() - 1.0)).exp();
            let emu = (1.0 + t.mean) / phi1;
            let s2 = ((t.sd * t.sd + (1.0 + t.mean).powi(2)) / (emu * emu) / psi).ln();
            if s2.is_nan() || s2 <= 0.02 * 0.02 {
                continue;
            }
            let fit = StockFit {
                mu: round_to(emu.ln(), 0.0005),
                sigma: round_to(s2.sqrt(), 0.0005),
                df: DF,
                jump_lambda: round_to(lam, 0.01),
                jump_mu: round_to(if l == 0 { 0.0 } else { jm }, 0.01),
                jump_sigma: if l == 0 { 0.0 } else { js },
            };
            let m = YearModel::new(&fit.params()).moments();
            let err = ((m.q5 - t.q5) / 0.01).powi(2)
                + ((m.geo - t.geo) / 0.002).powi(2)
                + ((m.mean - t.mean) / 0.002).powi(2)
                + ((m.sd - t.sd) / 0.002).powi(2);
            if best.as_ref().is_none_or(|(e, _)| err < *e) {
                best = Some((err, fit));
            }
        }
    }
    best.map(|(_, f)| f)
}

// ---------- #101: Bonds and inflation ----------

/// Annual values of a series: stocks and bonds linked to calendar years, inflation in December (annual rate).
/// Annual series stay as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct YearlyTriples {
    pub first: i32,
    pub stocks: Vec<f64>,
    pub bonds: Vec<f64>,
    pub inflation: Vec<f64>,
    /// #307: short-term rate (SARON) and yield of the 10-year federal bonds as annual means (`NaN` = unknown; empty
    /// without the column).
    pub short: Vec<f64>,
    pub yield10: Vec<f64>,
}

pub fn yearly(ds: &DataSet) -> YearlyTriples {
    match ds.freq {
        Freq::Yearly => YearlyTriples {
            first: ds.first.year(),
            stocks: ds.stocks.clone(),
            bonds: ds.bonds.clone(),
            inflation: ds.inflation.clone(),
            short: ds.saron.clone().unwrap_or_default(),
            yield10: ds.yield10.clone().unwrap_or_default(),
        },
        Freq::Monthly => {
            let s = crate::strategy::compound_years(ds.first, &ds.stocks);
            let b = crate::strategy::compound_years(ds.first, &ds.bonds);
            let i = crate::strategy::yearly_rates(ds.first, &ds.inflation, true);
            let mean = |c: &Option<Vec<f64>>| {
                c.as_ref()
                    .map(|v| crate::strategy::yearly_rates(ds.first, v, false).values)
                    .unwrap_or_default()
            };
            YearlyTriples {
                first: s.first,
                stocks: s.values,
                bonds: b.values,
                inflation: i.values,
                short: mean(&ds.saron),
                yield10: mean(&ds.yield10),
            }
        }
    }
}

/// #307: Real short-term rate without a suggested value from the series.
pub const DEFAULT_REAL_SHORT: f64 = 0.0;
/// #307: Spread of the 10-year federal bonds over the short-term rate without a suggested value from the series.
pub const DEFAULT_TERM_SPREAD: f64 = 0.01;

/// Mean of `a − b` over the years `from..` in which both are known; `None` with fewer than [`MIN_YEARS`] such years.
fn mean_difference(a: &[f64], b: &[f64], from: usize) -> Option<f64> {
    let d: Vec<f64> = a
        .iter()
        .zip(b)
        .skip(from)
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| x - y)
        .collect();
    (d.len() >= MIN_YEARS).then(|| mean(&d))
}

/// Mean, spread and correlation of stocks, bonds and inflation (annual values).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Joint {
    pub first: i32,
    pub last: i32,
    /// #279: Years the inflation (mean, spread, correlations) is estimated from.
    pub inflation_first: i32,
    pub inflation_last: i32,
    pub bonds_mean: f64,
    pub bonds_sd: f64,
    pub inflation_mean: f64,
    pub inflation_sd: f64,
    /// Order stocks, bonds, inflation.
    pub corr: [[f64; 3]; 3],
    /// #307: mean of SARON minus inflation over the years of the inflation (suggested real short-term rate).
    pub real_short: Option<f64>,
    /// #307: mean spread of the 10-year federal bonds over the short-term rate (all years of the series).
    pub term_spread: Option<f64>,
}

/// Joint metrics of the annual values. Stocks and bonds from the whole series; inflation and its correlations
/// only from the years from `inflation_from` (#279; a year before the series uses the whole series). `None` with
/// fewer than [`MIN_YEARS`] years in the whole series or from `inflation_from`.
pub fn joint(y: &YearlyTriples, inflation_from: i32) -> Option<Joint> {
    let n = y.stocks.len();
    if n < MIN_YEARS || y.bonds.len() != n || y.inflation.len() != n {
        return None;
    }
    let all = [&y.stocks, &y.bonds, &y.inflation];
    if all.iter().any(|c| c.iter().any(|v| !v.is_finite())) {
        return None;
    }
    let skip = (inflation_from.saturating_sub(y.first)).clamp(0, n as i32) as usize;
    if n - skip < MIN_YEARS {
        return None;
    }
    let tail = [&y.stocks[skip..], &y.bonds[skip..], &y.inflation[skip..]];
    let mut corr = [[1.0; 3]; 3];
    for a in 0..3 {
        for b in 0..3 {
            if a != b {
                // Pairs with the inflation only from its years
                corr[a][b] = if a == 2 || b == 2 {
                    self::corr(tail[a], tail[b])
                } else {
                    self::corr(all[a], all[b])
                };
            }
        }
    }
    let last = y.first + n as i32 - 1;
    Some(Joint {
        first: y.first,
        last,
        inflation_first: y.first + skip as i32,
        inflation_last: last,
        bonds_mean: mean(&y.bonds),
        bonds_sd: sd(&y.bonds),
        inflation_mean: mean(tail[2]),
        inflation_sd: sd(tail[2]),
        corr,
        real_short: mean_difference(&y.short, &y.inflation, skip),
        term_spread: mean_difference(&y.yield10, &y.short, 0),
    })
}

/// Bonds and inflation of a year, conditional on the standardized log annual return of the stocks z:
/// (zB, zI) = a·z + L·(e1, e2) with independent standard normals e1, e2. The factors a are chosen so that the
/// correlation matches the simple stock return of the series (divided by corr(exp(L) − 1, L)).
#[derive(Clone, Debug, PartialEq)]
pub struct Correlated {
    /// Expectation and spread of the log annual return of the stocks.
    pub log_mean: f64,
    pub log_sd: f64,
    pub bonds: (f64, f64),
    pub inflation: (f64, f64),
    pub a_bonds: f64,
    pub a_inflation: f64,
    /// Lower triangular matrix of the residual covariance: l11, l21, l22.
    pub l: (f64, f64, f64),
    /// #307: real short-term rate (own value of the plan, otherwise the suggested value) and term spread.
    pub real_short: f64,
    pub term_spread: f64,
}

impl Correlated {
    pub fn new(j: &Joint, q: &ParametricParams) -> Correlated {
        let m = YearModel::new(q);
        let (log_mean, log_sd) = m.log_moments();
        let c = m.corr_simple_log().max(0.05);
        let lim = 0.99;
        let a_b = (j.corr[0][1] / c).clamp(-lim, lim);
        let a_i = (j.corr[0][2] / c).clamp(-lim, lim);
        let v_b = 1.0 - a_b * a_b;
        let v_i = 1.0 - a_i * a_i;
        let bound = 0.99 * (v_b * v_i).sqrt();
        let cov = (j.corr[1][2] - a_b * a_i).clamp(-bound, bound);
        let l11 = v_b.sqrt();
        let l21 = if l11 > 0.0 { cov / l11 } else { 0.0 };
        let l22 = (v_i - l21 * l21).max(0.0).sqrt();
        Correlated {
            log_mean,
            log_sd,
            bonds: (j.bonds_mean, j.bonds_sd),
            inflation: (j.inflation_mean, j.inflation_sd),
            a_bonds: a_b,
            a_inflation: a_i,
            l: (l11, l21, l22),
            real_short: q.real_short_rate.or(j.real_short).unwrap_or(DEFAULT_REAL_SHORT),
            term_spread: j.term_spread.unwrap_or(DEFAULT_TERM_SPREAD),
        }
    }

    /// #307/AK2: SARON and yield of the 10-year federal bonds for the drawn inflation of a year: inflation plus the real
    /// short-term rate, plus the term spread for the bonds, each at least 0.
    pub fn rates(&self, inflation: f64) -> (f64, f64) {
        let short = inflation + self.real_short;
        (short.max(0.0), (short + self.term_spread).max(0.0))
    }

    /// Annual values (bonds, inflation) for the log return of the stocks `log` over `months` months of the year.
    pub fn draw(&self, log: f64, months: usize, e1: f64, e2: f64) -> (f64, f64) {
        let f = months as f64 / 12.0;
        let z = if self.log_sd > 0.0 {
            (log - self.log_mean * f) / (self.log_sd * f.sqrt())
        } else {
            0.0
        };
        let zb = self.a_bonds * z + self.l.0 * e1;
        let zi = self.a_inflation * z + self.l.1 * e1 + self.l.2 * e2;
        (
            (self.bonds.0 + self.bonds.1 * zb).max(-0.95),
            (self.inflation.0 + self.inflation.1 * zi).max(-0.95),
        )
    }
}

// ---------- Suggestion for a series ----------

/// Suggested values for a series (displayed in the tab «Simulation»).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub stocks: Option<StockFit>,
    /// Years of the stock series the stock parameters come from.
    pub stock_years: Option<(i32, i32)>,
    pub joint: Option<Joint>,
}

/// Number of years of the sample used to determine the annual distribution of the bootstrap on monthly data.
pub const BOOTSTRAP_YEARS: usize = 100_000;

/// Annual returns as the historical bootstrap draws them from a stock series. Annual series: the years themselves (the
/// bootstrap draws whole years). Monthly series: a fixed sample of [`BOOTSTRAP_YEARS`] years from blocks with
/// a mean length of 12 months (default of the bootstrap); months from different times yield milder
/// extreme years than the calendar years.
pub fn bootstrap_years(s: &StockSeries) -> Vec<f64> {
    match s.freq {
        Freq::Yearly => s.values.clone(),
        Freq::Monthly => {
            let n = s.values.len();
            if n < 12 * MIN_YEARS {
                return vec![];
            }
            let mut rng = Rng::new(0x4645_412d_3738, 0);
            (0..BOOTSTRAP_YEARS)
                .map(|_| {
                    let mut i = rng.below(n);
                    let mut g = 1.0 + s.values[i];
                    for _ in 1..12 {
                        i = if rng.uniform() < 1.0 / 12.0 {
                            rng.below(n)
                        } else {
                            (i + 1) % n
                        };
                        g *= 1.0 + s.values[i];
                    }
                    g - 1.0
                })
                .collect()
        }
    }
}

/// Whole stock series of the index, otherwise the stocks of the series itself.
fn stock_series(ds: &DataSet) -> StockSeries {
    ds.stock_series.clone().unwrap_or_else(|| StockSeries {
        freq: ds.freq,
        first: ds.first,
        values: ds.stocks.clone(),
    })
}

/// Suggested values of a series; the inflation from the years from `inflation_from` (#279).
pub fn suggestion(ds: &DataSet, inflation_from: i32) -> Suggestion {
    let y = yearly(ds);
    let s = stock_series(ds);
    let stocks = fit_stocks(&bootstrap_years(&s));
    let last = match s.freq {
        Freq::Yearly => s.first.year() + s.values.len() as i32 - 1,
        Freq::Monthly => s.first.plus(s.values.len() as i32 - 1).year(),
    };
    Suggestion {
        stock_years: stocks.map(|_| (s.first.year(), last)),
        stocks,
        joint: joint(&y, inflation_from),
    }
}

/// Parameters the model computes with: with `auto` the suggested values of the series (#100), otherwise the
/// saved ones; plus the correlation with bonds and inflation, if there is a series (#101), the inflation from the years
/// from `inflation_from` (#279).
pub fn resolve(
    q: &ParametricParams,
    data: Option<&DataSet>,
    inflation_from: i32,
) -> (ParametricParams, Option<Correlated>) {
    let mut q = q.clone();
    let Some(ds) = data else {
        return (q, None);
    };
    // Determine the stock parameters only with `auto` (with monthly series the sample costs a few milliseconds)
    if q.auto {
        if let Some(f) = fit_stocks(&bootstrap_years(&stock_series(ds))) {
            f.apply(&mut q);
        }
    }
    let c = joint(&yearly(ds), inflation_from).map(|j| Correlated::new(&j, &q));
    (q, c)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod bootstrap_tests;
