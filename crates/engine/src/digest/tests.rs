use super::*;

/// A month with the values the yearly rows read; the rest 0.
#[allow(clippy::too_many_arguments, reason = "test data: one column per value")]
fn month(
    m: (i32, u32),
    liquid: f64,
    spending: f64,
    income: f64,
    taxes: f64,
    withdrawal: f64,
    index: f64,
) -> MonthRecord {
    MonthRecord {
        month: YearMonth::new(m.0, m.1),
        liquid,
        spending,
        income,
        earned: income,
        taxes,
        withdrawal,
        price_index: index,
        planned_spending: spending - 700.0,
        housing: 500.0,
        pillar3a_in: 200.0,
        pension_fund: 50_000.0 + liquid / 10.0,
        pillar3a: 20_000.0,
        total: 150_000.0 + liquid,
        ..Default::default()
    }
}

/// Made-up run: two months in 2030 with a withdrawal, three in 2031 without a withdrawal; the first month of 2031 has
/// a liquid wealth at the start of the year of exactly 0 (liquid -2000 + spending 3000 - income 1500 + taxes 500).
fn run() -> StoredRun {
    StoredRun {
        summary: Summary {
            start_total: 210_000.0,
            ..Default::default()
        },
        records: vec![
            month((2030, 11), 100_000.0, 5_000.0, 3_000.0, 400.0, 2_000.0, 1.01),
            month((2030, 12), 98_000.0, 5_200.0, 3_000.0, 0.0, 2_200.0, 1.02),
            month((2031, 1), -2_000.0, 3_000.0, 1_500.0, 500.0, 0.0, 1.03),
            month((2031, 2), -3_000.0, 3_000.0, 1_500.0, 0.0, 0.0, 1.04),
            month((2031, 3), -4_000.0, 3_000.0, 1_500.0, 0.0, 0.0, 1.05),
        ],
        ..Default::default()
    }
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-9, "{what}: {a} != {b}");
}

/// #422/AK1: Receipts, pension, deviation and inflation of a yearly row from the months.
#[test]
fn issue_422_ak1_year_row_sums_receipts_pension_deviation_and_inflation() {
    let y = yearly(&run()).nominal;
    assert_eq!(y.len(), 2);
    let (a, b) = (&y[0], &y[1]);
    // receipts: income 3000 + withdrawal (2000 + 2200) / 2
    close(a.receipts, 3_000.0 + 2_100.0, "receipts");
    // spending: planned + housing + pillar 3a, monthly average
    close(a.spending, 5_100.0, "spending");
    close(a.deviation, 5_100.0 - 5_100.0 + 0.0, "deviation 2030");
    close(b.deviation, 1_500.0 - 3_000.0, "deviation 2031");
    // pension: pension fund + pillar 3a of the last month
    close(a.pension, 50_000.0 + 9_800.0 + 20_000.0, "pension");
    // inflation: index at the end of the year against the end of the previous year (1 before the first year)
    close(a.inflation, 0.02, "inflation 2030");
    close(b.inflation, 1.05 / 1.02 - 1.0, "inflation 2031");
    // rate: year draw against total wealth at the start of the plan
    close(a.rate.unwrap(), 2_100.0 * 12.0 / 210_000.0, "rate 2030");
}

/// #422/AK1: Without a withdrawal in the year there is no withdrawal rate, even with wealth at the start of the year.
#[test]
fn issue_422_ak1_year_row_without_withdrawal_has_no_rate() {
    let y = yearly(&run()).nominal;
    assert_eq!(y[1].year_draw, 0.0);
    assert_eq!(y[1].rate, None);
}

/// #422/AK1: Liquid wealth at the start of the year (liquid + spending - income + taxes of the first month) and the
/// withdrawal rate of the bar charts; 0 without liquid wealth at the start of the year.
#[test]
fn issue_422_ak1_year_flows_liquid_start_and_rate() {
    let y = yearly(&run()).nominal;
    let (a, b) = (&y[0].flows, &y[1].flows);
    close(
        a.liquid_start,
        100_000.0 + 5_000.0 - 3_000.0 + 400.0,
        "liquid start 2030",
    );
    // draw: spending and taxes minus earned income, the year's sum
    close(a.draw, 10_200.0 + 400.0 - 6_000.0, "draw 2030");
    close(a.rate, 4_600.0 / 102_400.0 * 12.0 / 2.0, "rate 2030");
    assert_eq!(b.liquid_start, 0.0);
    assert!(b.draw > 0.0);
    assert_eq!(b.rate, 0.0);
}

/// #422/AK1: The shortfall of a wealth of exactly 0 is +0, not -0 (the answer shows the value as written).
#[test]
fn issue_422_ak1_shortfall_of_zero_is_positive_zero() {
    assert_eq!(shortfall(0.0).to_bits(), 0.0f64.to_bits());
    assert_eq!(shortfall(-5.0), 5.0);
    assert_eq!(shortfall(5.0), 0.0);
}

/// #446/AK2: The digest of a single run names emergency sales and renewals with a lump sum (forced repayments) with
/// their month, in the order of the months; planned sales and renewals without a lump sum are not named.
#[test]
fn issue_446_ak2_digest_names_emergency_sales_and_forced_repayments() {
    let result: StoredResult = serde_json::from_value(serde_json::json!({ "single": {
        "summary": {},
        "records": [],
        "propertyEvents": [
            { "month": "2040-06", "kind": "renewal", "lumpSum": 50000.0 },
            { "month": "2038-01", "kind": "sale" },
            { "month": "2039-03", "kind": "renewal" },
            { "month": "2045-03", "kind": "emergencySale" },
        ],
    } }))
    .unwrap();
    let d = serde_json::to_value(digest(&result).unwrap()).unwrap();
    assert_eq!(
        d["emergencies"],
        serde_json::json!([
            { "month": "2040-06", "kind": "forcedRepayment" },
            { "month": "2045-03", "kind": "emergencySale" },
        ])
    );
    let none: StoredResult =
        serde_json::from_value(serde_json::json!({ "single": { "summary": {}, "records": [] } })).unwrap();
    assert!(serde_json::to_value(digest(&none).unwrap())
        .unwrap()
        .get("emergencies")
        .is_none());
}

/// #490/AK1: A renewal with a lump sum of 0 is no forced repayment.
#[test]
fn issue_490_ak1_renewal_with_zero_lump_sum_is_no_emergency() {
    use super::emergency::{emergencies, StoredPropertyEvent};
    let renewal = |lump_sum| StoredPropertyEvent {
        month: Some(crate::time::YearMonth::new(2040, 6)),
        kind: "renewal".into(),
        lump_sum,
    };
    assert!(emergencies(&[renewal(Some(0.0))]).is_empty());
    assert_eq!(emergencies(&[renewal(Some(1.0))]).len(), 1);
}
