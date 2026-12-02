use super::*;

const CSV: &str = "Years,Stocks,Bonds,Inflation,,\n2000,0.1,0.02,0.01,,\n2001,-0.1,0.03,0.02,,\n2002,0.2,0.01,0.0,,\n";

#[test]
fn parse_yearly_csv() {
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    assert_eq!(ds.freq, Freq::Yearly);
    assert_eq!(ds.first, YearMonth::new(2000, 1));
    assert_eq!(ds.last(), YearMonth::new(2002, 12));
    assert_eq!(ds.stocks, vec![0.1, -0.1, 0.2]);
}

#[test]
fn rejects_garbage() {
    let err = DataSet::parse_csv("t", "Years,Stocks,Bonds,Inflation\n2000,+AC0-0.1,0,0\n").unwrap_err();
    assert!(err.to_string().contains("line 2"));
}

#[test]
fn geometric_extension() {
    let ex = Extrapolation {
        method: ExtrapolationMethod::Geometric,
        range: 2,
    };
    let v = extend(&[0.1, 0.21], 3, &ex, 0.0, 1);
    let expected = (1.1f64 * 1.21).sqrt() - 1.0;
    assert!((v[2] - expected).abs() < 1e-12);
}

#[test]
fn yearly_path_by_calendar_year() {
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    let fixed = FixedCurves {
        stocks: Curve::constant(0.0),
        bonds: Curve::constant(0.0),
        inflation: Curve::constant(0.0),
        saron: Curve::constant(0.0),
    };
    // Start in November 2030: Nov/Dec use 2000, from January 2031 the year 2001.
    let p = historical_path(
        &ds,
        YearMonth::new(2000, 11),
        YearMonth::new(2030, 11),
        3,
        &Default::default(),
        &fixed,
    )
    .unwrap();
    assert!((p.stocks[0] - monthly(0.1)).abs() < 1e-15);
    assert!((p.stocks[2] - monthly(-0.1)).abs() < 1e-15);
    assert_eq!(rolling_starts(&ds, YearMonth::new(2030, 11), 3).len(), 2);
}

/// #103: Lead-in with annual data by calendar year: start November 2030 with the year 2001 ⇒ November and December
/// 2029 from 2000, January to October 2030 from 2001; without a previous year in the series only the months of the start year.
#[test]
fn issue_103_yearly_pre_run_by_calendar_year() {
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    let path = |hist: i32| {
        historical_path(
            &ds,
            YearMonth::new(hist, 11),
            YearMonth::new(2030, 11),
            3,
            &Default::default(),
            &flat(),
        )
        .unwrap()
    };
    let p = path(2001);
    assert_eq!(p.pre_stocks.len(), PRE_MONTHS);
    close(p.pre_stocks[0], monthly(0.1));
    close(p.pre_stocks[1], monthly(0.1));
    for r in &p.pre_stocks[2..] {
        close(*r, monthly(-0.1));
    }
    let p = path(2000);
    assert_eq!(p.pre_stocks.len(), 10, "Januar bis Oktober aus 2000");
    close(p.pre_stocks[0], monthly(0.1));
}

/// #103: Lead-in with monthly data: the real 12 months before the historical start, fewer at the start of the series.
#[test]
fn issue_103_monthly_pre_run_takes_the_months_before_the_start() {
    let ds = DataSet {
        name: "t".into(),
        freq: Freq::Monthly,
        first: YearMonth::new(2000, 1),
        stocks: (0..40).map(|i| i as f64 / 1000.0).collect(),
        bonds: vec![0.0; 40],
        inflation: vec![0.0; 40],
        ..Default::default()
    };
    let path =
        |hist: YearMonth| historical_path(&ds, hist, YearMonth::new(2030, 7), 6, &Default::default(), &flat()).unwrap();
    let p = path(YearMonth::new(2001, 9)); // Position 20
    let expected: Vec<f64> = (8..20).map(|i| i as f64 / 1000.0).collect();
    assert_eq!(p.pre_stocks, expected);
    close(p.stocks[0], 0.020);
    let p = path(YearMonth::new(2000, 6)); // Position 5
    assert_eq!(p.pre_stocks, vec![0.0, 0.001, 0.002, 0.003, 0.004]);
    assert!(path(YearMonth::new(2000, 1)).pre_stocks.is_empty());
}

/// #103: Fixed returns: lead-in with the rate of the start month.
#[test]
fn issue_103_fixed_pre_run_uses_the_start_rate() {
    let mut c = flat();
    c.stocks = Curve::constant(0.06);
    let p = fixed_path(&c, YearMonth::new(2030, 7), 3);
    assert_eq!(p.pre_stocks, vec![monthly(0.06); PRE_MONTHS]);
}

fn flat() -> FixedCurves {
    FixedCurves {
        stocks: Curve::constant(0.0),
        bonds: Curve::constant(0.0),
        inflation: Curve::constant(0.0),
        saron: Curve::constant(0.0),
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} != {b}");
}

// #40: Name, empty series, means for annual and monthly series.
#[test]
fn name_empty_and_averages() {
    let y = DataSet::parse_csv("Jahre", CSV).unwrap();
    assert_eq!(y.name, "Jahre");
    assert!(DataSet::default().is_empty() && !y.is_empty());
    let (s, b, i) = y.averages();
    close(s, (1.1f64 * 0.9 * 1.2).powf(1.0 / 3.0) - 1.0);
    close(b, (1.02f64 * 1.03 * 1.01).powf(1.0 / 3.0) - 1.0);
    close(i, (1.01f64 * 1.02 * 1.0).powf(1.0 / 3.0) - 1.0);

    // 24 months from January 2000: stocks 1 % per month, inflation (annual rate) in December 2 % or 5 %.
    let mut csv = String::from("Date,Stocks,Bonds,Inflation\n");
    for k in 0..24 {
        let m = YearMonth::new(2000, 1).plus(k);
        let infl = match k {
            11 => 0.02,
            23 => 0.05,
            _ => 0.5,
        };
        csv.push_str(&format!("{},0.01,0.002,{infl}\n", m.iso()));
    }
    let m = DataSet::parse_csv("m", &csv).unwrap();
    let (s, b, i) = m.averages();
    close(s, 1.01f64.powi(12) - 1.0);
    close(b, 1.002f64.powi(12) - 1.0);
    close(i, (1.02f64 * 1.05).sqrt() - 1.0);
    // Without December no inflation
    let short = DataSet::parse_csv("k", "Date,Stocks,Bonds,Inflation\n2000-01,0.01,0,0.02\n").unwrap();
    assert!(short.averages().2.is_nan());
}

#[test]
fn historical_start_must_lie_in_the_series() {
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    let path =
        |start: YearMonth| historical_path(&ds, start, YearMonth::new(2030, 1), 12, &Default::default(), &flat());
    assert!(path(YearMonth::new(1999, 12)).is_err());
    assert!(path(YearMonth::new(2002, 12)).is_ok());
    assert!(path(YearMonth::new(2003, 1)).is_err());
}

#[test]
fn short_series_are_extended_from_the_first_entry() {
    let avg = Extrapolation {
        method: ExtrapolationMethod::Average,
        range: 30,
    };
    // Annual series from the first year: 3 years of data, 5 years of simulation.
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    let p = historical_path(&ds, YearMonth::new(2000, 1), YearMonth::new(2030, 1), 60, &avg, &flat()).unwrap();
    assert_eq!(p.stocks.len(), 60);
    close(p.stocks[36], monthly((0.1 - 0.1 + 0.2) / 3.0));
    // Monthly series from the first month: 3 months of data, 5 months of simulation.
    let m = DataSet::parse_csv(
        "m",
        "Date,Stocks,Bonds,Inflation\n2000-01,0.01,0,0\n2000-02,0.02,0,0\n2000-03,0.03,0,0\n",
    )
    .unwrap();
    let p = historical_path(&m, YearMonth::new(2000, 1), YearMonth::new(2030, 1), 5, &avg, &flat()).unwrap();
    close(p.stocks[3], 0.02);
}

#[test]
fn rolling_starts_need_the_whole_period() {
    let ds = DataSet::parse_csv("t", CSV).unwrap();
    // 2 calendar years: starts 2000 and 2001
    assert_eq!(rolling_starts(&ds, YearMonth::new(2030, 1), 24).len(), 2);
    // 3 calendar years (exactly the length of the series): one start
    assert_eq!(
        rolling_starts(&ds, YearMonth::new(2030, 1), 36),
        vec![YearMonth::new(2000, 1)]
    );
    assert!(rolling_starts(&ds, YearMonth::new(2030, 1), 48).is_empty());
    let m = DataSet::parse_csv("m", "Date,Stocks,Bonds,Inflation\n2000-01,0.01,0,0\n2000-02,0.02,0,0\n").unwrap();
    assert_eq!(
        rolling_starts(&m, YearMonth::new(2030, 1), 2),
        vec![YearMonth::new(2000, 1)]
    );
    assert_eq!(rolling_starts(&m, YearMonth::new(2030, 1), 1).len(), 2);
    assert!(rolling_starts(&m, YearMonth::new(2030, 1), 3).is_empty());
}

#[test]
fn extension_window_length_and_methods() {
    // Monthly values: window = range years × 12 values.
    let mut v = vec![0.0; 12];
    v.extend([0.12; 12]);
    let avg = Extrapolation {
        method: ExtrapolationMethod::Average,
        range: 1,
    };
    let out = extend(&v, 25, &avg, 0.0, 12);
    assert_eq!(out.len(), 25);
    close(out[24], 0.12);
    let out = extend(
        &[0.0, 0.3],
        3,
        &Extrapolation {
            method: ExtrapolationMethod::Average,
            range: 2,
        },
        0.0,
        1,
    );
    close(out[2], 0.15);
    let fixed = Extrapolation {
        method: ExtrapolationMethod::Fixed,
        range: 1,
    };
    assert_eq!(extend(&[0.5, 0.6], 4, &fixed, 0.07, 1), vec![0.5, 0.6, 0.07, 0.07]);
    assert_eq!(extend(&[0.5, 0.6], 1, &fixed, 0.07, 1), vec![0.5, 0.6]);
}
