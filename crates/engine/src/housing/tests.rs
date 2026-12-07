use super::*;
use serde_json::json;

fn plan(props: serde_json::Value) -> Plan {
    serde_json::from_value(json!({
            "project": { "name": "W" },
            "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
            "milestones": [ { "id": "start", "name": "S", "kind": "date", "date": "2040-01" },
                            { "id": "end", "name": "E", "kind": "date", "date": "2050-12" } ],
            "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "ahv" } },
            "flows": { "spending": 8000 },
            "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0 },
            "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0.01 } },
            "taxes": { "income": [], "wealth": [], "capital": [] },
            "realestate": { "properties": props }
        }))
        .unwrap()
}
fn w(props: serde_json::Value) -> f64 {
    let p = plan(props);
    start_housing(&p, &Resolver::new(&p).unwrap())
}

// #53/AK2, AK3, #264/AK1: interest 1'000 and fix costs 500 = housing share 1'500; the amortization (500 per month)
// does not count.
#[test]
fn issue_53_owned_property() {
    let house = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 500, "sell": "never",
            "mortgage": { "tranches": [ { "amount": 600_000, "start": "2035-01",
                "periods": [ { "type": "fixed", "term": 10, "rate": 0.02, "amort": 1500 } ] } ] } }]);
    assert!((w(house) - 1500.0).abs() < 1e-9);
    // SARON with margin: 600'000 × (1 % + 1 %) / 12 = 1'000
    let saron = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
            "mortgage": { "tranches": [ { "amount": 600_000, "start": "2039-01",
                "periods": [ { "type": "saron", "term": 5, "margin": 0.01 } ] } ] } }]);
    assert!((w(saron) - 1000.0).abs() < 1e-9);
    // The second period contains the start; an expired tranche with repayment does not count
    let later = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
            "mortgage": { "tranches": [
                { "amount": 120_000, "start": "2030-01", "periods": [ { "term": 5, "rate": 0.05 }, { "term": 10, "rate": 0.01 } ] },
                { "amount": 120_000, "start": "2030-01", "after": "repay", "periods": [ { "term": 5, "rate": 0.05 } ] } ] } }]);
    assert!((w(later) - 100.0).abs() < 1e-9);
    // Sold before the start or in the start month: no housing costs
    let sold = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 500, "sell": "2040-01" }]);
    assert_eq!(w(sold), 0.0);
}

// #53/AK5: Rent from the start counts; later rent, rent «nach Verkauf» and a later planned purchase do not.
#[test]
fn issue_53_rent_and_planned() {
    assert_eq!(
        w(json!([{ "name": "M", "status": "rent", "from": "start", "rent": 2500 }])),
        2500.0
    );
    assert_eq!(
        w(json!([{ "name": "M", "status": "rent", "from": "2041-01", "rent": 2500 }])),
        0.0
    );
    assert_eq!(
        w(json!([{ "name": "M", "status": "rent", "from": "afterSale", "rent": 2500 }])),
        0.0
    );
    assert_eq!(
        w(json!([{ "name": "M", "status": "rent", "from": "2030-01", "until": "2040-01", "rent": 2500 }])),
        0.0
    );
    assert_eq!(
        w(json!([{ "name": "P", "status": "planned", "buy": "2041-01", "price": 1, "fixCosts": 400 }])),
        0.0
    );
    assert_eq!(
        w(json!([{ "name": "P", "status": "planned", "buy": "start", "price": 1, "fixCosts": 400 }])),
        400.0
    );
    assert_eq!(w(json!([])), 0.0);
}

// #124/AK8: Limits of the periods and the rent. A period ending exactly in the start month no longer counts; a
// tranche «zurückzahlen» counts as long as its period runs; a tranche without periods contributes nothing; a rent
// until after the start counts.
#[test]
fn issue_124_ak8_period_and_rent_limits() {
    let tranche = |t: serde_json::Value| json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0, "mortgage": { "tranches": [t] } }]);
    // 120'000 × 1 % / 12 = 100 (second period from 2040-01), not 120'000 × 5 % / 12 = 500
    let ends_at_start = tranche(
        json!({ "amount": 120_000, "start": "2030-01", "periods": [ { "term": 10, "rate": 0.05 }, { "term": 10, "rate": 0.01 } ] }),
    );
    assert!((w(ends_at_start) - 100.0).abs() < 1e-9);
    let repay_running = tranche(
        json!({ "amount": 120_000, "start": "2035-01", "after": "repay", "periods": [ { "term": 10, "rate": 0.01 } ] }),
    );
    assert!((w(repay_running) - 100.0).abs() < 1e-9);
    let no_periods = tranche(json!({ "amount": 120_000, "start": "2035-01", "after": "renew", "periods": [] }));
    assert_eq!(w(no_periods), 0.0);
    assert_eq!(
        w(json!([{ "name": "M", "status": "rent", "from": "2030-01", "until": "2041-01", "rent": 2500 }])),
        2500.0
    );
}

// #264/AK1: spending 8'000 with interest 1'000, fix costs 500 and amortization 500 (direct or indirect) leaves
// 6'500 without housing, whatever the amortization.
#[test]
fn issue_264_ak1_housing_share_without_amortization() {
    let house = |amort: f64, mode: &str| {
        json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 500, "sell": "never",
                "mortgage": { "tranches": [ { "amount": 600_000, "start": "2035-01",
                    "periods": [ { "type": "fixed", "term": 10, "rate": 0.02, "amort": amort, "amortMode": mode } ] } ] } }])
    };
    for (amort, mode) in [
        (1500.0, "direct"),
        (1500.0, "indirect"),
        (0.0, "direct"),
        (6000.0, "indirect"),
    ] {
        assert!((8000.0 - w(house(amort, mode)) - 6500.0).abs() < 1e-9, "{amort} {mode}");
    }
}

// #422/AK1: the housing share in the entered living costs counts the factor of a variation: 8000 × 0.9 - 6000.
#[test]
fn issue_422_ak1_spending_housing_share_with_factor() {
    let mut v = serde_json::to_value(plan(json!([]))).unwrap();
    v["flows"]["spendingIncludesHousing"] = json!(true);
    v["flows"]["spendingFactor"] = json!(0.9);
    let p: Plan = serde_json::from_value(v).unwrap();
    let first = crate::sim::MonthRecord {
        month: YearMonth::new(2040, 1),
        planned_spending: 6_000.0,
        ..Default::default()
    };
    let share = spending_housing_share(&p, &[first]);
    assert!((share - 1_200.0).abs() < 1e-9, "{share}");
}
