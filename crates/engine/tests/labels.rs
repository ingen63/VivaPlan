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
    let t = change_text("de", "withdrawal.floor", &json!(0.95), &json!(0.805));
    assert_eq!(t, "Untergrenze: 95 % → 80.5 %");
}

#[test]
fn issue_333_ak5_numbers_use_thousands_separators_and_trim_zeros() {
    assert_eq!(
        change_text("de", "wealth.cash", &json!(1234567), &json!(-1500.5)),
        "Cash: 1'234'567 → -1'500.5"
    );
    assert_eq!(
        change_text("de", "wealth.cash", &json!(999), &json!(1000)),
        "Cash: 999 → 1'000"
    );
}

#[test]
fn issue_333_ak5_other_values_and_missing_labels() {
    assert_eq!(
        change_text("de", "no.such.field", &Value::Null, &json!("x")),
        "no.such.field: – → x"
    );
    assert_eq!(
        change_text("de", "no.such.field", &json!(true), &json!([1])),
        "no.such.field: true → [1]"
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
        change_text("de", "flows.spending.rows.0.value", &json!(9700), &json!(8425)),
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
        change_text("de", "returns.source", &json!("bootstrap"), &json!("parametric")),
        "Renditequelle: Monte Carlo · historisch → Monte Carlo · parametrisch"
    );
    assert_eq!(
        change_text("de", "withdrawal.strategy", &json!("standard"), &json!("vpw")),
        "Entnahmestrategie: Standard → Variable Prozententnahme (VPW)"
    );
    // the labels of describe section choices, in every language
    for language in engine::choices::LANGUAGES {
        for c in engine::choices::values(language)
            .into_iter()
            .filter(|c| ["returns.source", "withdrawal.strategy"].contains(&c.path.as_str()) && !c.labels.is_empty())
            .filter(|c| c.value != "three_buckets_guardrails")
        {
            let t = change_text(language, &c.path, &json!(c.value), &json!(c.value));
            let label = field_label(language, &c.path).unwrap();
            assert_eq!(t, format!("{label}: {0} → {0}", c.labels[0]), "{language}");
        }
    }
    // a value that is no choice stays as it is
    assert_eq!(
        change_text("de", "returns.source", &json!("nope"), &json!("x")),
        "Renditequelle: nope → x"
    );
}

/// #349/AK1, AK3: a setting in the words of the app; a helper field with its translation or without effect.
#[test]
fn issue_349_ak1_ak3_settings_in_the_words_of_the_app() {
    assert_eq!(
        setting_text("de", "withdrawal.floor@2030", &json!(0.95)),
        "Untergrenze: 95 %"
    );
    assert_eq!(
        variant_setting_text("de", "withdrawal.strategy", &json!("vpw"), None),
        "Entnahmestrategie: Variable Prozententnahme (VPW)"
    );
    let factor = field_label("de", "flows.spendingFactor").unwrap();
    let changes = [
        "Untergrenze: 95 % → 81 %".to_string(),
        "Obergrenze: 150 % → 128 %".to_string(),
    ];
    assert_eq!(
        variant_setting_text("de", "flows.spendingFactor", &json!(0.85), Some(&changes)),
        format!("{factor}: 0.85 entspricht Untergrenze: 95 % → 81 %; Obergrenze: 150 % → 128 %")
    );
    assert_eq!(
        variant_setting_text("de", "flows.spendingFactor", &json!(1.0), Some(&[])),
        format!("{factor}: 1 ändert in der App nichts")
    );
    let en = variant_setting_text("en", "flows.spendingFactor", &json!(0.85), Some(&changes[..1]));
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
            let text = variant_setting_text(language, &path, &json!(2), None);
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
