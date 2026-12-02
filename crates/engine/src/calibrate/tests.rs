use super::*;

#[test]
fn phi_matches_known_values() {
    assert!((phi(0.0) - 0.5).abs() < 1e-7);
    assert!((phi(1.0) - 0.841_344_746).abs() < 1e-6);
    assert!((phi(-1.644_853_6) - 0.05).abs() < 1e-6);
    assert!((phi(3.0) - 0.998_650_102).abs() < 1e-6);
}

#[test]
fn moments_of_a_small_series() {
    let m = moments(&[0.1, -0.1, 0.2, 0.0]);
    assert!((m.mean - 0.05).abs() < 1e-12);
    assert!((m.sd - (0.0125f64).sqrt()).abs() < 1e-12);
    // Linear quantile: (n − 1)·0.05 = 0.15 between −0.1 and 0.0
    assert!((m.q5 - (-0.085)).abs() < 1e-12);
    assert!((quantile(&[3.0, 1.0, 2.0], 0.5) - 2.0).abs() < 1e-12);
    assert_eq!(corr(&[1.0, 1.0], &[1.0, 2.0]), 0.0);
    assert!((corr(&[1.0, 2.0, 3.0], &[2.0, 4.0, 7.0]) - 0.993_399).abs() < 1e-6);
}

#[test]
fn year_model_without_jumps_is_lognormal() {
    let q = ParametricParams {
        mu: 0.08,
        sigma: 0.2,
        jump_lambda: 0.0,
        ..Default::default()
    };
    let m = YearModel::new(&q).moments();
    assert!((m.mean - (0.08f64.exp() - 1.0)).abs() < 1e-12);
    assert!((m.geo - ((0.08 - 0.02f64).exp() - 1.0)).abs() < 1e-12);
    let q5 = (0.06 - 1.644_853_6 * 0.2f64).exp() - 1.0;
    assert!((m.q5 - q5).abs() < 1e-6, "{}", m.q5);
    let sd = (0.08f64.exp()) * (0.04f64.exp() - 1.0).sqrt();
    assert!((m.sd - sd).abs() < 1e-12);
    let c = YearModel::new(&q).corr_simple_log();
    assert!(c > 0.95 && c < 1.0, "{c}");
}

#[test]
fn fit_reproduces_mean_sd_geo_and_q5() {
    // Made-up series with crash years
    let years: Vec<f64> = (0..100)
        .map(|i| match i % 20 {
            0 => -0.35,
            7 => -0.15,
            _ => 0.05 + 0.25 * (((i * 37) % 17) as f64 / 16.0 - 0.5),
        })
        .collect();
    let t = moments(&years);
    let f = fit_stocks(&years).unwrap();
    let m = YearModel::new(&f.params()).moments();
    assert!((m.mean - t.mean).abs() < 0.002, "{m:?} {t:?}");
    assert!((m.sd - t.sd).abs() < 0.002, "{m:?} {t:?}");
    assert!((m.geo - t.geo).abs() < 0.005, "{m:?} {t:?}");
    assert!((m.q5 - t.q5).abs() < 0.03, "{m:?} {t:?}");
    assert_eq!((f.df, f.jump_sigma > 0.0 || f.jump_lambda == 0.0), (6.0, true));
    assert!(fit_stocks(&years[..5]).is_none(), "zu kurz");
    assert!(fit_stocks(&[0.05; 20]).is_none(), "ohne Streuung");
}

#[test]
fn correlated_reproduces_the_target_correlation() {
    let j = Joint {
        first: 1900,
        last: 2000,
        inflation_first: 1900,
        inflation_last: 2000,
        bonds_mean: 0.04,
        bonds_sd: 0.06,
        inflation_mean: 0.02,
        inflation_sd: 0.03,
        corr: [[1.0, 0.3, -0.2], [0.3, 1.0, -0.5], [-0.2, -0.5, 1.0]],
        real_short: None,
        term_spread: None,
    };
    let q = ParametricParams::default();
    let c = Correlated::new(&j, &q);
    let ym = YearModel::new(&q);
    // Residual variance plus explained part gives 1
    assert!((c.a_bonds.powi(2) + c.l.0.powi(2) - 1.0).abs() < 1e-12);
    assert!((c.a_inflation.powi(2) + c.l.1.powi(2) + c.l.2.powi(2) - 1.0).abs() < 1e-12);
    let k = ym.corr_simple_log();
    assert!((c.a_bonds * k - 0.3).abs() < 1e-12);
    assert!((c.a_inflation * k + 0.2).abs() < 1e-12);
    assert!((c.a_bonds * c.a_inflation + c.l.0 * c.l.1 - (-0.5)).abs() < 1e-12);
    // Means at z = 0
    let (b, i) = c.draw(c.log_mean, 12, 0.0, 0.0);
    assert!((b - 0.04).abs() < 1e-12 && (i - 0.02).abs() < 1e-12);
    // Half a year: expectation halved, spread with √½
    let (b, _) = c.draw(c.log_mean * 0.5 + c.log_sd * 0.5f64.sqrt(), 6, 0.0, 0.0);
    assert!((b - (0.04 + 0.06 * c.a_bonds)).abs() < 1e-12);
}

#[test]
fn impossible_correlations_are_bounded() {
    let j = Joint {
        first: 1900,
        last: 2000,
        inflation_first: 1900,
        inflation_last: 2000,
        bonds_mean: 0.0,
        bonds_sd: 0.1,
        inflation_mean: 0.0,
        inflation_sd: 0.1,
        corr: [[1.0, 0.99, -0.99], [0.99, 1.0, 0.99], [-0.99, 0.99, 1.0]],
        real_short: None,
        term_spread: None,
    };
    let c = Correlated::new(&j, &ParametricParams::default());
    assert!(c.a_bonds <= 0.99 && c.a_inflation >= -0.99);
    assert!(c.l.0 >= 0.0 && c.l.2 >= 0.0 && c.l.2.is_finite());
}

#[test]
fn resolve_uses_the_suggestion_only_with_auto() {
    let n = 60;
    let ds = DataSet {
        name: "t".into(),
        freq: Freq::Yearly,
        first: crate::time::YearMonth::new(1950, 1),
        stocks: (0..n)
            .map(|i| if i % 9 == 0 { -0.3 } else { 0.06 + 0.02 * (i % 5) as f64 })
            .collect(),
        bonds: (0..n).map(|i| 0.03 + 0.01 * (i % 3) as f64).collect(),
        inflation: (0..n).map(|i| 0.02 + 0.005 * (i % 4) as f64).collect(),
        ..Default::default()
    };
    let own = ParametricParams::default();
    let (q, c) = resolve(&own, Some(&ds), 0);
    assert_eq!(q, own);
    assert!(c.is_some());
    let auto = ParametricParams {
        auto: true,
        ..Default::default()
    };
    let (q, _) = resolve(&auto, Some(&ds), 0);
    assert_ne!(q.mu, own.mu);
    assert_eq!((q.paths, q.seed, q.auto), (auto.paths, auto.seed, true));
    let (q, c) = resolve(&auto, None, 0);
    assert_eq!((q, c), (auto, None));
    // Whole stock series of the index before the common years
    let mut ds2 = ds.clone();
    ds2.stock_series = Some(StockSeries {
        freq: Freq::Yearly,
        first: crate::time::YearMonth::new(1900, 1),
        values: vec![0.2; 50].into_iter().chain(ds.stocks.clone()).collect(),
    });
    let s = suggestion(&ds2, 0);
    assert_eq!(s.stock_years, Some((1900, 2009)));
    assert_ne!(s.stocks, suggestion(&ds, 0).stocks);
}
