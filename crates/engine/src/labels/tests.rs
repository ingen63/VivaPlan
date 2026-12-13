use super::*;
use serde_json::json;

/// Every field path `field_label` knows a label for: the inputs of the app (a course also with a row), the other
/// inputs, the fields the app does not show and the own rule.
fn labelled_paths() -> Vec<String> {
    let mut paths = vec![];
    for (pattern, _, course) in inputs() {
        let path = match pattern.split_first() {
            Some((first, rest)) if first == "*" => format!("a.b.{}", rest.join(".")),
            _ => pattern.join("."),
        }
        .replace('*', "0");
        if *course {
            paths.push(format!("{path}.rows.0.value"));
        }
        paths.push(path);
    }
    paths.extend(OTHER_INPUTS.iter().map(|(p, _)| p.replace('*', "0")));
    paths.extend(crate::hidden::HIDDEN.iter().map(|h| h.path.replace('*', "0")));
    paths.extend(
        [
            "withdrawal.custom",
            "withdrawal.custom.params.x",
            "withdrawal.custom.budget",
            "withdrawal.custom.memory",
        ]
        .map(str::to_string),
    );
    paths
}

/// A plan with the simulation start on `start` (a milestone with a date).
fn plan_starting(start: &str) -> Value {
    json!({ "milestones": [{ "id": "start", "kind": "date", "date": start }] })
}

/// #433/AK2: no label `field_label` can give contains a placeholder in braces, in any language, with or without a
/// plan.
#[test]
fn issue_433_ak2_no_placeholder_in_any_label() {
    let plans = [Value::Null, plan_starting("2031-04"), crate::api::example_plan()];
    let paths = labelled_paths();
    let mut checked = 0;
    for language in crate::choices::LANGUAGES {
        for path in &paths {
            for plan in &plans {
                let Some(label) = plan_field_label(language, plan, path) else {
                    continue;
                };
                assert!(!label.contains(['{', '}']), "{language}: {path}: {label}");
                checked += 1;
            }
        }
    }
    assert!(checked > 400, "only {checked} labels");
}

/// #433/AK1, AK3: the labels with the simulation start name it as MM.YYYY in every language; without a start the
/// parentheses are left out.
#[test]
fn issue_433_ak1_ak3_simulation_start_as_month_and_year() {
    let plan = plan_starting("2031-04");
    let paths = [
        "pension.pk.capital",
        "partner.pk.capital",
        "pillar3a.0.balance",
        "realestate.properties.0.worth",
        "wealth",
    ];
    for language in crate::choices::LANGUAGES {
        for path in paths {
            let label = plan_field_label(language, &plan, path).unwrap();
            assert!(label.ends_with(" (04.2031)"), "{language}: {path}: {label}");
            let without = field_label(language, path).unwrap();
            assert_eq!(format!("{without} (04.2031)"), label, "{language}: {path}");
            assert!(!without.contains('('), "{language}: {path}: {without}");
        }
    }
    // a start as an age: the birth of the person plus the years
    let by_age = json!({
        "household": { "persons": [{ "id": "p1", "birth": "1970-11" }] },
        "milestones": [{ "id": "start", "kind": "age", "person": "p1", "years": 60.5 }],
    });
    assert_eq!(
        plan_field_label("de", &by_age, "pension.pk.capital").as_deref(),
        Some("Altersguthaben per Simulationsstart (05.2031)")
    );
    assert_eq!(start_text(&json!({ "milestones": [] })), None);
}

/// #433/AK2: the income of the partner names the person as the app does («· Name»), without a name it is left out.
#[test]
fn issue_433_ak2_income_of_the_partner_with_its_person() {
    let plan = json!({ "household": { "persons": [{ "name": "Anna" }, { "name": "Ben" }] } });
    assert_eq!(
        plan_field_label("de", &plan, "partner.income").as_deref(),
        Some("Einkünfte aus Erwerb netto / Jahr · Ben")
    );
    assert_eq!(
        field_label("de", "partner.income.rows.0.value").as_deref(),
        Some("Einkünfte aus Erwerb netto / Jahr, Zeile 1")
    );
}
