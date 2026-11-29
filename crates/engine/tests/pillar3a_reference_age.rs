//! #341: The pillar 3a follows the reference age (BVV 3 Art. 3), not the AHV payout: earliest ordinary payout 5 years
//! before it, the remainder at the reference age, with earned income up to 5 years later.

use engine::model::Plan;
use engine::sim::{EventKind, SimResult, Simulator};
use engine::time::YearMonth;
use engine::validate::{validate, Severity};
use serde_json::{json, Value};

/// Born 1980-01: reference age 2045-01, earliest ordinary payout 2040-01, latest deferral 2050-01.
fn base() -> Value {
    json!({
        "project": { "name": "3a Referenzalter" },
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

fn ym(y: i32, m: u32) -> YearMonth {
    YearMonth::new(y, m)
}

fn plan(v: &Value) -> Plan {
    serde_json::from_value(crate::any_age(v.clone())).expect("plan readable")
}

fn run(v: &Value) -> SimResult {
    let s = Simulator::new(&plan(v)).expect("plan valid");
    let path = engine::market::fixed_path(&s.fixed, s.start, s.months());
    s.run(&path, true)
}

fn errors(v: &Value) -> Vec<String> {
    validate(&plan(v))
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| i.message.code().to_string())
        .collect()
}

fn ahv_at(v: &mut Value, years: i32) {
    v["milestones"][2]["years"] = json!(years);
}

/// Earned income of 3'000 a month from the start until before `until`.
fn income_until(v: &mut Value, until: &str) {
    v["flows"]["income"] =
        json!({ "mode": "timed", "rows": [ { "from": "start", "value": 3000 }, { "from": until, "value": 0 } ] });
}

/// Month of the payout of the remainder.
fn rest_month(r: &SimResult) -> Option<YearMonth> {
    r.events
        .iter()
        .find(|e| e.kind == EventKind::Pillar3aPayout && e.text.code() == "event_pillar3a_payout")
        .map(|e| e.month)
}

fn balance(r: &SimResult, y: i32, m: u32) -> f64 {
    r.records.iter().find(|x| x.month == ym(y, m)).unwrap().pillar3a
}

/// #341/AK1: the earliest ordinary payout is 5 years before the reference age (2040-01), whatever the AHV payout.
#[test]
fn issue_341_ak1_earliest_payout_by_the_reference_age() {
    let payout = |date: &str, ahv: i32| {
        let mut v = base();
        ahv_at(&mut v, ahv);
        v["pillar3a"][0]["payouts"] = json!([{ "date": date, "amount": 10_000 }]);
        errors(&v)
    };
    const EARLY: &str = "pillar3a_payout_too_early";
    // AHV early at 63: before #341 a payout at 58 (2038-01) was allowed
    assert!(payout("2039-12", 63).contains(&EARLY.to_string()));
    assert!(!payout("2040-01", 63).contains(&EARLY.to_string()));
    // AHV deferred to 67: before #341 a payout at 60 was an error
    assert!(!payout("2040-01", 67).contains(&EARLY.to_string()));
    // tranches from 60 with AHV at 67
    let mut v = base();
    ahv_at(&mut v, 67);
    income_until(&mut v, "2048-01");
    v["pillar3a"][0]["tranches"] = json!({ "enabled": true, "fromAge": 60, "count": 3 });
    assert!(errors(&v).is_empty(), "{:?}", errors(&v));
    // an early withdrawal for home ownership stays possible before
    let mut v = base();
    v["realestate"] = json!({ "properties": [ { "name": "Haus", "status": "owned", "price": 500_000, "worth": 500_000,
        "sell": "never", "fixCosts": 0 } ] });
    v["pillar3a"][0]["payouts"] = json!([{ "date": "2039-01", "amount": 10_000, "use": "home" }]);
    assert!(!errors(&v).contains(&EARLY.to_string()), "{:?}", errors(&v));
}

/// #341/AK2: without earned income the remainder comes at the reference age (2045-01), even with the AHV deferred to
/// 67; the contributions end before.
#[test]
fn issue_341_ak2_remainder_at_the_reference_age_without_earned_income() {
    let mut v = base();
    ahv_at(&mut v, 67);
    let r = run(&v);
    assert_eq!(rest_month(&r), Some(ym(2045, 1)));
    // 50'000 + 84 contributions of 100 (2038-01 to 2044-12)
    assert!(
        (balance(&r, 2044, 12) - 58_400.0).abs() < 1e-6,
        "{}",
        balance(&r, 2044, 12)
    );
    assert_eq!(balance(&r, 2045, 1), 0.0);
}

/// #341/AK3: with earned income past the reference age contributions and deferral go on until the first month without
/// it, at the latest 5 years after the reference age (2050-01).
#[test]
fn issue_341_ak3_deferral_while_earning_at_most_five_years() {
    let mut v = base();
    income_until(&mut v, "2048-01");
    let r = run(&v);
    assert_eq!(rest_month(&r), Some(ym(2048, 1)));
    // 50'000 + 120 contributions of 100 (2038-01 to 2047-12)
    assert!(
        (balance(&r, 2047, 12) - 62_000.0).abs() < 1e-6,
        "{}",
        balance(&r, 2047, 12)
    );
    // income until the end of the plan: at the latest 2050-01
    let mut v = base();
    v["flows"]["income"] = json!(3000);
    let r = run(&v);
    assert_eq!(rest_month(&r), Some(ym(2050, 1)));
    // income that ends exactly at the reference age: no deferral
    let mut v = base();
    income_until(&mut v, "2045-01");
    assert_eq!(rest_month(&run(&v)), Some(ym(2045, 1)));
}

/// #341/AK4: tranches and payouts after the end of the pillar 3a are errors; within the deferral they are allowed.
#[test]
fn issue_341_ak4_tranches_until_the_end_of_the_pillar3a() {
    let tranches = |until: Option<&str>| {
        let mut v = base();
        if let Some(u) = until {
            income_until(&mut v, u);
        }
        v["pillar3a"][0]["tranches"] = json!({ "enabled": true, "fromAge": 64, "count": 4 });
        errors(&v)
    };
    const AFTER: &str = "pillar3a_tranches_after_ahv";
    // last tranche at 67 (2047-01): without income after the end (2045-01), with income until 2048-01 within it
    assert!(tranches(None).contains(&AFTER.to_string()));
    assert!(
        !tranches(Some("2048-01")).contains(&AFTER.to_string()),
        "{:?}",
        tranches(Some("2048-01"))
    );
    // a planned payout after the end: warning that the balance is already paid out
    let mut v = base();
    v["pillar3a"][0]["payouts"] = json!([{ "date": "2046-01", "amount": 10_000 }]);
    let w: Vec<String> = validate(&plan(&v))
        .into_iter()
        .map(|i| i.message.code().to_string())
        .collect();
    assert!(w.contains(&"pillar3a_payout_after_ahv".to_string()), "{w:?}");
}

/// #341/AK5: the indirect amortization switches to direct at the end of the pillar 3a (with earned income until
/// 2047-01), not at the AHV payout.
#[test]
fn issue_341_ak5_indirect_amortization_until_the_end_of_the_pillar3a() {
    let mut v = base();
    income_until(&mut v, "2047-01");
    v["pillar3a"] = json!([]);
    v["realestate"] = json!({ "properties": [ { "name": "Haus", "status": "owned", "price": 500_000, "worth": 500_000,
        "sell": "never", "fixCosts": 0, "mortgage": { "tranches": [ { "name": "T", "amount": 200_000, "start": "2030-01",
        "periods": [ { "type": "fixed", "term": 30, "rate": 0.01, "amort": 1000, "amortMode": "indirect" } ] } ] } } ] });
    let r = run(&v);
    let switch: Vec<YearMonth> = r
        .events
        .iter()
        .filter(|e| e.kind == EventKind::AmortizationSwitch)
        .map(|e| e.month)
        .collect();
    assert_eq!(switch, vec![ym(2047, 1)]);
}
