//! #393: Inputs per person at one place (access function on the plan) and the helpers of the validation and the
//! simulation without duplicate branches.

use engine::model::Plan;
use engine::sim::EventKind;
use engine::time::YearMonth;
use engine::validate::validate_in;
use serde_json::{json, Value};

use crate::common::run_first_path as run;
use crate::plan_builder::PlanBuilder;

/// Couple with a partner whose inputs differ from those of the first person.
fn couple() -> Value {
    let mut v = PlanBuilder::new("Test").couple("1965-06").build();
    v["flows"]["income"] = json!(8000);
    v["flows"]["incomeEndsAtRetirement"] = json!(false);
    v["partner"] = json!({
        "income": 3000,
        "incomeEndsAtRetirement": true,
        "pk": {"capital": 123_000, "at": "retire2", "lumpsum": 0.5, "conversion": 0.05},
        "ahv": {"monthly": 1111, "at": "ahv2"}
    });
    v
}

/// #393/AK1: The access function returns income, pension fund and AHV of the first person from `flows` and `pension`,
/// of the second from `partner`; without a partner nothing for the second person.
#[test]
fn issue_393_ak1_person_inputs_per_person() {
    let plan: Plan = serde_json::from_value(couple()).unwrap();
    let first = plan.person_inputs(0).expect("Person 1");
    assert!(std::ptr::eq(first.income, &plan.flows.income));
    assert!(std::ptr::eq(first.pk, &plan.pension.pk));
    assert!(std::ptr::eq(first.ahv, &plan.pension.ahv));
    assert!(!first.income_ends_at_retirement);

    let q = plan.partner.as_ref().unwrap();
    let second = plan.person_inputs(1).expect("Person 2");
    assert!(std::ptr::eq(second.income, &q.income));
    assert!(std::ptr::eq(second.pk, &q.pk));
    assert!(std::ptr::eq(second.ahv, &q.ahv));
    assert!(second.income_ends_at_retirement);
    assert_eq!(second.pk.capital, 123_000.0);
    assert_eq!(second.ahv.monthly, 1111.0);

    let mut single = plan.clone();
    single.partner = None;
    assert!(single.person_inputs(0).is_some());
    assert!(single.person_inputs(1).is_none());
}

/// Codes and fields of the validation messages of a plan.
fn messages(v: Value) -> Vec<(String, Option<String>)> {
    let plan: Plan = serde_json::from_value(v).unwrap();
    validate_in(&plan, 2026)
        .into_iter()
        .map(|i| (i.message.code().to_owned(), i.field))
        .collect()
}

/// #393/AK2: The checks of the pension fund and AHV run per person with their own keys and field prefix.
#[test]
fn issue_393_ak2_pension_check_per_person_with_prefix() {
    let mut v = couple();
    v["pension"]["pk"]["capital"] = json!(-1);
    v["partner"]["pk"]["capital"] = json!(-1);
    v["pension"]["pk"]["lumpsum"] = json!(2);
    v["partner"]["pk"]["lumpsum"] = json!(2);
    let m = messages(v);
    let has = |code: &str, field: Option<&str>| m.iter().any(|(c, f)| c == code && f.as_deref() == field);
    assert!(has("amount_negative", Some("pension.pk.capital")), "{m:?}");
    assert!(has("amount_negative", Some("partner.pk.capital")), "{m:?}");
    assert!(has("pk_lumpsum_range", None), "{m:?}");
    assert!(has("pk_lumpsum_range_2", None), "{m:?}");
}

/// #393/AK3: One-off deductions from the income and from the wealth are checked alike (amount, tax year), each with
/// its own messages and fields.
#[test]
fn issue_393_ak3_one_off_deductions_income_and_wealth() {
    let mut v = PlanBuilder::new("Test").build();
    let rows = json!([{"year": 2030, "amount": -1}, {"year": 1900, "amount": 10}]);
    v["taxes"]["oneOffDeductions"] = rows.clone();
    v["taxes"]["oneOffWealthDeductions"] = rows;
    let m = messages(v);
    let expected = [
        ("one_off_deduction_negative", "taxes.oneOffDeductions.0.amount"),
        ("one_off_deduction_year", "taxes.oneOffDeductions.1.year"),
        (
            "one_off_wealth_deduction_negative",
            "taxes.oneOffWealthDeductions.0.amount",
        ),
        ("one_off_wealth_deduction_year", "taxes.oneOffWealthDeductions.1.year"),
    ];
    for (code, field) in expected {
        assert!(
            m.iter().any(|(c, f)| c == code && f.as_deref() == Some(field)),
            "{code} {field}: {m:?}"
        );
    }
}

/// House with the given tranches (each renews every year from 01.2030).
fn house(tranches: &[&str]) -> Value {
    let mut v = PlanBuilder::new("Test").dates("2030-01", "2040-01", "2031-12").build();
    v["wealth"]["cash"] = json!(2_000_000);
    v["flows"]["income"] = json!(10_000);
    let tranches: Vec<Value> = tranches
        .iter()
        .map(|n| {
            json!({"name": n, "amount": 200_000, "start": "2030-01", "after": "renew",
                "periods": [{"type": "fixed", "term": 1, "rate": 0.02}]})
        })
        .collect();
    v["realestate"] = json!({ "emergencyMonths": 6, "properties": [ {
        "name": "Haus", "status": "owned", "price": 500_000, "worth": 800_000, "sell": "never", "fixCosts": 0,
        "mortgage": { "tranches": tranches }
    } ] });
    crate::any_age(v)
}

/// Texts of the new mortgage periods in January 2031.
fn renewals(v: Value) -> Vec<String> {
    let plan: Plan = serde_json::from_value(v).unwrap();
    run(&plan)
        .events
        .iter()
        .filter(|e| e.kind == EventKind::MortgageRenewal && e.month == YearMonth::new(2031, 1))
        .map(|e| e.text.to_string())
        .collect()
}

/// #393/AK3: The name of the tranche appears in the event only with several tranches.
#[test]
fn issue_393_ak3_tranche_name_only_with_several_tranches() {
    let one = renewals(house(&["A"]));
    assert_eq!(one.len(), 1, "{one:?}");
    assert!(one[0].starts_with("New mortgage period Haus:"), "{one:?}");

    let two = renewals(house(&["A", "B"]));
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two[0].starts_with("New mortgage period Haus (A):"), "{two:?}");
    assert!(two[1].starts_with("New mortgage period Haus (B):"), "{two:?}");
}
