use super::{clean, split_first_sentence, DATA_KEYS};
use serde_json::Value;

/// Every `title` and `description` of the schema, without the values of data keys.
fn texts(v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                match x {
                    Value::String(s) if k == "title" || k == "description" => out.push((k.clone(), s.clone())),
                    _ if DATA_KEYS.contains(&k.as_str()) => {}
                    _ => texts(x, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
        _ => {}
    }
}

fn schema_texts() -> Vec<(String, String)> {
    let v: Value = serde_json::from_str(&crate::schema_json()).unwrap();
    let mut out = vec![];
    texts(&v, &mut out);
    out
}

/// The text outside of code in backticks.
fn outside_code(s: &str) -> String {
    s.split('`').step_by(2).collect::<Vec<_>>().join(" ")
}

/// A reference to an issue: `#` followed by a digit.
fn has_issue_number(s: &str) -> bool {
    let t = outside_code(s);
    let b = t.as_bytes();
    b.windows(2).any(|w| w[0] == b'#' && w[1].is_ascii_digit())
        || t.split_once(':')
            .is_some_and(|(h, _)| !h.is_empty() && h.chars().all(|c| c.is_ascii_digit() || c == '/'))
}

/// #443/AK1: No title and no description of the schema starts with an issue number or contains one, `crate::` or a
/// Rust reference in square brackets.
#[test]
fn issue_443_ak1_no_issue_numbers_and_rust_references() {
    let all = schema_texts();
    assert!(all.len() > 400, "{}", all.len());
    let bad: Vec<_> = all
        .iter()
        .filter(|(_, s)| has_issue_number(s) || s.contains("crate::") || s.contains("[`") || s.contains("Self::"))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// #443/AK1: The forms of issue numbers and Rust references in the doc comments.
#[test]
fn issue_443_ak1_clean_forms() {
    for (raw, want) in [
        (
            "264: Marker of [`crate::upgrade`]: no amortization.",
            "Marker of `upgrade`: no amortization.",
        ),
        ("58/#306: Earned income rises.", "Earned income rises."),
        ("Rule of the strategy (#6).", "Rule of the strategy."),
        (
            "Empty for the fixed milestones (#170): their name.",
            "Empty for the fixed milestones: their name.",
        ),
        ("Nominal. #306: Missing: yes.", "Nominal. Missing: yes."),
        ("Older files. #266 uses `rate`.", "Older files. Uses `rate`."),
        ("of residence (#272: new rows)", "of residence (new rows)"),
        ("free wealth, #266); mortgage", "free wealth); mortgage"),
        ("Deprecated (before #52): pillar 3a.", "Deprecated: pillar 3a."),
        ("older plans (before #69).", "older plans."),
        (
            "the plan dates from before #132, and",
            "the plan dates from an older version, and",
        ),
        (
            "Missing: as before #131 – in the mode",
            "Missing: as in older versions – in the mode",
        ),
        ("costs of illness (see [`crate::sim`]).", "costs of illness."),
        ("(start month, see [`crate::housing`]) and", "(start month) and"),
        ("Only for [`StockIndex::WorldCustom`].", "Only for `WorldCustom`."),
        ("Link [`Plan`](crate::model::Plan) here.", "Link `Plan` here."),
        ("Path `crate::tax::rate` here.", "Path `rate` here."),
        ("Labels `#1`, `#2` stay.", "Labels `#1`, `#2` stay."),
        ("Range [from, to, step] stays.", "Range [from, to, step] stays."),
    ] {
        assert_eq!(clean(raw), want, "{raw}");
    }
}

/// #443/AK2: Titles do not end in the middle of a sentence: every title of more than one word is one sentence that
/// ends with a period.
#[test]
fn issue_443_ak2_titles_are_one_sentence() {
    let bad: Vec<_> = schema_texts()
        .into_iter()
        .filter(|(k, s)| k == "title" && s.contains(' '))
        .filter(|(_, s)| !s.ends_with('.') || !split_first_sentence(s).1.is_empty())
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// #443/AK2: The first sentence is the title, abbreviations do not end it.
#[test]
fn issue_443_ak2_first_sentence() {
    let s = |t: &str| split_first_sentence(t);
    assert_eq!(s("Foo e.g. bar. Rest."), ("Foo e.g. bar.".into(), "Rest.".into()));
    assert_eq!(
        s("Rate 2 % p.a. of it. Rest."),
        ("Rate 2 % p.a. of it.".into(), "Rest.".into())
    );
    assert_eq!(
        s("Floor (share, i.e. 0. 5). Rest."),
        ("Floor (share, i.e. 0. 5).".into(), "Rest.".into())
    );
    assert_eq!(
        s("Code `a. b` here. Rest."),
        ("Code `a. b` here.".into(), "Rest.".into())
    );
    assert_eq!(s("One sentence only."), ("One sentence only.".into(), String::new()));
    let mut node = serde_json::json!({ "title": "191: `monthly` is the pension; the simulation reduces or increases",
        "description": "it itself. Older plans (before #52) held it." });
    super::tidy(&mut node);
    assert_eq!(
        node["title"],
        "`monthly` is the pension; the simulation reduces or increases it itself."
    );
    assert_eq!(node["description"], "Older plans held it.");
    let mut node = serde_json::json!({ "title": "Plan", "description": "264: A plan." });
    super::tidy(&mut node);
    assert_eq!(node, serde_json::json!({ "title": "Plan", "description": "A plan." }));
}

/// Without `title` and `description`, also not those of data keys: keys, types and required fields.
fn structure(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .filter(|(k, x)| !((*k == "title" || *k == "description") && x.is_string()))
                .map(|(k, x)| {
                    (
                        k.clone(),
                        if DATA_KEYS.contains(&k.as_str()) {
                            x.clone()
                        } else {
                            structure(x)
                        },
                    )
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(structure).collect()),
        _ => v.clone(),
    }
}

/// #443/AK3: The structure of the schema stays the same: keys, types and required fields before and after tidying the
/// texts, without `title` and `description`.
#[test]
fn issue_443_ak3_structure_unchanged() {
    let raw = crate::raw_schema();
    let tidy: Value = serde_json::from_str(&crate::schema_json()).unwrap();
    assert_ne!(raw, tidy, "the texts change");
    assert_eq!(structure(&raw), structure(&tidy));
    // data keys keep their texts
    assert_eq!(
        raw["definitions"]["Plan"].get("default"),
        tidy["definitions"]["Plan"].get("default")
    );
}

/// #490/AK1: Punctuation after a dropped reference, Rust paths with underscores or at the end of the text, and
/// brackets inside code (mutants of the weekly run on 20.12.2026).
#[test]
fn issue_490_ak1_clean_edges() {
    for (raw, want) in [
        ("Value as in #218, see below.", "Value as in, see below."),
        ("Shares #12; rest", "Shares; rest"),
        ("Step crate::sim_run::step here.", "Step step here."),
        ("see crate::tax::rate", "see rate"),
    ] {
        assert_eq!(clean(raw), want, "{raw}");
    }
    assert_eq!(
        split_first_sentence("Use `f(x` now. Rest."),
        ("Use `f(x` now.".into(), "Rest.".into())
    );
    assert_eq!(
        split_first_sentence("(See `x)` here. More). Rest."),
        ("(See `x)` here. More).".into(), "Rest.".into())
    );
}
