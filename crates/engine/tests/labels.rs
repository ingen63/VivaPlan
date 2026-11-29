//! #333/AK5: labels of the app for field paths and the text of a change.

use engine::labels::{change_text, field_label};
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
