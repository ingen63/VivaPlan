//! #478: The contributions to the pillar 3a need earned income: they end with it (last month with income = last
//! contribution), not only at the end of the pillar 3a. Without any earned income in the plan nothing changes.

use crate::common::{plan_any_age as plan, run_any_age as run};
use engine::sim::SimResult;
use engine::time::YearMonth;
use engine::validate::{validate, Severity};
use serde_json::{json, Value};

/// Born 1980-01: reference age 2045-01 (end of the pillar 3a without earned income then); start 2038-01.
fn base() -> Value {
    json!({
        "project": { "name": "3a Einzahlungsende" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2038-01", "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2052-12", "fixed": true }
        ],
        "pension": {
            "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
            "ahv": { "monthly": 0, "at": "ahv" }
        },
        "flows": { "income": 0, "spending": 1000 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
        "taxes": { "income": [], "wealth": [], "capital": [], "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } },
        "pillar3a": [ { "person": "A", "balance": 50_000, "rate": 0, "contribution": 1200 } ]
    })
}

/// Earned income of 3'000 a month from the start until before `until`.
fn income_until(v: &mut Value, until: &str) {
    v["flows"]["income"] =
        json!({ "mode": "timed", "rows": [ { "from": "start", "value": 3000 }, { "from": until, "value": 0 } ] });
}

fn balance(r: &SimResult, y: i32, m: u32) -> f64 {
    r.records
        .iter()
        .find(|x| x.month == YearMonth::new(y, m))
        .unwrap()
        .pillar3a
}

fn codes(v: &Value) -> Vec<String> {
    validate(&plan(v))
        .into_iter()
        .filter(|i| i.severity == Severity::Warning)
        .map(|i| i.message.code().to_string())
        .collect()
}

/// #478/AK1: the earned income ends before 2040-01: the last contribution is in 2039-12, afterwards the balance stays.
#[test]
fn issue_478_ak1_contributions_end_with_the_earned_income() {
    let mut v = base();
    income_until(&mut v, "2040-01");
    let r = run(&v);
    let (a, b, c) = (balance(&r, 2039, 11), balance(&r, 2039, 12), balance(&r, 2040, 1));
    assert!(
        (b - a - 100.0).abs() < 1e-6,
        "contribution still in the last month with income: {a} {b}"
    );
    assert!((c - b).abs() < 1e-6, "no contribution after the income: {b} {c}");
    assert!(
        (balance(&r, 2044, 12) - b).abs() < 1e-6,
        "none until the end of the pillar 3a"
    );
}

/// #478/AK1: without the end of the income (it lasts beyond the pillar 3a) the contributions run to its end, as before.
#[test]
fn issue_478_ak1_income_until_the_end_of_the_pillar_3a_keeps_the_contributions() {
    let mut v = base();
    income_until(&mut v, "2050-01");
    let r = run(&v);
    assert!(balance(&r, 2044, 12) - balance(&r, 2044, 11) > 99.0);
    assert!(codes(&v).iter().all(|c| c != "pillar3a_contribution_ends"));
}

/// #478/AK1: a plan without any earned income keeps its contributions (nothing to compare them with).
#[test]
fn issue_478_ak1_plan_without_earned_income_is_unchanged() {
    let r = run(base());
    assert!(balance(&r, 2044, 12) - balance(&r, 2044, 11) > 99.0);
    assert!(codes(&base()).iter().all(|c| c != "pillar3a_contribution_ends"));
}

/// #478/AK2: the check names the cut with the month; a plan without contribution gets no note.
#[test]
fn issue_478_ak2_the_check_names_the_cut() {
    let mut v = base();
    income_until(&mut v, "2040-01");
    let issues = validate(&plan(&v));
    let it = issues
        .iter()
        .find(|i| i.message.code() == "pillar3a_contribution_ends")
        .expect("note about the end of the contributions");
    assert_eq!(it.severity, Severity::Warning);
    assert!(format!("{:?}", it.message).contains("2040-01"));
    v["pillar3a"][0]["contribution"] = json!(0);
    assert!(codes(&v).iter().all(|c| c != "pillar3a_contribution_ends"));
}

/// #490/AK1: the need of the 3-bucket strategy counts the planned contributions only up to the end of the earned
/// income: all twelve in the year before, none in the year it ends on 1 January.
#[test]
fn issue_490_ak1_need_basis_counts_contributions_until_the_income_ends() {
    let mut v = base();
    income_until(&mut v, "2040-01");
    // the buckets start with the withdrawal at the milestone «Bezug Pensionskasse»: at the start (age 58)
    v["milestones"][1]["years"] = json!(58);
    v["withdrawal"]["strategy"] = json!("three_buckets");
    v["withdrawal"]["buckets"] = json!({ "cashYears": 1, "bondYears": 1, "refillThreshold": -1 });
    let r = run(&v);
    let basis = |y: i32| {
        r.bucket_refills
            .iter()
            .find(|x| x.month == YearMonth::new(y, 1) && x.trigger == "Januar")
            .unwrap_or_else(|| panic!("no refill in January {y}"))
            .basis
            .pillar3a
    };
    assert!((basis(2039) - 1200.0).abs() < 1e-6, "2039: {}", basis(2039));
    assert!(basis(2040).abs() < 1e-6, "2040: {}", basis(2040));
}

/// #490/AK1: with «Erwerbseinkommen endet mit dem Bezug der Pensionskasse» the check cuts the contributions at the
/// milestone, although the series of the income goes on.
#[test]
fn issue_490_ak1_the_check_cuts_at_the_retirement_milestone() {
    let mut v = base();
    v["flows"]["income"] = json!(3000);
    v["flows"]["incomeEndsAtRetirement"] = json!(true);
    v["milestones"][1]["years"] = json!(62);
    let issues = validate(&plan(&v));
    let it = issues
        .iter()
        .find(|i| i.message.code() == "pillar3a_contribution_ends")
        .expect("note about the end of the contributions");
    assert!(format!("{:?}", it.message).contains("2042-01"), "{:?}", it.message);
}
