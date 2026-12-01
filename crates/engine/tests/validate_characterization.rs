//! #317/AK1: Characterization test of the validation. For the example plans and the golden plans, and for variants of
//! them with one value changed (every number, text, list and switch in turn), the validation must produce the same
//! messages in the same order as recorded in `fixtures/validate-messages.txt`. Recorded before splitting up
//! `validate.rs`; take over intended changes with
//! `VALIDATE_UPDATE=1 cargo nextest run -p vivaplan-engine -E 'test(/^validate_characterization::/)'`.

use std::fmt::Write as _;
use std::path::Path;

use engine::model::Plan;
use engine::validate::validate_in;
use serde_json::{json, Value};

/// Fixed calendar year, so the warning about the age of the tax data does not depend on the clock.
const YEAR: i32 = 2026;

fn plans() -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = vec![
        (
            "example".into(),
            serde_json::from_str(include_str!("../assets/example.vplan")).unwrap(),
        ),
        (
            "new".into(),
            serde_json::from_str(include_str!("../assets/new.vplan")).unwrap(),
        ),
    ];
    out.extend(crate::golden::cases().into_iter().map(|(n, v)| (n.to_owned(), v)));
    out
}

/// Replacement values for a leaf of the plan.
fn variants(leaf: &Value) -> Vec<Value> {
    match leaf {
        Value::Number(_) => vec![json!(-1), json!(0), json!(1e12)],
        Value::String(_) => vec![json!(""), json!("x")],
        Value::Bool(b) => vec![json!(!b)],
        Value::Array(a) if !a.is_empty() => vec![json!([])],
        _ => vec![],
    }
}

/// All paths of the plan (as JSON pointers) with their values, in document order.
fn leaves(v: &Value, path: &str, out: &mut Vec<(String, Value)>) {
    match v {
        Value::Object(m) => m.iter().for_each(|(k, x)| leaves(x, &format!("{path}/{k}"), out)),
        Value::Array(a) => {
            out.push((path.to_owned(), v.clone()));
            a.iter()
                .enumerate()
                .for_each(|(i, x)| leaves(x, &format!("{path}/{i}"), out));
        }
        _ => out.push((path.to_owned(), v.clone())),
    }
}

/// The messages of the validation, one line each (severity, section, code, parameters, field).
fn messages(v: &Value) -> String {
    let Ok(plan) = serde_json::from_value::<Plan>(v.clone()) else {
        return "  (not readable)\n".into();
    };
    let mut s = String::new();
    for i in validate_in(&plan, YEAR) {
        let mut j = serde_json::to_value(&i).unwrap();
        j.as_object_mut().unwrap().remove("message"); // the text follows from code and parameters
        writeln!(s, "  {j}").unwrap();
    }
    s
}

fn record() -> String {
    let mut s = String::new();
    for (name, plan) in plans() {
        writeln!(s, "{name}\n{}", messages(&plan)).unwrap();
        let mut ls = vec![];
        leaves(&plan, "", &mut ls);
        for (path, leaf) in ls {
            for x in variants(&leaf) {
                let mut p = plan.clone();
                *p.pointer_mut(&path).unwrap() = x.clone();
                let m = messages(&p);
                if !m.is_empty() {
                    writeln!(s, "{name} {path} = {x}\n{m}").unwrap();
                }
            }
        }
    }
    s
}

#[test]
fn issue_317_ak1_validation_messages_unchanged() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/validate-messages.txt");
    let now = record();
    if std::env::var("VALIDATE_UPDATE").is_ok() {
        std::fs::write(&file, &now).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&file).expect("validate-messages.txt fehlt, mit VALIDATE_UPDATE=1 anlegen");
    if now != expected {
        let first = now.lines().zip(expected.lines()).position(|(a, b)| a != b);
        let at = first.unwrap_or(now.lines().count().min(expected.lines().count()));
        let ctx = |t: &str| {
            t.lines()
                .skip(at.saturating_sub(3))
                .take(6)
                .collect::<Vec<_>>()
                .join("\n")
        };
        panic!(
            "Meldungen weichen ab ab Zeile {}:\njetzt:\n{}\nerwartet:\n{}",
            at + 1,
            ctx(&now),
            ctx(&expected)
        );
    }
}
