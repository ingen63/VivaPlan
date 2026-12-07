//! #422/AK3: Values of an enumeration and the keys of the forms of a series and of an aggregate.

use super::*;

/// #422/AK3: A single value of a `oneOf` carries its meaning; several values in one alternative and a plain `enum`
/// share none.
#[test]
fn issue_422_ak3_enum_items_meanings() {
    let root = json!({ "definitions": {
        "A": { "oneOf": [ { "enum": ["x"], "description": "Ex." }, { "enum": ["y", "z"], "description": "Both." } ] },
        "B": { "enum": ["u"], "description": "Single." } } });
    let items =
        |d: &str| -> Vec<(String, String)> { enum_items(&root, d).into_iter().map(|i| (i.name, i.meaning)).collect() };
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(items("A"), [s("x", "Ex."), s("y", ""), s("z", "")]);
    assert_eq!(items("B"), [s("u", "")]);
}

/// #422/AK3: The forms of a series name their keys without `mode`, the aggregates theirs without `kind`.
#[test]
fn issue_422_ak3_forms_list_their_keys_without_the_discriminator() {
    let forms = series_forms().forms;
    assert!(forms.iter().any(|i| i.meaning.starts_with("keys ")));
    assert!(forms.iter().all(|i| !i.meaning.contains("mode")), "{forms:?}");
    let agg = metric_blocks().aggregate;
    assert!(agg.iter().any(|i| i.meaning.starts_with("keys ")));
    assert!(
        agg.iter()
            .all(|i| !i.meaning.starts_with("keys kind") && !i.meaning.contains(", kind")),
        "{agg:?}"
    );
}
