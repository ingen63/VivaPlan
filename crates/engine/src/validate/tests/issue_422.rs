//! #422/AK3: Current year, late start of a course, end of the pillar 3a and the real wage growth in the checks.

use crate::validate::*;
use serde_json::{json, Value};

/// Example plan: start 2026-11, birth 1966-11, retirement and AHV 2031-11, end 2061-11.
fn base() -> Value {
    serde_json::from_str(include_str!("../../../assets/new.vplan")).unwrap()
}

fn plan(v: &Value) -> Plan {
    serde_json::from_value(v.clone()).unwrap()
}

fn codes(v: &Value) -> Vec<&'static str> {
    validate(&plan(v)).into_iter().map(|i| i.message.code()).collect()
}

/// #422/AK3: The current year comes from the clock of the computer.
#[test]
fn issue_422_ak3_current_year_from_the_clock() {
    let y = current_year();
    assert!((2026..2200).contains(&y), "{y}");
}

/// #422/AK3: A course whose first step is the start applies from the start; a later first step is a late start.
#[test]
fn issue_422_ak3_course_starting_at_the_start_is_not_late() {
    let mut v = base();
    v["flows"]["income"] = json!({ "mode": "timed", "rows": [ { "from": "2026-11", "value": 5000 } ] });
    assert!(!codes(&v).contains(&"series_late_start"), "{:?}", codes(&v));
    v["flows"]["income"] = json!({ "mode": "timed", "rows": [ { "from": "2026-12", "value": 5000 } ] });
    assert!(codes(&v).contains(&"series_late_start"), "{:?}", codes(&v));
}

/// #422/AK3: With earned income until a retirement at 67 the pillar 3a ends then, not at the reference age 65.
#[test]
fn issue_422_ak3_pillar3a_ends_with_the_earned_income() {
    let mut v = base();
    v["flows"]["income"] = json!({ "mode": "const", "value": 5000 });
    v["flows"]["incomeEndsAtRetirement"] = json!(true);
    v["milestones"][1]["years"] = json!(67);
    let p = plan(&v);
    let r = crate::resolve::Resolver::new(&p).unwrap();
    assert_eq!(
        pillar3a::pillar3a_end_of(&p, &r, 0),
        Some(crate::time::YearMonth::new(2033, 11))
    );
}

/// #422/AK3: The real wage growth is unusual outside −2 % to 3 %.
#[test]
fn issue_422_ak3_real_wage_growth_outside_its_usual_range() {
    let unusual = |g: f64| {
        let mut v = base();
        v["returns"]["realWageGrowth"] = json!(g);
        codes(&v).contains(&"real_wage_growth_unusual")
    };
    assert!(!unusual(0.01));
    assert!(!unusual(-0.015));
    assert!(unusual(-0.03));
    assert!(unusual(0.04));
}

/// #422/AK3: A factor with steps from the start applies from the start; a later first step is a late start.
#[test]
fn issue_422_ak3_factor_starting_at_the_start_is_not_late() {
    let factor = |from: &str| json!({ "mode": "factor", "base": 5000, "factor": { "mode": "timed", "rows": [ { "from": from, "value": 1 } ] } });
    let mut v = base();
    v["flows"]["income"] = factor("2026-11");
    assert!(!codes(&v).contains(&"series_late_start"), "{:?}", codes(&v));
    v["flows"]["income"] = factor("2026-12");
    assert!(codes(&v).contains(&"series_late_start"), "{:?}", codes(&v));
}
