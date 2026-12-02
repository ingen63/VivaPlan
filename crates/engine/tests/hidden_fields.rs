//! #333: Fields the app does not show, and the translation of `flows.spendingFactor` into fields the app shows.

use engine::hidden::{deviations, find, translate_spending_factor, HIDDEN};
use serde_json::{json, Value};

/// Fields with an input that the text search in `app.js` does not find (the input is built differently), with the place.
const SHOWN_ELSEWHERE: &[(&str, &str)] = &[
    ("optimization.ranges", "section Optimization, ranges per parameter"),
    (
        "realestate.defaultTaxValue",
        "section Taxes, card «Abzüge vom Vermögen», switch tax value",
    ),
    ("realestate.affordability.wealthDrawdown", "settings, affordability"),
    ("taxes.mode", "section Taxes, choice «Wohnort» / «Eigene Tabellen»"),
    ("taxes.propertyGainOwn", "section Taxes, switch own property gains tax"),
    ("taxes.deductions.*.taxBill", "section Taxes, dialog «Steuerrechnung»"),
];

/// The scripts of the user interface together (#318: `app.js` is split per area).
fn app_js() -> String {
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/ui");
    let mut files: Vec<_> = std::fs::read_dir(&ui)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "js"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The app builds the input of a field with a path ending in its key (`"wealth.cash"`, `` `${p}.lumpsum` ``).
fn has_input(app: &str, path: &str) -> bool {
    let key = path.rsplit('.').next().unwrap_or(path);
    ['.', '"', '`']
        .iter()
        .any(|a| ['"', '`'].iter().any(|b| app.contains(&format!("{a}{key}{b}"))))
}

/// #333/AK1: every field of the schema has an input in the app or is in the list with its purpose; every entry of
/// the list is a field of the schema.
#[test]
fn issue_333_ak1_every_field_is_shown_or_listed() {
    let app = app_js();
    let leaves: Vec<String> = engine::describe::schema_leaves().into_iter().map(|l| l.path).collect();
    let missing: Vec<&String> = leaves
        .iter()
        .filter(|p| find(p).is_none() && !SHOWN_ELSEWHERE.iter().any(|s| s.0 == p.as_str()) && !has_input(&app, p))
        .collect();
    assert!(
        missing.is_empty(),
        "Felder ohne Eingabe in der App und nicht in engine::hidden::HIDDEN: {missing:?}"
    );
    for h in HIDDEN {
        assert!(
            leaves.iter().any(|l| find(l).is_some_and(|x| x.path == h.path)),
            "{} ist kein Feld des Schemas",
            h.path
        );
        assert!(!h.why.is_empty());
    }
    assert!(find("flows.spendingFactor").is_some());
    assert!(find("realestate.properties.3.inflation").is_some());
    assert!(find("flows.spending").is_none());
}

fn plan(strategy: &str) -> Value {
    let mut v = engine::api::example_plan();
    v["withdrawal"]["strategy"] = json!(strategy);
    v
}

/// #333/AK3: strategy with a withdrawal rate: floor 95 % and ceiling 150 % times 0.85 → 81 % and 128 %, spending
/// unchanged.
#[test]
fn issue_333_ak3_rate_strategy_scales_floor_and_ceiling() {
    let mut v = plan("guardrails");
    v["withdrawal"]["floor"] = json!(0.95);
    v["withdrawal"]["ceiling"] = json!(1.5);
    let t = translate_spending_factor(&v, 0.85).unwrap();
    assert_eq!(t.assignments, vec!["withdrawal.floor=0.81", "withdrawal.ceiling=1.28"]);
    assert!(t.notes[0].contains("80.75 %"), "{:?}", t.notes);
    assert_eq!(translate_spending_factor(&v, 1.0).unwrap().assignments.len(), 0);
}

/// #333/AK3: strategy with planned spending: spending 8'000 including a housing share of 1'000, factor 0.9 → 7'300.
#[test]
fn issue_333_ak3_planned_strategy_scales_spending_without_housing() {
    let mut v = plan("standard");
    v["flows"]["spending"] =
        json!({ "mode": "timed", "rows": [ { "from": "start", "value": 8000 }, { "from": "retire", "value": 6000 } ] });
    v["flows"]["spendingIncludesHousing"] = json!(true);
    v["realestate"] = json!({ "properties": [ { "name": "Miete", "status": "rent", "from": "start", "rent": 1000 } ] });
    let t = translate_spending_factor(&v, 0.9).unwrap();
    assert_eq!(t.assignments.len(), 1);
    let (path, value) = t.assignments[0].split_once('=').unwrap();
    assert_eq!(path, "flows.spending");
    let s: Value = serde_json::from_str(value).unwrap();
    assert_eq!(s["rows"][0]["value"], 7300.0);
    assert_eq!(s["rows"][1]["value"], 5500.0);
    // the translated plan computes as the plan with the factor (same planned living costs)
    let with_factor = {
        let mut x = v.clone();
        x["flows"]["spendingFactor"] = json!(0.9);
        x
    };
    let translated = engine::api::set_fields(&v, &t.assignments).unwrap();
    let living = |p: &Value| {
        let run = serde_json::to_value(engine::api::run(p, std::path::Path::new("."), None)).unwrap();
        run["single"]["records"][0]["plannedSpending"].as_f64().unwrap()
    };
    assert!((living(&with_factor) - living(&translated)).abs() < 1.0);
}

/// #333/AK6: a factor other than 1 is a deviation to show; 1 and a missing value are not.
#[test]
fn issue_333_ak6_deviations_of_hidden_fields() {
    let mut v = plan("standard");
    assert!(deviations(&v).is_empty());
    v["flows"]["spendingFactor"] = json!(0.85);
    let d = deviations(&v);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0]["path"], "flows.spendingFactor");
    assert_eq!(d[0]["value"], 0.85);
    v["flows"]["spendingFactor"] = json!(1);
    assert!(deviations(&v).is_empty());
}

/// #333/AK6: opening (upgrade) names a factor that deviates; a plan without it has no list.
#[test]
fn issue_333_ak6_upgrade_names_hidden_values() {
    let mut v = plan("standard");
    let out = serde_json::to_value(engine::api::upgrade_plan(&v)).unwrap();
    assert!(out.get("hidden").is_none());
    v["flows"]["spendingFactor"] = json!(0.85);
    let out = serde_json::to_value(engine::api::upgrade_plan(&v)).unwrap();
    assert_eq!(out["hidden"][0]["path"], "flows.spendingFactor");
}

/// All numbers of `a` and `b` agree up to `tol` (relative, at least absolute 0.01); returns the first difference.
fn first_difference(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            ((x - y).abs() > 1e-9 * x.abs().max(y.abs()) + 0.01).then(|| format!("{path}: {x} ≠ {y}"))
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(i, (x, y))| first_difference(x, y, &format!("{path}[{i}]"))),
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => x.iter().find_map(|(k, v)| {
            first_difference(v, y.get(k)?, &format!("{path}.{k}"))
                .or(y.get(k).is_none().then(|| format!("{path}.{k} missing")))
        }),
        _ => (a != b).then(|| format!("{path}: {a} ≠ {b}")),
    }
}

/// #362/AK1: for every strategy the plan with the factor and the plan with the translated fields give the same
/// records, also in the years before the retirement (factor and bounds chosen so that the translation needs no
/// rounding).
#[test]
fn issue_362_ak1_factor_and_translated_plan_give_the_same_records() {
    let records = |p: &Value| {
        let run = serde_json::to_value(engine::api::run(p, std::path::Path::new("."), None)).unwrap();
        run["single"]["records"].clone()
    };
    for (strategy, bucket_guardrails) in [
        ("standard", false),
        ("three_buckets", false),
        ("three_buckets", true),
        ("guardrails", false),
        ("fixed_rate", false),
        ("vpw", false),
        ("endowment", false),
    ] {
        let mut v = plan(strategy);
        v["flows"]["spending"] = json!({ "mode": "const", "value": 8000 });
        v["withdrawal"]["floor"] = json!(0.9);
        v["withdrawal"]["ceiling"] = json!(1.5);
        if bucket_guardrails {
            v["withdrawal"]["buckets"]["spending"] = json!("guardrails");
        }
        let t = translate_spending_factor(&v, 0.9).unwrap();
        assert!(!t.assignments.is_empty(), "{strategy}");
        let translated = engine::api::set_fields(&v, &t.assignments).unwrap();
        let mut with_factor = v.clone();
        with_factor["flows"]["spendingFactor"] = json!(0.9);
        let (a, b) = (records(&with_factor), records(&translated));
        assert!(a.as_array().is_some_and(|r| r.len() > 12), "{strategy}: {a}");
        let diff = first_difference(&a, &b, "records");
        assert!(
            diff.is_none(),
            "{strategy} (bucket guardrails {bucket_guardrails}): {diff:?}"
        );
    }
}
