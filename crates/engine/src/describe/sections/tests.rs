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

/// The meaning of an entry of a list of items.
fn meaning_of<'a>(items: &'a [Item], name: &str) -> &'a str {
    items
        .iter()
        .find(|i| i.name == name)
        .map(|i| i.meaning.as_str())
        .unwrap_or_else(|| panic!("no entry {name} in {items:?}"))
}

/// #440/AK1: Every entry of the section `experiment` (keys, forms of `vary` and `objective`, methods) has a meaning.
#[test]
fn issue_440_ak1_every_experiment_entry_has_a_meaning() {
    let f = experiment_forms();
    let all = [&f.keys, &f.vary, &f.objective, &f.methods];
    assert!(all.iter().all(|items| !items.is_empty()));
    for items in all {
        for i in items {
            assert!(!i.meaning.trim().is_empty(), "{} has no meaning", i.name);
        }
    }
}

/// #440/AK2: `constraints` names the operators, `search` every method of [`crate::experiment::Method`], each form of
/// `objective` what is maximized or minimized; the texts are not cut.
#[test]
fn issue_440_ak2_constraints_search_and_objective_name_their_content() {
    use crate::experiment::Method;
    let f = experiment_forms();
    let words = |t: &str| -> Vec<String> {
        t.split(|c: char| !c.is_ascii_alphanumeric())
            .map(str::to_string)
            .collect()
    };
    let constraints = meaning_of(&f.keys, "constraints");
    for op in ["le", "lt", "ge", "gt"] {
        assert!(
            words(constraints).iter().any(|w| w == op),
            "{op} missing in {constraints}"
        );
    }
    // Every method of the code: the match breaks the build when a method is added.
    let methods = [Method::Grid, Method::Pattern, Method::Cma].map(|m| {
        match m {
            Method::Grid | Method::Pattern | Method::Cma => {}
        }
        serde_json::to_value(m).unwrap().as_str().unwrap().to_string()
    });
    let names: Vec<&str> = f.methods.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, methods);
    let search = meaning_of(&f.keys, "search");
    for m in &methods {
        assert!(words(search).contains(m), "{m} missing in {search}");
    }
    for (kind, verb) in [
        ("maximize", "Maximize"),
        ("minimize", "Minimize"),
        ("weighted", "Maximize the weighted sum"),
        ("score", "Maximize the score"),
    ] {
        let t = meaning_of(&f.objective, kind);
        assert!(t.starts_with(verb), "{kind}: {t}");
    }
    for t in [constraints, search]
        .into_iter()
        .chain(f.objective.iter().map(|i| i.meaning.as_str()))
    {
        assert!(!t.ends_with('…'), "cut: {t}");
    }
}
