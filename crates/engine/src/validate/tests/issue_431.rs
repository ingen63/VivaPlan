//! #431: Warning for an AHV pension above the maximum pension (cap for married couples divided by 1.5).

use crate::validate::*;
use serde_json::{json, Value};

/// Example plan: start 2026-11, birth 1966-11, retirement and AHV 2031-11 (milestone 2), cap 3'780.
fn base(monthly: f64) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../../../assets/new.vplan")).unwrap();
    v["pension"]["ahv"]["monthly"] = json!(monthly);
    v
}

fn issues(v: &Value) -> Vec<Issue> {
    validate(&serde_json::from_value(v.clone()).unwrap())
}

/// The warnings about the maximum pension.
fn above_max(v: &Value) -> Vec<Issue> {
    issues(v)
        .into_iter()
        .filter(|i| i.message.code() == "ahv_above_max")
        .collect()
}

/// Second person with its own AHV pension; married or not.
fn couple(v: &mut Value, monthly: f64, married: bool) {
    v["household"]["persons"] = json!([
        { "id": "A", "name": "Anna", "birth": "1966-11" },
        { "id": "B", "name": "Ben", "birth": "1970-11" }
    ]);
    v["household"]["married"] = json!(married);
    let ms = v["milestones"].as_array_mut().unwrap();
    ms.insert(3, json!({ "id": "retire2", "kind": "age", "person": "B", "years": 65 }));
    ms.insert(4, json!({ "id": "ahv2", "kind": "age", "person": "B", "years": 65 }));
    v["partner"] = json!({ "pk": { "capital": 0, "at": "retire2", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": monthly, "at": "ahv2" } });
}

/// #431/AK1: Above the limit a warning (no error) at the field, with the amount and the limit; the limit itself is
/// allowed.
#[test]
fn issue_431_ak1_warning_above_the_maximum_pension() {
    assert!(above_max(&base(2_520.0)).is_empty());
    let found = above_max(&base(2_521.0));
    assert_eq!(found.len(), 1);
    let i = &found[0];
    assert!(matches!(i.severity, Severity::Warning));
    assert_eq!(i.field.as_deref(), Some("pension.ahv.monthly"));
    let json = serde_json::to_value(i).unwrap();
    assert_eq!(json["params"]["amount"], json!(2_521.0));
    assert_eq!(json["params"]["max"], json!(2_520.0));
    assert_eq!(
        i.message.to_string(),
        "AHV pension per month: 2'521 is above the AHV maximum pension of 2'520 per month (cap for married couples \
         divided by 1.5). Please check the input, e.g. whether an annual pension was entered."
    );
    // a warning, not an error: the plan has no error
    assert!(issues(&base(30_240.0))
        .iter()
        .all(|i| !matches!(i.severity, Severity::Error)));
}

/// #431/AK2: The limit is the cap for married couples of the plan divided by 1.5; it follows a changed cap.
#[test]
fn issue_431_ak2_limit_follows_the_couple_cap() {
    let mut v = base(2_600.0);
    assert_eq!(above_max(&v).len(), 1);
    v["household"]["ahvCoupleCap"] = json!(3_900.0);
    assert!(above_max(&v).is_empty(), "3'900 / 1.5 = 2'600");
    v["pension"]["ahv"]["monthly"] = json!(2_601.0);
    let found = above_max(&v);
    assert_eq!(
        serde_json::to_value(&found[0]).unwrap()["params"]["max"],
        json!(2_600.0)
    );
    // a cap of 0 is an error of its own (household), no limit for this warning
    v["household"]["ahvCoupleCap"] = json!(0.0);
    assert!(above_max(&v).is_empty());
}

/// #431/AK3: Compared is the entered pension with 65, before reduction (early payout) or supplement (deferral).
#[test]
fn issue_431_ak3_entered_amount_before_reduction_or_supplement() {
    for years in [63, 65, 68, 70] {
        let mut v = base(2_520.0);
        v["milestones"][2]["years"] = json!(years);
        assert!(above_max(&v).is_empty(), "{years}");
        v["pension"]["ahv"]["monthly"] = json!(2_521.0);
        assert_eq!(above_max(&v).len(), 1, "{years}");
    }
}

/// #431/AK4: Per person; two pensions below the maximum together above the cap give no warning (other rule).
#[test]
fn issue_431_ak4_per_person() {
    let mut v = base(3_000.0);
    couple(&mut v, 2_000.0, true);
    let found = above_max(&v);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field.as_deref(), Some("pension.ahv.monthly"));
    let mut v = base(2_000.0);
    couple(&mut v, 3_000.0, false);
    let found = above_max(&v);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].field.as_deref(), Some("partner.ahv.monthly"));
    assert!(found[0]
        .message
        .to_string()
        .starts_with("AHV pension per month (person 2): 3'000"));
    let mut v = base(2_500.0);
    couple(&mut v, 2_500.0, true);
    assert!(above_max(&v).is_empty());
}

/// #431/AK5: The message names the field with its label (a term), not with the field path.
#[test]
fn issue_431_ak5_label_instead_of_field_path() {
    let found = above_max(&base(5_000.0));
    let json = serde_json::to_value(&found[0]).unwrap();
    assert_eq!(json["params"]["what"]["code"], json!("term_ahv_monthly"));
    assert!(!found[0].message.to_string().contains("pension.ahv"));
}
