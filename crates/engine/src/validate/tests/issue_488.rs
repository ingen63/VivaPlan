//! #488: Hint for an AHV pension of 0 whose payout starts within the simulation.

use crate::validate::*;
use serde_json::{json, Value};

/// New plan: start 2026-11, birth 1966-11, AHV at 65 = 2031-11, end at 95; AHV pension `monthly`.
fn base(monthly: f64) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../../../assets/new.vplan")).unwrap();
    v["pension"]["ahv"]["monthly"] = json!(monthly);
    v
}

/// The hints about an AHV pension of 0.
fn zero(v: &Value) -> Vec<Issue> {
    validate(&serde_json::from_value(v.clone()).unwrap())
        .into_iter()
        .filter(|i| i.message.code() == "ahv_zero")
        .collect()
}

/// Second person with its own AHV pension `monthly`, AHV at 65 (2035-11).
fn couple(v: &mut Value, monthly: f64) {
    v["household"]["persons"] = json!([
        { "id": "A", "name": "Anna", "birth": "1966-11" },
        { "id": "B", "name": "Ben", "birth": "1970-11" }
    ]);
    let ms = v["milestones"].as_array_mut().unwrap();
    ms.insert(3, json!({ "id": "retire2", "kind": "age", "person": "B", "years": 65 }));
    ms.insert(4, json!({ "id": "ahv2", "kind": "age", "person": "B", "years": 65 }));
    v["partner"] = json!({ "pk": { "capital": 0, "at": "retire2", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": monthly, "at": "ahv2" } });
}

/// #488/AK1: A pension of 0 with the payout within the simulation gives exactly one hint (a warning, no error) at the
/// field, naming the field with its label; a pension above 0 gives none.
#[test]
fn issue_488_ak1_hint_for_zero_pension_within_the_simulation() {
    let found = zero(&base(0.0));
    assert_eq!(found.len(), 1);
    let i = &found[0];
    assert!(matches!(i.severity, Severity::Warning));
    assert_eq!(i.section, "pension");
    assert_eq!(i.field.as_deref(), Some("pension.ahv.monthly"));
    assert_eq!(
        serde_json::to_value(i).unwrap()["params"]["what"]["code"],
        json!("term_ahv_monthly")
    );
    assert_eq!(
        i.message.to_string(),
        "AHV pension per month: 0 although the AHV pension starts within the simulation. Please enter the expected \
         pension (pension forecast from the compensation office), otherwise the plan computes without AHV."
    );
    assert!(validate(&serde_json::from_value(base(0.0)).unwrap())
        .iter()
        .all(|i| !matches!(i.severity, Severity::Error)));
    assert!(zero(&base(1.0)).is_empty());
    assert!(zero(&base(2_000.0)).is_empty());
}

/// #488/AK1: Early payout and deferral are not told apart: every payout age within the simulation gives the hint.
#[test]
fn issue_488_ak1_hint_for_every_payout_age_within_the_simulation() {
    for years in [63, 65, 70] {
        let mut v = base(0.0);
        v["milestones"][2]["years"] = json!(years);
        assert_eq!(zero(&v).len(), 1, "{years}");
    }
}

/// #488/AK1: The payout at the start of the simulation still counts, a payout before the start does not.
#[test]
fn issue_488_ak1_no_hint_for_payout_outside_the_simulation() {
    // AHV at 65 = 2026-11 = start
    let mut v = base(0.0);
    v["household"]["persons"][0]["birth"] = json!("1961-11");
    assert_eq!(zero(&v).len(), 1, "payout at the start");
    // AHV at 65 = 2026-10, one month before the start
    v["household"]["persons"][0]["birth"] = json!("1961-10");
    assert!(zero(&v).is_empty(), "payout before the start");
    // AHV at 65 = 2021-11, long before
    v["household"]["persons"][0]["birth"] = json!("1956-11");
    assert!(zero(&v).is_empty(), "payout long before the start");
}

/// #488/AK1: The simulation ends before the payout: no hint.
#[test]
fn issue_488_ak1_no_hint_for_payout_after_the_end() {
    let mut v = base(0.0);
    v["milestones"][3] = json!({ "date": "2031-10", "fixed": true, "id": "end", "kind": "date" });
    v["milestones"][1]["years"] = json!(64);
    assert!(zero(&v).is_empty(), "end one month before the payout");
    v["milestones"][3]["date"] = json!("2031-11");
    assert_eq!(zero(&v).len(), 1, "payout in the last month");
}

/// #488/AK1: With two persons only the affected one gets the hint, at its own field.
#[test]
fn issue_488_ak1_two_persons_only_the_affected_one() {
    let mut v = base(2_000.0);
    couple(&mut v, 0.0);
    let found = zero(&v);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field.as_deref(), Some("partner.ahv.monthly"));
    assert!(found[0]
        .message
        .to_string()
        .starts_with("AHV pension per month (person 2): 0 although"));
    let mut v = base(0.0);
    couple(&mut v, 2_000.0);
    let found = zero(&v);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field.as_deref(), Some("pension.ahv.monthly"));
    let mut v = base(0.0);
    couple(&mut v, 0.0);
    assert_eq!(zero(&v).len(), 2);
    let mut v = base(2_000.0);
    couple(&mut v, 1_500.0);
    assert!(zero(&v).is_empty());
}
