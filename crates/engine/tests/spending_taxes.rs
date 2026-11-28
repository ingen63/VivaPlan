//! #335: Hint «mit Steuern» per row of the spending: amount per month plus the estimated taxes of the first full
//! calendar year of the row, in prices of the start month.
//!
//! Made-up plan: start 2034-01, earned income until 2039, spending 6'000 from the start and 7'200 from 2034-07, own
//! tax tables (income 10 %, wealth 0.2 %), no returns, inflation 1 %.

use engine::api;
use serde_json::{json, Value};
use std::path::Path;

fn plan() -> Value {
    json!({
        "project": { "name": "Steuern" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1975-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2034-01", "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2045-12", "fixed": true }
        ],
        "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": 120_000, "spending": { "mode": "timed", "rows": [
            { "from": "start", "value": 6000 }, { "from": "2034-07", "value": 7200 } ] } },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 500_000, "stockShare": 0.0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0.01, "saron": 0 } },
        "taxes": { "income": [[0, 0.1]], "wealth": [[0, 0.002]], "capital": [[0, 0]], "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } }
    })
}

fn hints(v: &Value) -> Value {
    serde_json::to_value(api::spending_taxes(v, Path::new("."), None)).unwrap()
}

/// Taxes on income and wealth of `year` in the annual values (real) of a run with fixed returns.
fn year_tax(v: &Value, year: i64) -> f64 {
    let run = serde_json::to_value(api::run(v, Path::new("."), None)).unwrap();
    let y = serde_json::to_value(api::yearly(&run["single"]).unwrap()).unwrap();
    let row = y["real"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["year"] == year)
        .unwrap()
        .clone();
    row["taxIncome"].as_f64().unwrap() + row["taxWealth"].as_f64().unwrap()
}

/// #335/AK1, AK5: The row from 07.2034 shows 2035, the first full calendar year, and 7'200 plus the taxes of 2035 / 12;
/// the taxes are those of the annual values of a run with fixed returns (well within 5 %).
#[test]
fn issue_335_ak1_ak5_row_shows_spending_with_taxes_of_its_first_full_year() {
    let v = plan();
    let h = hints(&v);
    assert_eq!(h[1]["row"], 1);
    assert_eq!(h[1]["year"], 2035);
    let tax = year_tax(&v, 2035);
    assert!(tax > 1000.0, "Steuern 2035: {tax}");
    let monthly = h[1]["monthly"].as_f64().unwrap();
    assert!(
        ((monthly - 7200.0) * 12.0 - tax).abs() <= 0.05 * tax,
        "{monthly} gegen {tax}"
    );
}

/// #335/AK3: A row without a full calendar year (01.–06.2034) and an error in the section Taxes give the reason
/// instead of a number.
#[test]
fn issue_335_ak3_reason_instead_of_a_number() {
    let h = hints(&plan());
    assert_eq!(h[0]["row"], 0);
    assert!(h[0].get("monthly").is_none());
    assert_eq!(h[0]["reason"]["code"], "spending_tax_no_full_year");
    let mut v = plan();
    v["taxes"]["income"] = json!([[0, -0.5]]);
    let h = hints(&v);
    assert_eq!(h.as_array().unwrap().len(), 2);
    for x in h.as_array().unwrap() {
        assert!(x.get("monthly").is_none(), "{x}");
        assert!(x["reason"]["code"].is_string(), "{x}");
        assert_ne!(x["reason"]["code"], "spending_tax_no_full_year");
    }
}

/// #335/AK2: The estimate needs no preview and no Monte Carlo run: also with the source «Monte Carlo» the hint comes
/// from one run with fixed returns, and a single value has one hint.
#[test]
fn issue_335_ak2_independent_of_preview_and_source() {
    let mut v = plan();
    v["returns"]["source"] = json!("parametric");
    v["flows"]["spending"] = json!(7200);
    let h = hints(&v);
    assert_eq!(h.as_array().unwrap().len(), 1);
    assert_eq!(h[0]["year"], 2034);
    assert!(h[0]["monthly"].as_f64().unwrap() > 7200.0);
}

/// #335 (review): spending without inflation is nominal; the hint shows it in prices of the start month, as the taxes.
#[test]
fn issue_335_ak1_nominal_spending_in_prices_of_the_start() {
    let mut v = plan();
    v["flows"]["spendingIndexed"] = json!(false);
    let h = hints(&v);
    let tax = year_tax(&v, 2035);
    let spending = h[1]["monthly"].as_f64().unwrap() - tax / 12.0;
    // mean price index of 2035 with 1 % inflation from 01.2034: about 1.01^1.5
    let expected = 7200.0 / 1.01f64.powf(1.5);
    assert!(
        (spending - expected).abs() < 0.002 * expected,
        "{spending} statt {expected}"
    );
}

/// #335/AK3 (review): if the milestones cannot be resolved, every row names the reason instead of no hint at all.
#[test]
fn issue_335_ak3_unresolvable_milestones_give_the_reason() {
    let mut v = plan();
    v["milestones"][1]["person"] = json!("X");
    let h = hints(&v);
    assert_eq!(h.as_array().unwrap().len(), 2, "{h}");
    for x in h.as_array().unwrap() {
        assert!(x.get("monthly").is_none() && x["reason"]["code"].is_string(), "{x}");
    }
}
