//! #333/AK5: labels of the app for field paths and the text of a change.

use engine::labels::{change_text, field_label, setting_text, variant_setting_text};
use serde_json::{json, Value};

#[test]
fn issue_333_ak5_label_comes_from_the_input_of_the_app() {
    assert_eq!(field_label("de", "withdrawal.floor").as_deref(), Some("Untergrenze"));
    assert_eq!(field_label("de", "wealth.cash").as_deref(), Some("Cash"));
}

#[test]
fn issue_333_ak5_point_in_time_suffix_is_ignored_and_unknown_paths_have_no_label() {
    assert_eq!(
        field_label("de", "withdrawal.floor@2030"),
        field_label("de", "withdrawal.floor")
    );
    assert_eq!(field_label("de", "no.such.field"), None);
}

#[test]
fn issue_333_ak5_shares_are_shown_in_percent() {
    let t = change_text("de", &Value::Null, "withdrawal.floor", &json!(0.95), &json!(0.805));
    assert_eq!(t, "Untergrenze: 95 % → 80.5 %");
}

#[test]
fn issue_333_ak5_numbers_use_thousands_separators_and_trim_zeros() {
    assert_eq!(
        change_text("de", &Value::Null, "wealth.cash", &json!(1234567), &json!(-1500.5)),
        "Cash: 1'234'567 → -1'500.5"
    );
    assert_eq!(
        change_text("de", &Value::Null, "wealth.cash", &json!(999), &json!(1000)),
        "Cash: 999 → 1'000"
    );
}

#[test]
fn issue_333_ak5_other_values_and_missing_labels() {
    assert_eq!(
        change_text("de", &Value::Null, "no.such.field", &Value::Null, &json!("x")),
        "no.such.field: – → x"
    );
    assert_eq!(
        change_text("de", &Value::Null, "no.such.field", &json!(true), &json!([1])),
        "no.such.field: ja → 1"
    );
}

/// #347/AK1: a part of a course has the label of the course, a row with its number.
#[test]
fn issue_347_ak1_parts_of_a_course_have_the_label_of_the_course() {
    let de = field_label("de", "flows.spending").unwrap();
    assert!(de.starts_with("Lebenshaltung"), "{de}");
    let label = |l: &str, p: &str| field_label(l, p).unwrap();
    assert_eq!(label("de", "flows.spending.rows.0.value"), format!("{de}, Zeile 1"));
    assert_eq!(label("de", "flows.spending.points.2.value"), format!("{de}, Zeile 3"));
    assert_eq!(label("de", "flows.spending.value"), de);
    let en = field_label("en", "flows.spending").unwrap();
    assert_eq!(label("en", "flows.spending.rows.1.value"), format!("{en}, Row 2"));
    assert_eq!(
        change_text(
            "de",
            &Value::Null,
            "flows.spending.rows.0.value",
            &json!(9700),
            &json!(8425)
        ),
        format!("{de}, Zeile 1: 9'700 → 8'425")
    );
    // a field that is no course gives no label to its parts
    assert_eq!(field_label("de", "withdrawal.floor.x"), None);
}

/// #349/AK4: choice fields have the label of the app, their values the label of the choice (as `describe choices`).
#[test]
fn issue_349_ak4_choice_fields_and_values_in_the_words_of_the_app() {
    assert_eq!(field_label("de", "returns.source").as_deref(), Some("Renditequelle"));
    assert_eq!(
        field_label("de", "withdrawal.strategy").as_deref(),
        Some("Entnahmestrategie")
    );
    assert_eq!(
        change_text(
            "de",
            &Value::Null,
            "returns.source",
            &json!("bootstrap"),
            &json!("parametric")
        ),
        "Renditequelle: Monte Carlo · historisch → Monte Carlo · parametrisch"
    );
    assert_eq!(
        change_text(
            "de",
            &Value::Null,
            "withdrawal.strategy",
            &json!("standard"),
            &json!("vpw")
        ),
        "Entnahmestrategie: Standard → Variable Prozententnahme (VPW)"
    );
    // the labels of describe section choices, in every language
    for language in engine::choices::LANGUAGES {
        for c in engine::choices::values(language)
            .into_iter()
            .filter(|c| ["returns.source", "withdrawal.strategy"].contains(&c.path.as_str()) && !c.labels.is_empty())
            .filter(|c| c.value != "three_buckets_guardrails")
        {
            let t = change_text(language, &Value::Null, &c.path, &json!(c.value), &json!(c.value));
            let label = field_label(language, &c.path).unwrap();
            assert_eq!(t, format!("{label}: {0} → {0}", c.labels[0]), "{language}");
        }
    }
    // a value that is no choice stays as it is
    assert_eq!(
        change_text("de", &Value::Null, "returns.source", &json!("nope"), &json!("x")),
        "Renditequelle: nope → x"
    );
}

/// #349/AK1, AK3: a setting in the words of the app; a helper field with its translation or without effect.
#[test]
fn issue_349_ak1_ak3_settings_in_the_words_of_the_app() {
    assert_eq!(
        setting_text("de", &Value::Null, "withdrawal.floor@2030", &json!(0.95)),
        "Untergrenze: 95 %"
    );
    assert_eq!(
        variant_setting_text("de", &Value::Null, "withdrawal.strategy", &json!("vpw"), None),
        "Entnahmestrategie: Variable Prozententnahme (VPW)"
    );
    let factor = field_label("de", "flows.spendingFactor").unwrap();
    let changes = [
        "Untergrenze: 95 % → 81 %".to_string(),
        "Obergrenze: 150 % → 128 %".to_string(),
    ];
    assert_eq!(
        variant_setting_text("de", &Value::Null, "flows.spendingFactor", &json!(0.85), Some(&changes)),
        format!("{factor}: 0.85 entspricht Untergrenze: 95 % → 81 %; Obergrenze: 150 % → 128 %")
    );
    assert_eq!(
        variant_setting_text("de", &Value::Null, "flows.spendingFactor", &json!(1.0), Some(&[])),
        format!("{factor}: 1 ändert in der App nichts")
    );
    let en = variant_setting_text(
        "en",
        &Value::Null,
        "flows.spendingFactor",
        &json!(0.85),
        Some(&changes[..1]),
    );
    assert!(en.contains("0.85 corresponds to Untergrenze"), "{en}");
}

/// #349/AK2: every field of the list of #333/AK1 has a label in every language and a translation (the spending
/// factor) or a reference: the fields of the app to change instead, each with its label, or that the program sets it.
#[test]
fn issue_349_ak2_every_hidden_field_has_a_label_and_a_translation_or_a_reference() {
    let plan = engine::api::example_plan();
    for h in engine::hidden::HIDDEN {
        let path = h.path.replace('*', "0");
        for language in engine::choices::LANGUAGES {
            let label = field_label(language, &path);
            assert!(
                label.as_ref().is_some_and(|l| *l != path && !l.is_empty()),
                "{language}: {} ohne Bezeichnung",
                h.path
            );
            let text = variant_setting_text(language, &Value::Null, &path, &json!(2), None);
            assert!(text.starts_with(label.as_deref().unwrap()), "{text}");
            match h.instead {
                Some(instead) => {
                    for word in instead.split([' ', ',', '(', ')']).filter(|w| w.contains('.')) {
                        let target = field_label(language, word);
                        assert!(target.is_some(), "{language}: {}: {word} ohne Bezeichnung", h.path);
                        assert!(text.contains(target.as_deref().unwrap()), "{text}");
                    }
                    assert!(!text.contains(instead), "{text}");
                }
                None => assert!(
                    matches!(h.purpose, engine::hidden::Purpose::Program),
                    "{}: ohne Verweis, aber nicht vom Programm gesetzt",
                    h.path
                ),
            }
        }
        if h.purpose == engine::hidden::Purpose::Computation {
            let t = engine::hidden::translate_spending_factor(&plan, 0.85).unwrap();
            assert!(!t.assignments.is_empty(), "{}: ohne Übersetzung", h.path);
        }
    }
}

/// A plan with a property, a named and an unnamed milestone (made up).
fn plan_350() -> Value {
    let mut p = engine::api::example_plan();
    p["milestones"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "msx1y2z3", "kind": "date", "date": "2045-06" }));
    p
}

/// #350/AK1: a reference to a milestone with its name and age as in the app, «never» and «after sale» with the
/// labels of the app; never the id of the milestone.
#[test]
fn issue_350_ak1_references_to_milestones_in_the_words_of_the_app() {
    let p = plan_350();
    let sell = "realestate.properties.1.sell";
    assert_eq!(setting_text("de", &p, sell, &json!("never")), "Verkauf ab: nie");
    assert_eq!(
        setting_text("de", &p, sell, &json!("sell_house")),
        "Verkauf ab: 75 Jahre (Alter 75)"
    );
    // unnamed milestone: «Meilenstein» with its number in the list, the age of the first person
    assert_eq!(
        change_text("de", &p, sell, &json!("never"), &json!("msx1y2z3")),
        "Verkauf ab: nie → Meilenstein 6 (Alter 75)"
    );
    // fixed milestone: its name from the text table
    assert_eq!(
        setting_text("de", &p, sell, &json!("retire")),
        "Verkauf ab: Bezug Pensionskasse (Alter 58)"
    );
    assert_eq!(
        setting_text("de", &p, "realestate.properties.1.buy", &json!("afterSale:obji5sap")),
        "Kauf ab: nach Verkauf von Haus"
    );
    assert_eq!(
        setting_text("de", &p, "realestate.properties.2.from", &json!("afterSale")),
        "Miete ab: nach Verkauf"
    );
    assert_eq!(setting_text("de", &p, sell, &json!("2031-04")), "Verkauf ab: 04.2031");
    assert_eq!(setting_text("en", &p, sell, &json!("never")), "Sale from: never");
    assert!(setting_text("fr", &p, sell, &json!("sell_house")).ends_with("(âge 75)"));
    // a free text is never taken for a reference
    assert_eq!(
        setting_text("de", &p, "milestones.3.name", &json!("retire")),
        "milestones.3.name: retire"
    );
}

/// #350/AK2: an object as the list of its fields with label and value in the units of the app, never as JSON.
#[test]
fn issue_350_ak2_objects_as_list_of_their_fields() {
    let p = plan_350();
    let a = json!({ "sustainability": 0.33, "wealthDrawdown": true, "wealthDrawdownRate": 0.03 });
    let t = setting_text("de", &p, "realestate.affordability", &a);
    assert_eq!(
        t,
        "Tragbarkeit: Höchstens vom Einkommen: 33 %, Vermögensverzehr in der Tragbarkeit anrechnen: ja, \
         Vermögensverzehr pro Jahr: 3 %"
    );
    // a constant course with its value, a list of objects in parentheses, unknown keys by their name
    let spending = field_label("de", "flows.spending").unwrap();
    assert_eq!(
        setting_text("de", &p, "flows.spending", &json!({ "mode": "const", "value": 9000 })),
        format!("{spending}: 9'000")
    );
    let t = setting_text("de", &p, "no.such", &json!([{ "a": 1 }, { "b": "never" }]));
    assert_eq!(t, "no.such: (a: 1); (b: nie)");
    for v in [&a, &p["realestate"]["properties"][0]] {
        let t = setting_text("de", &p, "realestate.properties.0", v);
        assert!(!t.contains('{') && !t.contains('['), "{t}");
    }
}

/// #350/AK3: the same in the text of a change.
#[test]
fn issue_350_ak3_changes_name_references_and_objects_in_the_words_of_the_app() {
    let p = plan_350();
    assert_eq!(
        change_text(
            "de",
            &p,
            "realestate.affordability",
            &Value::Null,
            &json!({ "fixCosts": 0.01 })
        ),
        "Tragbarkeit: – → Nebenkosten p.a. (vom Preis): 1 %"
    );
    assert_eq!(
        change_text(
            "de",
            &p,
            "realestate.properties.0.sell",
            &json!("sell_house"),
            &json!("never")
        ),
        "Verkauf ab: 75 Jahre (Alter 75) → nie"
    );
}

/// #318: the labels come from every script of the user interface (`app.js` is split per area): for each script of
/// `index.html` with an input `F("path", tr("key"))`, the first such path has its label.
#[test]
fn issue_318_labels_come_from_every_script_of_the_ui() {
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/ui");
    let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
    let load = index.split("data-load=\"").nth(1).unwrap().split('"').next().unwrap();
    let mut checked = 0;
    for script in load.split_whitespace() {
        let js = std::fs::read_to_string(ui.join(script)).unwrap();
        let first = js.split("F(\"").skip(1).find_map(|rest| {
            let (path, after) = rest.split_once('"')?;
            let simple = !path.contains('$') && !path.is_empty();
            (simple && after.starts_with(", tr(\"")).then(|| path.to_string())
        });
        if let Some(path) = first {
            assert!(field_label("de", &path).is_some(), "{script}: no label for {path}");
            checked += 1;
        }
    }
    // today the inputs are in editor.js and editor-taxes.js
    assert!(checked >= 2, "only {checked} scripts with inputs");
}

/// #328/AK1, AK4: the own rule (#323) in the words of the app: a parameter with its name, the trees with the label of
/// their formula, in every language.
#[test]
fn issue_328_ak4_parameters_of_the_own_rule_have_a_label() {
    assert_eq!(
        change_text(
            "de",
            &Value::Null,
            "withdrawal.custom.params.rate",
            &json!(0.04),
            &json!(0.037)
        ),
        "Eigene Regel: Parameter rate: 0.04 → 0.037"
    );
    assert_eq!(
        field_label("en", "withdrawal.custom.params.least").as_deref(),
        Some("Own rule: parameter least")
    );
    assert_eq!(
        field_label("de", "withdrawal.custom.budget.max[1]").as_deref(),
        Some("Eigene Regel: Entnahme pro Jahr (budget)")
    );
    assert_eq!(
        field_label("fr", "withdrawal.custom.memory").as_deref(),
        Some("Règle propre: Mémoire (memory)")
    );
    assert_eq!(
        field_label("it", "withdrawal.custom").as_deref(),
        Some("Regola propria")
    );
}
