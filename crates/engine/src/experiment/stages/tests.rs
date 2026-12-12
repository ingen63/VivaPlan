//! #326/AK4: Split of a series for the test outside the sample.

use super::*;
use crate::time::YearMonth;

fn yearly() -> DataSet {
    let rows: String = (1990..2000)
        .map(|y| format!("{y},0.0{},0.01,0.005\n", y - 1990))
        .collect();
    DataSet::parse_csv("test", &format!("Years,Stocks,Bonds,Inflation\n{rows}")).unwrap()
}

fn monthly() -> DataSet {
    let rows: String = (0..30)
        .map(|i| {
            let m = YearMonth::new(1999, 11).plus(i);
            format!("{}-{:02},0.001,0.002,0.0001,0.0\n", m.year(), m.month())
        })
        .collect();
    DataSet::parse_csv("test", &format!("Date,Stocks,Bonds,Inflation,Saron\n{rows}")).unwrap()
}

fn split(year: i32, side: Side) -> Split {
    Split { year, side }
}

/// Annual values: the years before the split year and from it on, each with its first year.
#[test]
fn issue_326_ak4_side_of_an_annual_series() {
    let ds = yearly();
    let before = side_data(&ds, split(1994, Side::Before));
    let after = side_data(&ds, split(1994, Side::After));
    assert_eq!(
        (before.len(), before.first, before.last()),
        (4, ds.first, YearMonth::new(1993, 12))
    );
    assert_eq!((after.len(), after.first), (6, YearMonth::new(1994, 1)));
    assert_eq!(after.stocks[0], ds.stocks[4]);
    // A split year outside the series leaves one side empty.
    assert_eq!(side_data(&ds, split(1980, Side::Before)).len(), 0);
    assert_eq!(side_data(&ds, split(2010, Side::After)).len(), 0);
}

/// Monthly values: the months before January of the split year, also the SARON column.
#[test]
fn issue_326_ak4_side_of_a_monthly_series() {
    let ds = monthly();
    let before = side_data(&ds, split(2000, Side::Before));
    let after = side_data(&ds, split(2000, Side::After));
    assert_eq!((before.len(), after.len()), (2, 28));
    assert_eq!(after.first, YearMonth::new(2000, 1));
    assert_eq!(after.saron.as_ref().map(Vec::len), Some(28));
    assert_eq!(side_data(&ds, split(2001, Side::After)).first, YearMonth::new(2001, 1));
}

/// The stock index of a series is split as well, annual and monthly, each with its first month.
#[test]
fn issue_326_ak4_side_of_the_stock_index() {
    let mut ds = yearly();
    for (freq, first, len, before, after) in [
        (Freq::Yearly, YearMonth::new(1990, 1), 10, 4, YearMonth::new(1994, 1)),
        (Freq::Monthly, YearMonth::new(1999, 11), 30, 2, YearMonth::new(2000, 1)),
    ] {
        let year = after.year();
        ds.stock_series = Some(market::StockSeries {
            freq,
            first,
            values: (0..len).map(f64::from).collect(),
        });
        let b = side_data(&ds, split(year, Side::Before)).stock_series.unwrap();
        let a = side_data(&ds, split(year, Side::After)).stock_series.unwrap();
        assert_eq!((b.first, b.values.len(), b.freq), (first, before as usize, freq));
        assert_eq!((a.first, a.values.len()), (after, (len - before) as usize));
        assert_eq!(a.values[0], f64::from(before));
    }
}
