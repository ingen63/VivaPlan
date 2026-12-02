use super::*;

fn example() -> Value {
    crate::api::example_plan()
}

fn set_ok(plan: &Value, list: &[&str]) -> Value {
    set(plan, &list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

fn set_err(plan: &Value, list: &[&str]) -> Vec<Message> {
    set(plan, &list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap_err()
}

/// #207/AK2: values of different types by the paths of the validation messages.
#[test]
fn issue_207_ak2_sets_values_by_path() {
    let v = set_ok(
        &example(),
        &[
            "wealth.stockShare=0.7",
            "household.persons.0.name=Max Muster",
            "withdrawal.strategy=\"fixed_rate\"",
            "withdrawal.fixedRate.rate=0.035",
            "milestones.1.years=60",
            "flows.spendingIncludesHousing=false",
            "returns.startDate=1990-01",
        ],
    );
    assert_eq!(v["wealth"]["stockShare"], json!(0.7));
    assert_eq!(v["household"]["persons"][0]["name"], "Max Muster");
    assert_eq!(v["withdrawal"]["strategy"], "fixed_rate");
    assert_eq!(v["withdrawal"]["fixedRate"]["rate"], json!(0.035));
    assert_eq!(v["milestones"][1]["years"], json!(60));
    assert_eq!(v["flows"]["spendingIncludesHousing"], json!(false));
    assert_eq!(v["returns"]["startDate"], "1990-01");
    // A text without quotes is a text; an enum value without quotes as well.
    let v = set_ok(&example(), &["withdrawal.strategy=vpw", "project.name=Test 2"]);
    assert_eq!(v["withdrawal"]["strategy"], "vpw");
    assert_eq!(v["project"]["name"], "Test 2");
    // A missing optional object is created.
    let mut base = example();
    base["withdrawal"].as_object_mut().unwrap().remove("vpw");
    let v = set_ok(
        &base,
        &["withdrawal.vpw.horizonAge=95", "withdrawal.vpw.realReturn=0.01"],
    );
    assert_eq!(v["withdrawal"]["vpw"], json!({ "horizonAge": 95, "realReturn": 0.01 }));
}

/// #207/AK2: an unknown path or a wrong type gives a message, and none of the changes is applied.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_207_ak2_unknown_path_or_wrong_type_changes_nothing() {
    let base = example();
    let e = set_err(&base, &["wealth.stockShare=0.7", "wealth.stockShar=0.5"]);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].code(), "field_path_unknown");
    assert_eq!(e[0].text(), "Unknown field path “wealth.stockShar”");
    let e = set_err(&base, &["wealth.cash=\"viel\"", "withdrawal.strategy=\"best\""]);
    assert_eq!(e.iter().map(Message::code).collect::<Vec<_>>(), ["field_type_wrong"; 2]);
    assert!(
        e[0].text().contains("wealth.cash") && e[0].text().contains("number"),
        "{}",
        e[0]
    );
    assert!(e[1].text().contains("\"standard\""), "{}", e[1]);
    for bad in [
        "household.persons.5.name=X",
        "household.persons.x.name=X",
        "wealth..cash=1",
        "wealth.cash.value=1",
        "nothing=1",
    ] {
        let e = set_err(&base, &[bad]);
        assert_eq!(e[0].code(), "field_path_unknown", "{bad}");
    }
    let e = set_err(&base, &["wealth.stockShare"]);
    assert_eq!(e[0].code(), "field_assignment_invalid");
    let e = set_err(&base, &["=1"]);
    assert_eq!(e[0].code(), "field_assignment_invalid");
    // Types inside an object are checked when reading the plan.
    let e = set_err(&base, &["wealth={\"cash\": \"x\"}"]);
    assert_eq!(e[0].code(), "field_changes_invalid");
    // A wrong month is reported as well (pattern of the schema, checked when reading).
    let e = set_err(&base, &["returns.startDate=1990-13"]);
    assert_eq!(e[0].code(), "field_changes_invalid");
    // A null where allowed is fine.
    set_ok(&base, &["withdrawal.floor=null"]);
    // A list of types: a text does not fit `["number", "null"]`.
    let e = set_err(&base, &["withdrawal.floor=\"x\""]);
    assert_eq!(e[0].code(), "field_type_wrong");
    assert!(e[0].text().contains("null, number"), "{}", e[0]);
    // A negative whole number is an `integer`; the range (no negative count) is checked when reading.
    let e = set_err(&base, &["returns.bootstrap.paths=-5"]);
    assert_eq!(e[0].code(), "field_changes_invalid");
    let e = set_err(&base, &["returns.bootstrap.paths=1.5"]);
    assert_eq!(e[0].code(), "field_type_wrong");
    assert!(e[0].text().contains("expected integer"), "{}", e[0]);
    set_ok(&base, &["returns.bootstrap.paths=500"]);
    // A field without a type in the schema (variations) takes any value.
    let v = set_ok(
        &base,
        &["scenarios.sweeps.0={\"param\": \"withdrawal.rate\", \"from\": 0.03, \"to\": 0.05, \"step\": 0.01}"],
    );
    assert_eq!(v["scenarios"]["sweeps"][0]["param"], "withdrawal.rate");
}

fn rows(v: &Value) -> Vec<(String, f64)> {
    v["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["from"].as_str().unwrap().to_string(), r["value"].as_f64().unwrap()))
        .collect()
}

/// #207/AK7: a point in time chooses the step from this point; an existing step is changed, otherwise a new step
/// begins there.
#[test]
fn issue_207_ak7_point_in_time_chooses_the_step() {
    let r = |list: &[(&str, f64)]| list.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
    // Constant stock share: before and after retirement
    let v = set_ok(
        &example(),
        &["wealth.stockShare@start=0.8", "wealth.stockShare@retire=0.5"],
    );
    assert_eq!(rows(&v["wealth"]["stockShare"]), r(&[("start", 0.8), ("retire", 0.5)]));
    // Existing step by milestone, new step by date and by age (birth 1970-06 → age 80 = 2050-06, existing row)
    let v = set_ok(
        &example(),
        &[
            "flows.spending@retire=9000",
            "flows.spending@2035-01=8900",
            "flows.spending@age:80=7000",
            "flows.spending@age:62.5=9100",
        ],
    );
    assert_eq!(
        rows(&v["flows"]["spending"]),
        r(&[
            ("start", 9700.0),
            ("retire", 9000.0),
            ("2032-12", 9100.0),
            ("2035-01", 8900.0),
            ("sell_house", 8200.0),
            ("2050-06", 7000.0),
        ])
    );
    // A constant course (`mode: const`) keeps its value before the new step.
    let v = set_ok(&example(), &["wealth.stockShare@retire=0.5"]);
    assert_eq!(rows(&v["wealth"]["stockShare"]), r(&[("start", 0.6), ("retire", 0.5)]));
    // A plain number as a course
    let mut base = example();
    base["wealth"]["stockShare"] = json!(0.6);
    let v = set_ok(&base, &["wealth.stockShare@ahv=0.4"]);
    assert_eq!(rows(&v["wealth"]["stockShare"]), r(&[("start", 0.6), ("ahv", 0.4)]));
    // The plan still computes, with the new step.
    let p: Plan = serde_json::from_value(v).unwrap();
    let res = crate::resolve::Resolver::new(&p).unwrap();
    let c = crate::resolve::Curve::compile(p.wealth.stock_share.as_series().unwrap(), &res).unwrap();
    assert_eq!(c.at(res.milestone("ahv").unwrap()), 0.4);
    assert_eq!(c.at(res.milestone("ahv").unwrap().plus(-1)), 0.6);
}

/// #207/AK7: errors with points in time.
#[test]
fn issue_207_ak7_point_in_time_errors() {
    let base = example();
    for (bad, code) in [
        ("wealth.stockShare@nowhere=0.5", "field_time_unknown"),
        ("wealth.stockShare@age:x=0.5", "field_time_unknown"),
        ("wealth.cash@retire=5", "field_not_series"),
        ("wealth.stockShare@retire=\"half\"", "field_type_wrong"),
    ] {
        let e = set_err(&base, &[bad]);
        assert_eq!(e[0].code(), code, "{bad}: {}", e[0]);
    }
    let mut no_person = base.clone();
    no_person["household"]["persons"] = json!([]);
    let e = set_err(&no_person, &["wealth.stockShare@age:60=0.5"]);
    assert!(!e.is_empty());
    // The plan before the change must be readable for a point in time.
    let mut broken = base.clone();
    broken["wealth"]["cash"] = json!("x");
    let e = set_err(&broken, &["wealth.stockShare@retire=0.5"]);
    assert_eq!(e[0].code(), "plan_incomplete_detail");
}

/// #207/AK4: differences with path, old and new value.
#[test]
fn issue_207_ak4_diff_lists_path_old_and_new() {
    let a = example();
    let b = set_ok(&a, &["wealth.stockShare=0.7", "household.persons.0.name=Max"]);
    let mut b2 = b.clone();
    b2["pillar3a"].as_array_mut().unwrap().clear();
    b2["project"]
        .as_object_mut()
        .unwrap()
        .insert("note".into(), json!("neu"));
    let d = diff(&a, &b2);
    assert_eq!(
        d.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        [
            "household.persons.0.name",
            "pillar3a.0",
            "project.note",
            "wealth.stockShare"
        ]
    );
    assert_eq!(d[0].old, "Erika Muster");
    assert_eq!(d[0].new, "Max");
    assert_eq!(d[1].new, Value::Null);
    assert_eq!(d[2].old, Value::Null);
    assert_eq!(d[3].old, json!({ "mode": "const", "value": 0.6 }));
    assert_eq!(d[3].new, json!(0.7));
    assert!(diff(&a, &a).is_empty());
}

#[test]
fn issue_207_schema_helpers() {
    assert!(nodes_at(&["wealth", "stockShare"]).iter().any(|n| is_series(n)));
    assert!(!nodes_at(&["wealth", "cash"]).iter().any(|n| is_series(n)));
    assert!(nodes_at(&["milestones", "0", "kind"]).len() >= 2);
    assert_eq!(type_names(&json!(1)), ["integer", "number"]);
    assert_eq!(type_names(&json!(1.5)), ["number"]);
    assert_eq!(resolve_ref(&json!({ "$ref": "#/other/X" })), &Value::Null);
}
