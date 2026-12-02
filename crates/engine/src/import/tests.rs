#[test]
fn imported_series_use_the_info_of_the_shipped_files() {
    let info = |file: &str| {
        let text = crate::library::BUILTIN.iter().find(|(f, _)| *f == file).unwrap().1;
        crate::market::DataSet::parse_csv(file, text)
            .unwrap()
            .meta
            .info
            .unwrap()
    };
    assert_eq!(info("Shiller USD.csv"), msg!(series_info_shiller_usd));
    assert_eq!(info("Shiller CHF.csv"), msg!(series_info_shiller_chf));
    assert_eq!(info(crate::library::CH_BONDS_FILE), msg!(series_info_ch_bonds));
}

use super::*;

fn f(v: f64) -> Data {
    Data::Float(v)
}
fn s(v: &str) -> Data {
    Data::String(v.into())
}

#[test]
fn shiller_months() {
    assert_eq!(shiller_month(1871.01), Some(YearMonth::new(1871, 1)));
    assert_eq!(shiller_month(2025.1), Some(YearMonth::new(2025, 10)));
    assert_eq!(shiller_month(2025.12), Some(YearMonth::new(2025, 12)));
}

#[test]
fn shiller_returns_from_real_indices() {
    let mut rows = vec![
        vec![s(""), s("Consumer"), s("Real Total"), s("Real Total")],
        vec![s("Date"), s("CPI"), s("Return Price"), s("Bond Returns")],
    ];
    // CPI rises 1 % per month; real stock index +2 %, real bond index constant.
    for i in 0..14 {
        let m = 2000.0 + (i % 12 + 1) as f64 / 100.0 + (i / 12) as f64;
        rows.push(vec![
            f(m),
            f(100.0 * 1.01f64.powi(i)),
            f(50.0 * 1.02f64.powi(i)),
            f(10.0),
        ]);
    }
    let ds = shiller_dataset(&parse_shiller(&rows).unwrap()).unwrap();
    assert_eq!(ds.first, YearMonth::new(2001, 1));
    assert_eq!(ds.len(), 2);
    assert!((ds.stocks[0] - (1.02 * 1.01 - 1.0)).abs() < 1e-12);
    assert!((ds.bonds[0] - 0.01).abs() < 1e-12);
    assert!((ds.inflation[0] - (1.01f64.powi(12) - 1.0)).abs() < 1e-12);
}

#[test]
fn snb_cube_and_chf() {
    let fx = parse_snb("\u{feff}\"CubeId\";\"devkum\"\n\"PublishingDate\";\"2026-11-02 14:30\"\n\n\"Date\";\"D0\";\"D1\";\"Value\"\n\"2000-12\";\"M0\";\"USD1\";\"2\"\n\"2001-01\";\"M0\";\"USD1\";\"2.2\"\n\"2001-01\";\"M1\";\"USD1\";\n").unwrap();
    assert_eq!(fx.get("M0/USD1").unwrap().len(), 2);
    let cpi = parse_snb("\"CubeId\";\"plkopr\"\n\n\"Date\";\"D0\";\"Value\"\n\"2000-01\";\"LD2010100\";\"100\"\n\"2001-01\";\"LD2010100\";\"102\"\n").unwrap();
    let snb = SnbData::from_cubes(&[fx, cpi]).unwrap();
    let usd = DataSet {
        name: "u".into(),
        freq: Freq::Monthly,
        first: YearMonth::new(2001, 1),
        stocks: vec![0.1],
        bonds: vec![0.0],
        inflation: vec![0.03],
        ..Default::default()
    };
    let chf = to_chf(&usd, &snb).unwrap();
    assert!((chf.stocks[0] - (1.1 * 1.1 - 1.0)).abs() < 1e-12);
    assert!((chf.bonds[0] - 0.1).abs() < 1e-12);
    assert!((chf.inflation[0] - 0.02).abs() < 1e-12);
    assert!(chf.saron.as_ref().unwrap()[0].is_nan());
    assert_eq!(chf.currency(), Some("CHF"));
    // Round trip through CSV.
    let back = DataSet::parse_csv("x", &chf.to_csv()).unwrap();
    assert_eq!(back.meta, chf.meta);
    assert!((back.stocks[0] - chf.stocks[0]).abs() < 1e-9);
    assert!(back.saron.unwrap()[0].is_nan());
}

#[test]
fn builtin_snb_data() {
    let d = SnbData::builtin();
    assert!(d.usd_chf.contains_key(&YearMonth::new(1921, 1)));
    assert!(d.cpi.contains_key(&YearMonth::new(1921, 1)));
    assert!(d.saron.contains_key(&YearMonth::new(2000, 1)));
    assert!(d.ch_yield10.contains_key(&YearMonth::new(1988, 1)));
}

#[test]
fn par_bond_returns() {
    // Unchanged yield: price stays at par, income = one monthly coupon.
    for y in [0.04, 0.0, -0.005] {
        assert!((bond_return(y, y) - y / 12.0).abs() < 1e-12, "{y}");
    }
    // Yield rises by 1 percentage point: loss about duration (~8.5) × 1 %.
    let r = bond_return(0.02, 0.03);
    assert!(r < -0.08 && r > -0.09, "{r}");
}

fn shiller_rows(months: usize) -> Vec<Vec<Data>> {
    // Header in the first row (no rows above it).
    let mut rows = vec![vec![
        s("Date"),
        s("CPI"),
        s("Real Total Return Price"),
        s("Real Total Bond Returns"),
    ]];
    for i in 0..months {
        let m = 2000.0 + (i % 12 + 1) as f64 / 100.0 + (i / 12) as f64;
        rows.push(vec![f(m), f(100.0 + i as f64), f(50.0), f(10.0)]);
    }
    rows
}

// #40: Cells as integer or text; header at the very top; values ≤ 0 are missing; at least 13 months.
#[test]
fn shiller_cells_header_and_minimum() {
    assert_eq!(cell_num(Some(&Data::Int(7))), Some(7.0));
    assert_eq!(cell_num(Some(&s(" 3.5 "))), Some(3.5));
    assert_eq!(cell_num(Some(&s("x"))), None);
    assert_eq!(cell_num(Some(&Data::Empty)), None);

    let raw = parse_shiller(&shiller_rows(13)).unwrap();
    assert_eq!(raw.cpi.len(), 13);
    assert!(parse_shiller(&shiller_rows(12)).is_err());

    let mut rows = shiller_rows(13);
    rows[2][3] = f(0.0);
    let raw = parse_shiller(&rows).unwrap();
    assert!(!raw.real_tr_bonds.contains_key(&YearMonth::new(2000, 2)));
    assert_eq!(raw.real_tr_bonds.len(), 12);
}

#[test]
fn shiller_dataset_stops_at_the_first_gap() {
    let mut rows = shiller_rows(20);
    rows[17][2] = f(0.0); // stock index missing in May 2001
    let ds = shiller_dataset(&parse_shiller(&rows).unwrap()).unwrap();
    assert_eq!(ds.name, "Shiller USD");
    assert_eq!(ds.first, YearMonth::new(2001, 1));
    assert_eq!(ds.len(), 4);
}

#[test]
fn snb_files_need_id_and_header() {
    assert!(parse_snb("\"CubeId\";\"devkum\"\n").is_err());
    assert!(parse_snb("\"Date\";\"D0\";\"Value\"\n\"2000-01\";\"M0\";\"1\"\n").is_err());

    let tmp = tempfile::Builder::new().prefix("vivaplan-snb-").tempdir().unwrap();
    let dir = tmp.path();
    let path = dir.join("snb-devkum.csv");
    std::fs::write(&path, BUILTIN_SNB[0].1).unwrap();
    let cube = read_snb(&path).unwrap();
    assert_eq!(cube.id, "devkum");
    assert!(cube.get(CUBE_FX.1).is_some_and(|s| s.len() > 1000));
}

#[test]
fn unknown_cube_and_csv_extract() {
    let unknown = SnbCube {
        id: "fremd".into(),
        ..Default::default()
    };
    let e = SnbData::from_cubes(std::slice::from_ref(&unknown))
        .unwrap_err()
        .to_string();
    assert!(e.contains("is not used"), "{e}");
    assert!(SnbData::extract_csv(&unknown).is_err());

    // Extract and back: the same series for each of the four cubes.
    for (_, text) in BUILTIN_SNB {
        let cube = parse_snb(text).unwrap();
        let back = parse_snb(&SnbData::extract_csv(&cube).unwrap()).unwrap();
        assert_eq!(back.id, cube.id);
        assert_eq!(back.published, cube.published);
        assert_eq!(back.series.len(), 1);
        let (key, series) = back.series.iter().next().unwrap();
        assert_eq!(cube.get(key), Some(series), "{}", cube.id);
    }
}

#[test]
fn chf_and_ch_bond_series_names_and_checks() {
    let snb = SnbData::builtin();
    let usd = DataSet {
        name: "u".into(),
        freq: Freq::Monthly,
        first: YearMonth::new(2001, 1),
        stocks: vec![0.1, 0.0],
        bonds: vec![0.0, 0.0],
        inflation: vec![0.0, 0.0],
        ..Default::default()
    };
    let chf = to_chf(&usd, &snb).unwrap();
    assert_eq!(chf.name, "Shiller CHF");
    let ch = with_ch_bonds(&chf, &snb).unwrap();
    assert_eq!(ch.name, "Shiller CHF + CH-Obligationen");
    // A monthly series in USD cannot be combined.
    let mut in_usd = usd.clone();
    in_usd.meta.currency = Some("USD".into());
    assert!(with_ch_bonds(&in_usd, &snb).is_err());
}

/// #187/AK2: a file that cannot be read is an error (not an empty series).
#[test]
fn issue_187_ak2_shiller_file_missing_is_an_error() {
    let tmp = tempfile::Builder::new().prefix("vivaplan-missing-").tempdir().unwrap();
    let path = tmp.path().join("missing.xlsx");
    assert!(read_shiller(&path).is_err());
}

fn months(from: YearMonth, values: &[f64]) -> Monthly {
    values
        .iter()
        .enumerate()
        .map(|(i, v)| (from.plus(i as i32), *v))
        .collect()
}

/// #187/AK2: conversion to CHF and Swiss bonds when the SNB data starts after the first month of the series: the
/// series is cut to the covered months; notes on stocks of the USD series are kept.
#[test]
fn issue_187_ak2_conversion_starts_with_the_covered_months() {
    let jan = YearMonth::new(2001, 1);
    let snb = SnbData {
        usd_chf: months(YearMonth::new(2000, 12), &[2.0, 2.0, 2.0]),
        cpi: months(YearMonth::new(2000, 1), &[100.0; 15]),
        ch_yield10: months(jan, &[0.03, 0.03]),
        ..Default::default()
    };
    let usd = DataSet {
        name: "u".into(),
        freq: Freq::Monthly,
        first: YearMonth::new(2000, 11),
        stocks: vec![0.0; 4],
        bonds: vec![0.0; 4],
        inflation: vec![0.0; 4],
        meta: Meta {
            notes: vec![
                msg!(plain_text, text = "Stocks: own note"),
                msg!(plain_text, text = "Aktien: eigene Notiz"),
                msg!(plain_text, text = "Other note"),
            ],
            ..Default::default()
        },
        ..Default::default()
    };
    let chf = to_chf(&usd, &snb).unwrap();
    assert_eq!((chf.first, chf.len()), (jan, 2));
    let notes: Vec<&str> = chf.meta.notes.iter().map(|n| n.text()).collect();
    assert!(notes.contains(&"Stocks: own note"), "{notes:?}");
    assert!(notes.contains(&"Aktien: eigene Notiz"), "{notes:?}");
    assert!(!notes.contains(&"Other note"), "{notes:?}");
    let ch = with_ch_bonds(&chf, &snb).unwrap();
    assert_eq!((ch.first, ch.len()), (YearMonth::new(2001, 2), 1));
}
