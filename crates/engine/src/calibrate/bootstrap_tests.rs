use super::*;
use crate::time::YearMonth;

#[test]
fn bootstrap_years_of_a_monthly_series() {
    let s = StockSeries {
        freq: Freq::Monthly,
        first: YearMonth::new(1950, 1),
        values: (0..240).map(|i| if i % 2 == 0 { 0.02 } else { -0.01 }).collect(),
    };
    let y = bootstrap_years(&s);
    assert_eq!(y.len(), BOOTSTRAP_YEARS);
    assert_eq!(y, bootstrap_years(&s), "feste Stichprobe");
    // Every year is a product of 12 months of 1.02 and 0.99
    assert!(y
        .iter()
        .all(|r| *r > 0.99f64.powi(12) - 1.0 - 1e-12 && *r < 1.02f64.powi(12) - 1.0 + 1e-12));
    let m = mean(&y);
    assert!((m - ((1.02f64 * 0.99).powf(6.0) - 1.0)).abs() < 0.01, "{m}");
    let short = StockSeries {
        values: vec![0.01; 100],
        ..s.clone()
    };
    assert!(bootstrap_years(&short).is_empty());
    let yearly = StockSeries {
        freq: Freq::Yearly,
        ..s
    };
    assert_eq!(bootstrap_years(&yearly).len(), 240);
}

// #124/AK5: Limits of the inputs. Exactly MIN_YEARS years (or 12 × MIN_YEARS months) suffice; a return of
// −100 % or an incomplete series gives no suggestion; `last` is the last year of the series.
#[test]
fn issue_124_ak5_input_limits() {
    let years: Vec<f64> = (0..MIN_YEARS).map(|i| if i % 3 == 0 { -0.1 } else { 0.12 }).collect();
    assert!(fit_stocks(&years).is_some(), "genau {MIN_YEARS} Jahre");
    assert!(fit_stocks(&years[1..]).is_none(), "ein Jahr zu wenig");
    let mut total_loss = years.repeat(2);
    total_loss[3] = -1.0;
    assert!(fit_stocks(&total_loss).is_none(), "Rendite −100 %");

    let y = YearlyTriples {
        first: 1990,
        stocks: years.clone(),
        bonds: years.iter().map(|r| r / 3.0).collect(),
        inflation: years.iter().map(|r| 0.02 + r / 10.0).collect(),
        ..Default::default()
    };
    let j = joint(&y, 0).expect("genau MIN_YEARS Jahre");
    assert_eq!((j.first, j.last), (1990, 1990 + MIN_YEARS as i32 - 1));
    let short = YearlyTriples {
        stocks: y.stocks[1..].to_vec(),
        bonds: y.bonds[1..].to_vec(),
        inflation: y.inflation[1..].to_vec(),
        ..y.clone()
    };
    assert!(joint(&short, 0).is_none(), "ein Jahr zu wenig");
    let mut bonds_short = y.clone();
    bonds_short.bonds.pop();
    assert!(joint(&bonds_short, 0).is_none(), "Obligationen unvollständig");
    let mut inflation_short = y.clone();
    inflation_short.inflation.pop();
    assert!(joint(&inflation_short, 0).is_none(), "Inflation unvollständig");

    let monthly = StockSeries {
        freq: Freq::Monthly,
        first: crate::time::YearMonth::new(1950, 1),
        values: vec![0.01; 12 * MIN_YEARS],
    };
    assert_eq!(
        bootstrap_years(&monthly).len(),
        BOOTSTRAP_YEARS,
        "genau 12 × MIN_YEARS Monate"
    );
}

// #124/AK5: Without spread the annual return is fixed: the quantile is e^μ − 1. Without spread of the stocks
// bonds and inflation stay at the mean of the series (z = 0).
#[test]
fn issue_124_ak5_model_without_spread() {
    let q = ParametricParams {
        mu: 0.05,
        sigma: 0.0,
        jump_lambda: 0.0,
        ..ParametricParams::default()
    };
    let m = YearModel::new(&q);
    for p in [0.05, 0.5, 0.95] {
        assert!(
            (m.quantile(p) - (0.05f64.exp() - 1.0)).abs() < 1e-9,
            "p = {p}: {}",
            m.quantile(p)
        );
    }
    let c = Correlated {
        log_mean: 0.05,
        log_sd: 0.0,
        bonds: (0.03, 0.05),
        inflation: (0.01, 0.02),
        a_bonds: 0.3,
        a_inflation: 0.2,
        l: (0.9, 0.1, 0.9),
        real_short: 0.005,
        term_spread: 0.01,
    };
    assert_eq!(c.draw(0.4, 12, 0.0, 0.0), (0.03, 0.01));
}

// #307/AK2: SARON = inflation + real short-term rate (at least 0), bonds 10 years = SARON before the floor + spread.
#[test]
fn issue_307_ak2_saron_follows_the_drawn_inflation() {
    let j = Joint {
        first: 1900,
        last: 2000,
        inflation_first: 1950,
        inflation_last: 2000,
        bonds_mean: 0.03,
        bonds_sd: 0.05,
        inflation_mean: 0.02,
        inflation_sd: 0.02,
        corr: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        real_short: Some(0.004),
        term_spread: Some(0.012),
    };
    let c = Correlated::new(&j, &ParametricParams::default());
    // 6 % inflation + 0.4 % = 6.4 %; + 1.2 % = 7.6 %
    let (s, y) = c.rates(0.06);
    assert!((s - 0.064).abs() < 1e-12 && (y - 0.076).abs() < 1e-12, "{s} {y}");
    // −2 % inflation: floor 0; bonds −1.6 % + 1.2 % = −0.4 % → 0
    assert_eq!(c.rates(-0.02), (0.0, 0.0));
    // Own value of the plan instead of the suggestion
    let q = ParametricParams {
        real_short_rate: Some(-0.01),
        ..Default::default()
    };
    let (s, _) = Correlated::new(&j, &q).rates(0.03);
    assert!((s - 0.02).abs() < 1e-12);
    // Without values from the series: defaults
    let none = Joint {
        real_short: None,
        term_spread: None,
        ..j
    };
    let c = Correlated::new(&none, &ParametricParams::default());
    assert_eq!((c.real_short, c.term_spread), (DEFAULT_REAL_SHORT, DEFAULT_TERM_SPREAD));
}

// #307/AK2: Suggested real short-term rate = mean of SARON − inflation over the years of the inflation; spread over
// all years with both rates.
#[test]
fn issue_307_ak2_real_short_rate_from_the_series() {
    let n = MIN_YEARS + 4;
    let years: Vec<f64> = (0..n).map(|i| ((i * 7) % 11) as f64 / 50.0 - 0.1).collect();
    let y = YearlyTriples {
        first: 1990,
        stocks: years.clone(),
        bonds: years.iter().map(|r| r / 3.0).collect(),
        inflation: (0..n).map(|i| if i < 4 { 0.10 } else { 0.02 }).collect(),
        // SARON 3 % (first year unknown), bonds 10 years 4.5 %
        short: (0..n).map(|i| if i == 0 { f64::NAN } else { 0.03 }).collect(),
        yield10: vec![0.045; n],
    };
    // From 1994 (skip 4): 3 % − 2 % = 1 %
    let j = joint(&y, 1994).unwrap();
    assert!((j.real_short.unwrap() - 0.01).abs() < 1e-12);
    assert!((j.term_spread.unwrap() - 0.015).abs() < 1e-12);
    // Without the columns: no suggestion
    let j = joint(
        &YearlyTriples {
            short: vec![],
            yield10: vec![],
            ..y
        },
        1994,
    )
    .unwrap();
    assert_eq!((j.real_short, j.term_spread), (None, None));
}

// #124/AK5: Choice of the grid. A series without outliers fits best without jumps (λ = 0); for series with
// crash years the error function weights the 5 % quantile (1 %), the means and the spread (0.2 %): result as a
// regression.
#[test]
fn issue_124_ak5_grid_choice() {
    let calm = YearModel::new(
        &StockFit {
            mu: 0.06,
            sigma: 0.12,
            df: DF,
            jump_lambda: 0.0,
            jump_mu: 0.0,
            jump_sigma: 0.0,
        }
        .params(),
    )
    .moments();
    let f = fit_moments(&calm).expect("Vorschlag");
    assert_eq!((f.jump_lambda, f.jump_mu, f.jump_sigma), (0.0, 0.0, 0.0), "{f:?}");
    let crash = Moments {
        mean: 0.085,
        sd: 0.19,
        geo: 0.067,
        q5: -0.27,
    };
    let f = fit_moments(&crash).expect("Vorschlag");
    let got = [f.mu, f.sigma, f.jump_lambda, f.jump_mu, f.jump_sigma];
    let want = [0.139, 0.119, 0.27, -0.25, JUMP_SIGMA];
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{f:?}");
    // Here the deviation of the spread decides (μ and σ are rounded to 0.0005 and do not hit it exactly).
    let steep = Moments {
        mean: 0.12,
        sd: 0.16,
        geo: 0.12 - 0.16 * 0.16 / 2.0,
        q5: -0.22,
    };
    let f = fit_moments(&steep).expect("Vorschlag");
    let got = [f.mu, f.sigma, f.jump_lambda, f.jump_mu];
    let want = [0.1665, 0.0735, 0.25, -0.25];
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{f:?}");
}
