//! Monte Carlo: random return paths from history (stationary bootstrap) or from a
//! parametric stock model (Student-t with price jumps, like the previous program).
//!
//! The paths are generated only while computing, path `i` always from the seed and `i`. Thus
//! even a simulation with 50'000 paths needs little memory, and every path can be repeated exactly
//! for the detail view.

use crate::calibrate::Correlated;
use crate::market::{monthly, DataSet, FixedCurves, Freq, MarketPath, PRE_MONTHS};
use crate::model::{BootstrapParams, ParametricParams};
use crate::time::YearMonth;

// ---------- Random numbers ----------

/// xoshiro256** with splitmix64 initialization: fast, good quality, reproducible.
#[derive(Clone, Debug)]
pub struct Rng {
    s: [u64; 4],
    spare: Option<f64>,
}

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Rng {
    /// Own random stream per (seed, path number).
    pub fn new(seed: u64, stream: u64) -> Rng {
        let mut x = seed ^ stream.wrapping_mul(0xd134_2543_de82_ef95);
        Rng {
            s: [splitmix(&mut x), splitmix(&mut x), splitmix(&mut x), splitmix(&mut x)],
            spare: None,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let s = &mut self.s;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// Uniformly distributed in [0, 1).
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Integer in 0..n.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }

    /// Standard normally distributed (polar method, the second result is kept).
    pub fn normal(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        loop {
            let u = 2.0 * self.uniform() - 1.0;
            let v = 2.0 * self.uniform() - 1.0;
            let q = u * u + v * v;
            if q > 0.0 && q < 1.0 {
                let f = (-2.0 * q.ln() / q).sqrt();
                self.spare = Some(v * f);
                return u * f;
            }
        }
    }

    /// Student-t with `df` > 0 degrees of freedom (#132: polar method of Bailey, 1994). A point (u, v) uniformly distributed in the
    /// unit circle, w = u² + v²; then u·√(df·(w^(−2/df) − 1)/w) is exactly t-distributed. Whether the point is accepted is
    /// decided by plain arithmetic (w < 1), without functions of the math library. For the default `df` = 6,
    /// w^(−1/3) = 1/∛w, faster than the general power.
    pub fn student_t(&mut self, df: f64) -> f64 {
        // u and v from the upper and lower 32 bits of the same random number (middle of the 2³² steps in (−1, 1)): half as
        // many calls of the generator; the resolution 2⁻³¹ suffices for daily returns.
        const STEP: f64 = 1.0 / (1u64 << 31) as f64;
        loop {
            let x = self.next_u64();
            let u = ((x >> 32) as f64 + 0.5) * STEP - 1.0;
            let v = ((x & 0xffff_ffff) as f64 + 0.5) * STEP - 1.0;
            let w = u * u + v * v;
            if w < 1.0 {
                // df·(w^(−2/df) − 1)/w; with df = 6 and c = ∛w as 6·(1 − c)/(c·w), with one division
                let r = if df == 6.0 {
                    let c = w.cbrt();
                    6.0 * (1.0 - c) / (c * w)
                } else {
                    df * (w.powf(-2.0 / df) - 1.0) / w
                };
                return u * r.sqrt();
            }
        }
    }

    /// Poisson distributed (for small rates).
    pub fn poisson(&mut self, lambda: f64) -> u32 {
        let l = (-lambda).exp();
        let mut k = 0;
        let mut p = self.uniform();
        while p > l {
            k += 1;
            p *= self.uniform();
        }
        k
    }
}

// ---------- Stationary bootstrap ----------

/// Random paths from blocks of the historical series. The block length is geometrically distributed
/// (mean `block` months); stocks, bonds, inflation and SARON always come from the same
/// month or year. At the end of the series it continues at the beginning (circular).
pub struct Bootstrap<'a> {
    pub data: &'a DataSet,
    pub fixed: &'a FixedCurves,
    pub start: YearMonth,
    pub months: usize,
    pub params: BootstrapParams,
}

impl Bootstrap<'_> {
    pub fn len(&self) -> usize {
        self.params.paths
    }

    pub fn is_empty(&self) -> bool {
        self.params.paths == 0
    }

    pub fn label(&self, index: usize) -> crate::message::Message {
        msg!(path_bootstrap, n = index + 1)
    }

    /// Sequence of historical positions (months or years of the series).
    fn positions(&self, rng: &mut Rng, count: usize, mean_len: f64) -> Vec<usize> {
        let n = self.data.len();
        let p_new = 1.0 / mean_len.max(1.0);
        let mut out = Vec::with_capacity(count);
        let mut i = rng.below(n);
        for j in 0..count {
            if j > 0 {
                i = if rng.uniform() < p_new {
                    rng.below(n)
                } else {
                    (i + 1) % n
                };
            }
            out.push(i);
        }
        out
    }

    pub fn path(&self, index: usize) -> MarketPath {
        let ds = self.data;
        let mut rng = Rng::new(self.params.seed, index as u64);
        let mut p = MarketPath::with_capacity(self.label(index), self.months);
        let saron = |i: usize, m: YearMonth| {
            ds.saron
                .as_ref()
                .map(|s| s[i])
                .filter(|v| !v.is_nan())
                .unwrap_or_else(|| self.fixed.saron.at(m))
        };
        // #307: yield of the 10-year federal bonds from the same month or year
        let yield10 = |i: usize, m: YearMonth| {
            ds.yield10
                .as_ref()
                .map(|s| s[i])
                .filter(|v| !v.is_nan())
                .unwrap_or_else(|| self.fixed.bonds.at(m))
        };
        match ds.freq {
            Freq::Monthly => {
                let pos = self.positions(&mut rng, self.months, self.params.block);
                // Lead-in: the real months before the first block (circular like the bootstrap)
                let n = ds.len();
                p.pre_stocks = (1..=PRE_MONTHS)
                    .rev()
                    .map(|j| ds.stocks[(pos[0] + n * PRE_MONTHS - j) % n])
                    .collect();
                for (k, &i) in pos.iter().enumerate() {
                    let m = self.start.plus(k as i32);
                    p.stocks.push(ds.stocks[i]);
                    p.bonds.push(ds.bonds[i]);
                    p.inflation.push(ds.inflation[i]);
                    p.saron.push(saron(i, m));
                    p.yield10.push(yield10(i, m));
                }
            }
            Freq::Yearly => {
                // One annual value per calendar year of the simulation; block length in years.
                let end = self.start.plus(self.months as i32 - 1);
                let years = (end.year() - self.start.year() + 1) as usize;
                let pos = self.positions(&mut rng, years, self.params.block / 12.0);
                // Lead-in: months in the start year before the start from the first year, the others from the year before (circular)
                let n = ds.len();
                p.pre_stocks = (1..=PRE_MONTHS as i32)
                    .rev()
                    .map(|j| {
                        let back = (self.start.year() - self.start.plus(-j).year()) as usize;
                        monthly(ds.stocks[(pos[0] + n - back % n) % n])
                    })
                    .collect();
                for k in 0..self.months {
                    let m = self.start.plus(k as i32);
                    let i = pos[(m.year() - self.start.year()) as usize];
                    p.stocks.push(monthly(ds.stocks[i]));
                    p.bonds.push(monthly(ds.bonds[i]));
                    p.inflation.push(ds.inflation[i]);
                    p.saron.push(saron(i, m));
                    p.yield10.push(yield10(i, m));
                }
            }
        }
        p
    }
}

// ---------- Parametric ----------

/// #132: Sampling method of the parametric model (Student-t after Bailey, jumps via the distance to the
/// next jump day). New plans store it in `returns.parametric.sampler`; increase it on a change that changes the
/// paths and add a note in `upgrade`.
pub const SAMPLER: u32 = 1;

/// Trading days per month as in the previous program.
pub const TRADING_DAYS: usize = 21;

/// Stocks: geometric Brownian motion with Student-t shocks (scaled to variance 1) and
/// Poisson price jumps, computed in daily steps and combined into monthly returns.
/// Bonds and inflation: with `correlated` random per calendar year and correlated with the year's stock return
/// (#101), from a random stream of their own, so the stock paths stay the same; otherwise, like SARON,
/// the fixed values. #307: with `correlated` SARON follows the drawn inflation (inflation + real short-term rate, at
/// least 0) and the yield of the 10-year federal bonds lies the term spread above it.
pub struct Parametric<'a> {
    pub fixed: &'a FixedCurves,
    pub start: YearMonth,
    pub months: usize,
    pub params: ParametricParams,
    pub correlated: Option<Correlated>,
}

/// #132: Price jumps, Poisson distributed with rate `lambda` per day. Instead of drawing a Poisson number every day (with the
/// default there is none on about 99.98 % of the days), the distance to the next day with a jump is drawn: it is
/// geometrically distributed with P(no jump) = exp(−λ), i.e. ⌊−ln U / λ⌋ with U uniformly distributed in (0, 1]. On that day
/// the count follows from the Poisson distribution conditional on «at least one jump». The distribution of the jumps
/// per day is the same as with one Poisson number per day.
struct Jumps {
    lambda: f64,
    /// P(exactly one jump | at least one) = λ·e^(−λ) / (1 − e^(−λ)).
    first: f64,
    /// Days without a jump until the next day with a jump.
    gap: u64,
}

impl Jumps {
    fn new(lambda: f64, rng: &mut Rng) -> Jumps {
        let mut j = Jumps {
            lambda,
            first: if lambda > 0.0 { lambda / lambda.exp_m1() } else { 0.0 },
            gap: u64::MAX,
        };
        j.next_gap(rng);
        j
    }

    fn next_gap(&mut self, rng: &mut Rng) {
        if self.lambda > 0.0 {
            let u = 1.0 - rng.uniform();
            // `as` clamps very large values to u64::MAX (then no further jump in the path)
            self.gap = (-u.ln() / self.lambda) as u64;
        }
    }

    /// Number of jumps on this day.
    fn today(&mut self, rng: &mut Rng) -> u32 {
        if self.gap > 0 {
            // without jumps (λ = 0) the distance stays u64::MAX and never reaches 0
            self.gap -= 1;
            return 0;
        }
        // Count ≥ 1 by inversion of the conditional Poisson distribution
        let u = rng.uniform();
        let (mut k, mut pk) = (1u32, self.first);
        let mut cdf = pk;
        while u >= cdf && pk > 0.0 {
            k += 1;
            pk *= self.lambda / k as f64;
            cdf += pk;
        }
        self.next_gap(rng);
        k
    }
}

/// Distinguishes the random stream for bonds and inflation from that of the stocks.
const JOINT_STREAM: u64 = 0x6a09_e667_f3bc_c908;

impl Parametric<'_> {
    pub fn len(&self) -> usize {
        self.params.paths
    }

    pub fn is_empty(&self) -> bool {
        self.params.paths == 0
    }

    pub fn label(&self, index: usize) -> crate::message::Message {
        msg!(path_random, n = index + 1)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "generator of one Monte Carlo path: the steps of the model per month share their random state"
    )]
    pub fn path(&self, index: usize) -> MarketPath {
        let q = &self.params;
        let mut rng = Rng::new(q.seed, index as u64);
        let dt = 1.0 / (12.0 * TRADING_DAYS as f64);
        let scale = if q.df > 2.0 { ((q.df - 2.0) / q.df).sqrt() } else { 1.0 };
        let drift = (q.mu - 0.5 * q.sigma * q.sigma) * dt;
        let vol = q.sigma * dt.sqrt();
        let lambda = q.jump_lambda * dt;
        let mut p = MarketPath::with_capacity(self.label(index), self.months);
        let mut jumps = Jumps::new(lambda, &mut rng);
        let mut month = |rng: &mut Rng| {
            let mut log = 0.0;
            for _ in 0..TRADING_DAYS {
                let z = if q.df > 0.0 {
                    rng.student_t(q.df) * scale
                } else {
                    rng.normal()
                };
                log += drift + vol * z;
                let n = jumps.today(rng);
                if n > 0 {
                    // As before: one jump size, raised to the power of the number of jumps.
                    log += n as f64 * (q.jump_mu + q.jump_sigma * rng.normal());
                }
            }
            log
        };
        // Lead-in (#103): 12 months from the same random stream, drawn before the path
        p.pre_stocks = (0..PRE_MONTHS).map(|_| month(&mut rng).exp() - 1.0).collect();
        // Log returns of the months, for the correlation with bonds and inflation (#132: not recomputed from the
        // return)
        let mut logs = Vec::with_capacity(if self.correlated.is_some() { self.months } else { 0 });
        for k in 0..self.months {
            let m = self.start.plus(k as i32);
            let log = month(&mut rng);
            if self.correlated.is_some() {
                logs.push(log);
            }
            p.stocks.push(log.exp() - 1.0);
            if self.correlated.is_none() {
                p.saron.push(self.fixed.saron.at(m));
                p.yield10.push(self.fixed.bonds.at(m));
                p.bonds.push(monthly(self.fixed.bonds.at(m)));
                p.inflation.push(self.fixed.inflation.at(m));
            }
        }
        if let Some(c) = &self.correlated {
            let mut rng = Rng::new(q.seed ^ JOINT_STREAM, index as u64);
            let mut k = 0;
            while k < self.months {
                // Months of this calendar year in the simulation
                let m = self.start.plus(k as i32);
                let len = (13 - m.month() as usize).min(self.months - k);
                // #116: Every pass makes progress, and `k` counts the months already written. Otherwise an
                // error (or a mutant like `k *= len`) would make the loop endless and fill the memory.
                debug_assert!(
                    len > 0 && k == p.bonds.len(),
                    "Parametric::path: Schleife kommt nicht voran"
                );
                let log: f64 = logs[k..k + len].iter().sum();
                let (e1, e2) = (rng.normal(), rng.normal());
                let (b, i) = c.draw(log, len, e1, e2);
                let (saron, yield10) = c.rates(i);
                for _ in 0..len {
                    p.bonds.push(monthly(b));
                    p.inflation.push(i);
                    p.saron.push(saron);
                    p.yield10.push(yield10);
                }
                k += len;
            }
        }
        p
    }
}

#[cfg(test)]
mod tests;
