use super::*;
use crate::resolve::Curve;

fn fixed() -> FixedCurves {
    FixedCurves {
        stocks: Curve::constant(0.0),
        bonds: Curve::constant(0.02),
        inflation: Curve::constant(0.01),
        saron: Curve::constant(0.005),
    }
}

#[test]
fn rng_moments() {
    let mut r = Rng::new(1, 0);
    let n = 200_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z = r.normal();
        s1 += z;
        s2 += z * z;
    }
    assert!((s1 / n as f64).abs() < 0.01);
    assert!((s2 / n as f64 - 1.0).abs() < 0.01);
    // Student-t with df = 6: variance df/(df−2) = 1.5.
    let v: f64 = (0..n).map(|_| r.student_t(6.0).powi(2)).sum::<f64>() / n as f64;
    assert!((v - 1.5).abs() < 0.05, "{v}");
    let p: f64 = (0..n).map(|_| r.poisson(0.3) as f64).sum::<f64>() / n as f64;
    assert!((p - 0.3).abs() < 0.01, "{p}");
    // Same seed and stream ⇒ same sequence, different stream ⇒ different sequence.
    assert_eq!(Rng::new(7, 3).next_u64(), Rng::new(7, 3).next_u64());
    assert_ne!(Rng::new(7, 3).next_u64(), Rng::new(7, 4).next_u64());
}

#[test]
fn bootstrap_keeps_months_together() {
    let n = 50;
    let ds = DataSet {
        name: "t".into(),
        freq: Freq::Monthly,
        first: YearMonth::new(2000, 1),
        stocks: (0..n).map(|i| i as f64).collect(),
        bonds: (0..n).map(|i| 1000.0 + i as f64).collect(),
        inflation: (0..n).map(|i| 2000.0 + i as f64).collect(),
        saron: Some(
            (0..n)
                .map(|i| if i < 10 { f64::NAN } else { 3000.0 + i as f64 })
                .collect(),
        ),
        ..Default::default()
    };
    let f = fixed();
    let b = Bootstrap {
        data: &ds,
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 600,
        params: BootstrapParams {
            paths: 10,
            block: 12.0,
            seed: 42,
        },
    };
    let p = b.path(3);
    assert_eq!(p.stocks.len(), 600);
    // #103: Lead-in = the 12 real months before the first block (circular)
    let i0 = p.stocks[0] as usize;
    let pre: Vec<f64> = (1..=12).rev().map(|j| ((i0 + n - j) % n) as f64).collect();
    assert_eq!(p.pre_stocks, pre);
    let mut jumps = 0;
    for k in 0..600 {
        let i = p.stocks[k] as usize;
        assert_eq!(p.bonds[k], 1000.0 + i as f64);
        assert_eq!(p.inflation[k], 2000.0 + i as f64);
        assert_eq!(p.saron[k], if i < 10 { 0.005 } else { 3000.0 + i as f64 });
        if k > 0 && i != (p.stocks[k - 1] as usize + 1) % n {
            jumps += 1;
        }
    }
    // Mean block length 12 months ⇒ about 50 new blocks in 600 months.
    assert!((30..75).contains(&jumps), "{jumps}");
    assert_eq!(b.path(3).stocks, p.stocks, "reproduzierbar");
    assert_ne!(b.path(4).stocks, p.stocks);
}

#[test]
fn parametric_matches_model() {
    let f = fixed();
    let q = ParametricParams {
        paths: 2000,
        mu: 0.07,
        sigma: 0.15,
        df: 6.0,
        jump_lambda: 0.0,
        jump_mu: 0.0,
        jump_sigma: 0.0,
        seed: 1,
        auto: false,
        ..Default::default()
    };
    let g = Parametric {
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 12,
        params: q,
        correlated: None,
    };
    // Annual log return: mean (mu − σ²/2), standard deviation σ.
    let logs: Vec<f64> = (0..g.len())
        .map(|i| g.path(i).stocks.iter().map(|r| (1.0 + r).ln()).sum())
        .collect();
    let mean = logs.iter().sum::<f64>() / logs.len() as f64;
    let sd = (logs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / logs.len() as f64).sqrt();
    assert!((mean - (0.07 - 0.5 * 0.0225)).abs() < 0.01, "{mean}");
    assert!((sd - 0.15).abs() < 0.01, "{sd}");
    let p = g.path(0);
    assert!((p.bonds[0] - monthly(0.02)).abs() < 1e-15);
    assert_eq!(p.inflation[0], 0.01);
}

#[test]
fn empty_sources() {
    let ds = DataSet::default();
    let f = fixed();
    let start = YearMonth::new(2030, 1);
    let b = |paths| Bootstrap {
        data: &ds,
        fixed: &f,
        start,
        months: 1,
        params: BootstrapParams {
            paths,
            block: 12.0,
            seed: 1,
        },
    };
    assert!(b(0).is_empty() && !b(3).is_empty());
    let p = |paths| Parametric {
        fixed: &f,
        start,
        months: 1,
        params: ParametricParams {
            paths,
            ..Default::default()
        },
        correlated: None,
    };
    assert!(p(0).is_empty() && !p(3).is_empty());
}

/// #103: Annual series, start in July: January to June of the start year from the first year drawn, July to
/// December of the previous year from the year before (circular).
#[test]
fn issue_103_yearly_bootstrap_pre_run_by_calendar_year() {
    let n = 20;
    let ds = DataSet {
        name: "j".into(),
        freq: Freq::Yearly,
        first: YearMonth::new(1950, 1),
        stocks: (0..n).map(|i| i as f64 * 0.01).collect(),
        bonds: vec![0.0; n],
        inflation: vec![0.0; n],
        ..Default::default()
    };
    let f = fixed();
    let b = Bootstrap {
        data: &ds,
        fixed: &f,
        start: YearMonth::new(2030, 7),
        months: 24,
        params: BootstrapParams {
            paths: 50,
            block: 12.0,
            seed: 3,
        },
    };
    let mut wrapped = false;
    for k in 0..b.len() {
        let p = b.path(k);
        let i0 = (((1.0 + p.stocks[0]).powi(12) - 1.0) / 0.01).round() as usize;
        let prev = (i0 + n - 1) % n;
        wrapped |= i0 == 0;
        assert_eq!(p.pre_stocks.len(), PRE_MONTHS);
        for r in &p.pre_stocks[..6] {
            assert!((r - monthly(ds.stocks[prev])).abs() < 1e-12, "Vorjahr");
        }
        for r in &p.pre_stocks[6..] {
            assert_eq!(*r, p.stocks[0], "Startjahr");
        }
    }
    assert!(wrapped, "kein Pfad beginnt am Anfang der Reihe");
}

// Annual series: one value per calendar year, block length in years (block / 12).
#[test]
fn yearly_bootstrap_block_length_in_years() {
    let n = 50;
    let ds = DataSet {
        name: "j".into(),
        freq: Freq::Yearly,
        first: YearMonth::new(1950, 1),
        stocks: (0..n).map(|i| i as f64 * 0.01).collect(),
        bonds: vec![0.0; n],
        inflation: vec![0.0; n],
        ..Default::default()
    };
    let f = fixed();
    let b = Bootstrap {
        data: &ds,
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 30 * 12,
        params: BootstrapParams {
            paths: 200,
            block: 120.0,
            seed: 9,
        },
    };
    let index = |r: f64| ((1.0 + r).powi(12) - 1.0) / 0.01;
    let (mut steps, mut follow) = (0, 0);
    for k in 0..b.len() {
        let p = b.path(k);
        for y in 0..30 {
            // within a year the same value
            assert_eq!(p.stocks[12 * y], p.stocks[12 * y + 11]);
        }
        for y in 1..30 {
            let (a, c) = (
                index(p.stocks[12 * (y - 1)]).round() as usize,
                index(p.stocks[12 * y]).round() as usize,
            );
            steps += 1;
            if c == (a + 1) % n {
                follow += 1;
            }
        }
    }
    // Mean block length 10 years ⇒ new block with probability 0.1; otherwise the following year 0.9 + 0.1/50.
    let share = follow as f64 / steps as f64;
    assert!((share - 0.902).abs() < 0.03, "{share}");
}

#[test]
fn parametric_with_two_degrees_of_freedom_is_random() {
    let f = fixed();
    let q = ParametricParams {
        paths: 1,
        df: 2.0,
        jump_lambda: 0.0,
        ..Default::default()
    };
    let g = Parametric {
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 24,
        params: q,
        correlated: None,
    };
    let p = g.path(0);
    assert!(p.stocks.windows(2).any(|w| w[0] != w[1]));
}

/// Cumulative distribution function of the Student-t distribution with `df` ≥ 1, numerically: with x = √df·tan θ the density is
/// proportional to cos^(df−1) θ on (−π/2, π/2) (Simpson's rule).
fn t_cdf(df: f64, t: f64) -> f64 {
    let integral = |b: f64| {
        let (a, n) = (-std::f64::consts::FRAC_PI_2, 20_000);
        let h = (b - a) / n as f64;
        let f = |x: f64| x.cos().max(0.0).powf(df - 1.0);
        let inner: f64 = (1..n)
            .map(|i| f(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 })
            .sum();
        (f(a) + inner + f(b)) * h / 3.0
    };
    integral((t / df.sqrt()).atan()) / integral(std::f64::consts::FRAC_PI_2)
}

// #132/AK4: The Student-t draw (Bailey) has the distribution function of the t-distribution, for the default df = 6
// (separate computation with ∛w), integer and non-integer df and df ≤ 2 (infinite variance).
// slow: 200'000 draws for each of six degrees of freedom
#[test]
fn issue_132_ak4_student_t_matches_distribution() {
    assert!((t_cdf(1.0, 1.0) - 0.75).abs() < 1e-9, "Cauchy");
    assert!((t_cdf(2.0, 1.0) - (0.5 + 0.5 / 3f64.sqrt())).abs() < 1e-9);
    let n = 200_000;
    for (k, df) in [1.0, 2.0, 2.5, 4.5, 6.0, 30.0].into_iter().enumerate() {
        let mut r = Rng::new(132, k as u64);
        let xs: Vec<f64> = (0..n).map(|_| r.student_t(df)).collect();
        assert!(xs.iter().all(|x| x.is_finite()), "df {df}");
        for t in [-3.0, -1.5, -0.5, 0.0, 0.3, 1.0, 2.0, 4.0] {
            let share = xs.iter().filter(|&&x| x <= t).count() as f64 / n as f64;
            let exact = t_cdf(df, t);
            assert!((share - exact).abs() < 0.005, "df {df}, t {t}: {share} statt {exact}");
        }
    }
}

// #132/AK4: The jumps per day are Poisson distributed, even though only the distance to the next jump day is drawn;
// without jumps (λ = 0) no random number is used.
#[test]
fn issue_132_ak4_jumps_are_poisson_per_day() {
    for (k, lambda) in [0.3, 0.02, 0.001].into_iter().enumerate() {
        let mut r = Rng::new(132, 100 + k as u64);
        let mut j = Jumps::new(lambda, &mut r);
        let days = 2_000_000;
        let mut count = [0usize; 4];
        for _ in 0..days {
            count[(j.today(&mut r) as usize).min(3)] += 1;
        }
        let pois = |m: i32| (-lambda).exp() * lambda.powi(m) / (1..=m).product::<i32>().max(1) as f64;
        for (m, &c) in count.iter().enumerate().take(3) {
            let exact = pois(m as i32);
            let sd = (exact * (1.0 - exact) / days as f64).sqrt();
            assert!(
                (c as f64 / days as f64 - exact).abs() < 5.0 * sd + 1e-7,
                "λ {lambda}, {m} Sprünge: {} statt {exact}",
                c as f64 / days as f64
            );
        }
    }
    let mut r = Rng::new(1, 0);
    let mut j = Jumps::new(0.0, &mut r);
    assert!((0..10_000).all(|_| j.today(&mut r) == 0));
    assert_eq!(r.next_u64(), Rng::new(1, 0).next_u64(), "keine Zufallszahl verbraucht");
}

// #132/AK4: Annual log return of a path with price jumps: mean (μ − σ²/2) + λ·μJ, variance σ² plus that of the jumps
// (per day N·(μJ + σJ·Z) with N Poisson(λ·dt): E[N²]·(μJ² + σJ²) − (E[N]·μJ)²).
// slow: 20'000 parametric paths with price jumps
#[test]
fn issue_132_ak4_path_with_jumps_matches_model() {
    let f = fixed();
    let (mu, sigma, lam, jm, js) = (0.07, 0.15, 2.0, -0.1, 0.05);
    let g = Parametric {
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 12,
        params: ParametricParams {
            paths: 20_000,
            mu,
            sigma,
            df: 4.5,
            jump_lambda: lam,
            jump_mu: jm,
            jump_sigma: js,
            seed: 3,
            auto: false,
            ..Default::default()
        },
        correlated: None,
    };
    let logs: Vec<f64> = (0..g.len())
        .map(|i| g.path(i).stocks.iter().map(|r| (1.0 + r).ln()).sum())
        .collect();
    let n = logs.len() as f64;
    let mean = logs.iter().sum::<f64>() / n;
    let var = logs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
    let days = (12 * TRADING_DAYS) as f64;
    let l = lam / days;
    let jump_var = days * ((l + l * l) * (jm * jm + js * js) - (l * jm).powi(2));
    let (m0, v0) = (mu - 0.5 * sigma * sigma + lam * jm, sigma * sigma + jump_var);
    assert!((mean - m0).abs() < 4.0 * (v0 / n).sqrt(), "{mean} statt {m0}");
    assert!((var / v0 - 1.0).abs() < 0.05, "{var} statt {v0}");
}

// Same seed ⇒ same paths, also across versions. A deliberate change of the random number generator or
// of the model needs, like the golden files, a justification in the issue (then set the values anew).
#[test]
fn parametric_paths_are_stable_across_versions() {
    let f = fixed();
    let q = ParametricParams {
        paths: 1,
        df: 2.0,
        jump_lambda: 3.0,
        ..Default::default()
    };
    let g = Parametric {
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 3,
        params: q,
        correlated: None,
    };
    let p = g.path(0);
    // Tolerance for small differences of the math library between platforms.
    // #103: Since the lead-in (12 months before the path from the same stream) the path starts with the 13th month.
    // #132: new values (Student-t after Bailey, jumps via the distance to the next jump day).
    let expected = [-0.028948303776431428, 0.022424257414504822, 0.004603269924865483];
    for (a, b) in p.stocks.iter().zip(expected) {
        assert!((a - b).abs() < 1e-9, "{:?}", p.stocks);
    }
    // Without jumps and with a normal distribution (no random numbers are drawn for jumps).
    let q = ParametricParams {
        paths: 1,
        df: 0.0,
        jump_lambda: 0.0,
        ..Default::default()
    };
    let p = Parametric {
        fixed: &f,
        start: YearMonth::new(2030, 1),
        months: 3,
        params: q,
        correlated: None,
    }
    .path(0);
    let expected = [0.02816194106109493, 0.04537789657227864, 0.08217147870817776];
    for (a, b) in p.stocks.iter().zip(expected) {
        assert!((a - b).abs() < 1e-9, "{:?}", p.stocks);
    }
    // #103: The lead-in is the 12 months before from the same stream; its first months are the earlier values
    // of the path (before #103 the path itself).
    assert_eq!(p.pre_stocks.len(), PRE_MONTHS);
    let before = [0.06842020080156996, 0.08498775592559737, 0.0484071107147952];
    for (a, b) in p.pre_stocks.iter().zip(before) {
        assert!((a - b).abs() < 1e-9, "{:?}", p.pre_stocks);
    }
}
