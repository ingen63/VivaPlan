use super::*;

fn data(lines: &str) -> JstData {
    JstData::parse_csv(&format!("year,iso,{}\n{lines}", COLUMNS.join(","))).unwrap()
}

#[test]
fn chf_return_converts_with_year_end_rates() {
    // CHF 2 per USD → 2.2; country: 4 per USD → 4 (CHF per unit 0.5 → 0.55, +10 %).
    let d = data(
        "1999,CHE,1,1,2,100,0,0,,\n2000,CHE,1,1,2.2,102,0.05,0.01,,\n1999,USA,1,1,4,,,,,\n2000,USA,1,1,4,,0.2,,,\n",
    );
    assert!((d.chf_return("USA", 2000, Asset::Stocks).unwrap() - (1.2 * 0.55 / 0.5 - 1.0)).abs() < 1e-12);
    assert!((d.chf_return("CHE", 2000, Asset::Stocks).unwrap() - 0.05).abs() < 1e-12);
    assert!(d.chf_return("USA", 2000, Asset::Bonds).is_none());
    assert!((d.ch_inflation(2000).unwrap() - 0.02).abs() < 1e-12);
}

#[test]
fn weights_use_real_gdp_of_the_previous_year_and_skip_missing_countries() {
    // Previous year: CHE 1 × 10 = 10, USA 3 × 10 = 30 → 25 % / 75 %
    let d = data(
            "1999,CHE,10,1,1,,,,,\n2000,CHE,99,99,1,,0.1,,,\n1999,USA,10,3,1,,,,,\n2000,USA,1,1,1,,0.3,,,\n1999,DEU,10,5,1,,,,,\n2000,DEU,1,1,1,,,,,\n",
        );
    let r = d.weighted(&["CHE", "USA", "DEU"], 2000, Asset::Stocks).unwrap();
    assert!((r - (0.25 * 0.1 + 0.75 * 0.3)).abs() < 1e-12, "{r}");
    assert_eq!(d.weights(&["CHE", "USA", "DEU"], 2000, Asset::Stocks).len(), 2);
    assert_eq!(
        d.gaps(&["CHE", "DEU"], 2000, 2000, Asset::Stocks),
        vec![("DEU".to_string(), 2000)]
    );
    assert!(d.weighted(&["DEU"], 2000, Asset::Stocks).is_none());
}

#[test]
fn excluded_country_years_have_no_return() {
    let d = data("1922,CHE,1,1,1,,,,,\n1923,CHE,1,1,1,,,,,\n1922,DEU,1,1,1,,,,,\n1923,DEU,1,1,1,,5,,,\n");
    assert!(d.chf_return("DEU", 1923, Asset::Stocks).is_none());
}

#[test]
fn csv_round_trip_and_errors() {
    let d = data("2000,CHE,1.5,2,,,,0.01,0.04,0.02\n");
    assert_eq!(JstData::parse_csv(&d.to_csv()).unwrap(), d);
    assert!(JstData::parse_csv("").is_err());
    assert!(JstData::parse_csv("year,iso\n").is_err());
    assert!(JstData::parse_csv(&format!("year,iso,{}\n2000,CHE,x,,,,,,,\n", COLUMNS.join(","))).is_err());
    assert!(JstData::parse_csv(&format!("year,iso,{}\n2000,CHE\n", COLUMNS.join(","))).is_err());
}

fn s(t: &str) -> Data {
    Data::String(t.to_string())
}

fn header() -> Vec<Data> {
    let mut h = vec![s("year"), s("iso")];
    h.extend(COLUMNS.iter().map(|c| s(c)));
    h
}

/// Row of the raw table: year, country and the eight values.
fn raw_row(year: Data, iso: Data, values: [Data; 8]) -> Vec<Data> {
    let mut r = vec![year, iso];
    r.extend(values);
    r
}

fn empty8() -> [Data; 8] {
    std::array::from_fn(|_| Data::Empty)
}

#[test]
fn from_rows_reads_numbers_in_all_cell_types_and_skips_other_rows() {
    let mut vals = empty8();
    vals[0] = Data::Float(1.5); // pop
    vals[1] = Data::Int(7); // rgdpmad
    vals[2] = s(" 2.5 "); // xrusd as text
    vals[3] = s("keine Zahl"); // cpi: unreadable text → missing
    vals[4] = Data::Float(f64::NAN); // eq_tr: not finite → missing
    vals[5] = Data::Bool(true); // bond_tr: other cell type → missing

    // Order: main row, year as integer and country with spaces, country outside the regions,
    // country not text, without year, year unreadable, short row without country
    let rows = vec![
        header(),
        raw_row(Data::Float(2000.0), s("CHE"), vals),
        raw_row(Data::Int(2001), s(" USA "), empty8()),
        raw_row(Data::Float(2000.0), s("XXX"), empty8()),
        raw_row(Data::Float(2000.0), Data::Float(1.0), empty8()),
        raw_row(Data::Empty, s("DEU"), empty8()),
        raw_row(s("abc"), s("FRA"), empty8()),
        vec![Data::Float(2000.0)],
    ];
    let d = JstData::from_rows(&rows).unwrap();
    let r = d.row("CHE", 2000).unwrap();
    assert_eq!(r.pop, Some(1.5));
    assert_eq!(r.rgdpmad, Some(7.0));
    assert_eq!(r.xrusd, Some(2.5));
    assert_eq!((r.cpi, r.eq_tr, r.bond_tr, r.bond_rate), (None, None, None, None));
    assert_eq!(d.row("USA", 2001), Some(&Row::default()));
    assert_eq!(d.last_year(), 2001);
    assert!(d.row("XXX", 2000).is_none() && d.row("DEU", 2000).is_none() && d.row("FRA", 2000).is_none());
    // Text in the year is read as a number
    let rows = vec![header(), raw_row(s("1999"), s("CHE"), empty8())];
    assert!(JstData::from_rows(&rows).unwrap().row("CHE", 1999).is_some());
}

#[test]
fn from_rows_reports_empty_tables_missing_columns_and_missing_countries() {
    let msg = |r: Result<JstData>| match r {
        Err(Error::Invalid(m)) => m,
        other => panic!("Fehler erwartet: {other:?}"),
    };
    assert!(msg(JstData::from_rows(&[])).contains("empty"));
    let mut no_iso = header();
    no_iso.remove(1);
    assert!(msg(JstData::from_rows(&[no_iso])).contains("“iso”"));
    let mut no_bill = header();
    no_bill.pop();
    assert!(msg(JstData::from_rows(&[no_bill])).contains("“bill_rate”"));
    // Only header row or only foreign countries
    assert!(msg(JstData::from_rows(&[header()])).contains("no values"));
    let other = vec![header(), raw_row(Data::Int(2000), s("XXX"), empty8())];
    assert!(msg(JstData::from_rows(&other)).contains("no values"));
    // Header cells that are not text count as unnamed
    let mut odd = header();
    odd[0] = Data::Int(5);
    assert!(msg(JstData::from_rows(&[odd])).contains("“year”"));
}

#[test]
fn last_year_of_empty_data_is_the_first_year() {
    assert_eq!(JstData::default().last_year(), FIRST_YEAR);
}

#[test]
fn region_stocks_name_the_missing_year() {
    // Only 1900 has a return; 1901 is missing → error with country and year
    let d = data("1899,CHE,1,1,1,,,,,\n1900,CHE,1,1,1,,0.1,,,\n1901,CHE,1,1,1,,,,,\n");
    match d.region_stocks(&["CHE"]) {
        Err(Error::Invalid(m)) => assert!(m.contains("CHE") && m.contains("1901"), "{m}"),
        other => panic!("Fehler erwartet: {other:?}"),
    }
    // Without a gap: one value per year from FIRST_YEAR to the last year
    let d = data("1899,CHE,1,1,1,,,,,\n1900,CHE,1,1,1,,0.1,,,\n1901,CHE,1,1,1,,0.2,,,\n");
    assert_eq!(d.region_stocks(&["CHE"]).unwrap().len(), 2);
}

fn months(snb: &mut SnbData, from: (i32, u32), to: (i32, u32), y: f64) {
    let mut ym = YearMonth::new(from.0, from.1);
    while ym <= YearMonth::new(to.0, to.1) {
        snb.ch_yield10.insert(ym, y);
        ym = ym.plus(1);
    }
}

#[test]
fn ch_bonds_use_jst_before_and_snb_months_from_the_switch_year() {
    // SNB from January 1901 → first whole year 1902; 1900 and 1901 from JST (1901 without bond_tr → coupon)
    let d = data("1900,CHE,1,1,1,,,0.07,0.03,\n1901,CHE,1,1,1,,,,0.04,\n");
    let mut snb = SnbData::default();
    months(&mut snb, (1901, 1), (1902, 12), 2.0);
    let (first, v) = ch_bonds_yearly(&d, &snb).unwrap();
    assert_eq!((first, v.len()), (1900, 3));
    assert_eq!((v[0], v[1]), (0.07, 0.04));
    let monthly = 1.0 + bond_return(0.02, 0.02);
    assert!((v[2] - (monthly.powi(12) - 1.0)).abs() < 1e-12, "{}", v[2]);
    // The rates are given in percent: 2 % → 0.02, not 2
    assert!(v[2].abs() < 0.5);
}

#[test]
fn ch_bonds_report_missing_snb_data_and_missing_jst_years() {
    let d = data("1900,CHE,1,1,1,,,0.07,0.03,\n");
    let msg = |r: Result<(i32, Vec<f64>)>| match r {
        Err(Error::Invalid(m)) => m,
        other => panic!("Fehler erwartet: {other:?}"),
    };
    assert!(msg(ch_bonds_yearly(&d, &SnbData::default())).contains("SNB"));
    let mut snb = SnbData::default();
    months(&mut snb, (1902, 1), (1903, 12), 2.0); // switch 1903; JST year 1901 missing
    assert!(msg(ch_bonds_yearly(&d, &snb)).contains("1901"));
    let d = data("1900,CHE,1,1,1,,,,,\n"); // neither bond_tr nor bond_rate
    let mut snb = SnbData::default();
    months(&mut snb, (1901, 1), (1901, 12), 2.0); // switch 1902
    assert!(msg(ch_bonds_yearly(&d, &snb)).contains("Swiss bonds 1900"));
}

#[test]
fn ch_short_uses_bill_rate_then_the_yearly_mean_of_saron_in_percent() {
    let d = data("1900,CHE,1,1,1,,,,,0.03\n1901,CHE,1,1,1,,,,,0.04\n");
    let mut snb = SnbData::default();
    // 1902: annual average (6 × 1 + 6 × 3) / 12 = 2 % → 0.02; 1903 incomplete → end
    for m in 1..=12 {
        snb.saron
            .insert(YearMonth::new(1902, m), if m <= 6 { 1.0 } else { 3.0 });
    }
    snb.saron.insert(YearMonth::new(1903, 1), 9.0);
    let (first, v) = ch_short_yearly(&d, &snb).unwrap();
    assert_eq!(first, 1900);
    assert_eq!(v.len(), 3);
    assert_eq!((v[0], v[1]), (0.03, 0.04));
    assert!((v[2] - 0.02).abs() < 1e-12, "{}", v[2]);
    // If bill_rate is missing in a JST year, the error names the year
    let d = data("1900,CHE,1,1,1,,,,,0.03\n1901,CHE,1,1,1,,,,,\n");
    match ch_short_yearly(&d, &snb) {
        Err(Error::Invalid(m)) => assert!(m.contains("1901"), "{m}"),
        other => panic!("Fehler erwartet: {other:?}"),
    }
}
