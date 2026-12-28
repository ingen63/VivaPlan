//! #497: A computation divided into parts and merged gives the answer of the undivided one, compared as JSON text
//! (every digit), without the running time.

use std::path::{Path, PathBuf};

use engine::parts::{self, Part};
use engine::{api, dispatch};
use serde_json::{json, Value};

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// The example plan without variations and with `paths` paths; «rolling» has one path per start month of the series instead.
fn example(source: &str, paths: usize) -> Value {
    let mut p = api::example_plan();
    p["returns"]["source"] = json!(source);
    p["returns"]["series"] = json!("library:Shiller CHF.csv");
    p["returns"]["bootstrap"]["paths"] = json!(paths);
    p["returns"]["parametric"]["paths"] = json!(paths);
    p["scenarios"] = json!({ "sweeps": [] });
    p
}

/// With an annual series: «rolling» has one path per year instead of one per month.
fn short_series(mut p: Value) -> Value {
    p["returns"]["series"] = json!("library:Welt (JST).csv");
    p
}

fn comparable(mut v: Value) -> Value {
    if let Some(ms) = v.get_mut("elapsedMs") {
        *ms = json!(0);
    }
    v
}

fn whole(cmd: &str, args: &Value) -> Result<String, String> {
    dispatch::call(cmd, args, &library(), Path::new("/"))
        .map(|v| comparable(v).to_string())
        .map_err(|e| e.to_string())
}

/// Without the running time as text: parsing the answer could hide a difference in the last digit.
fn without_time(text: &str) -> String {
    let Some(at) = text.find(r#""elapsedMs":"#) else {
        return text.to_string();
    };
    let (head, rest) = text.split_at(at + r#""elapsedMs":"#.len());
    let end = rest.find([',', '}']).unwrap();
    format!("{head}0{}", &rest[end..])
}

/// Computes `count` parts and merges them in reverse order: the parts finish in any order.
fn divided(cmd: &str, args: &Value, count: usize) -> Result<String, String> {
    let bytes: Vec<Vec<u8>> = (0..count)
        .rev()
        .map(|i| parts::compute(cmd, args, &library(), Path::new("/"), Part::new(i, count).unwrap()).unwrap())
        .collect();
    let bytes: Vec<&[u8]> = bytes.iter().map(Vec::as_slice).collect();
    parts::merge(cmd, args, &library(), Path::new("/"), &bytes)
        .map(|t| without_time(&t))
        .map_err(|e| e.to_string())
}

/// Every division gives the undivided answer, which is returned.
fn same_in_parts(name: &str, cmd: &str, args: &Value, counts: &[usize]) -> Value {
    let expected = whole(cmd, args);
    for &count in counts {
        let got = divided(cmd, args, count);
        // not `assert_eq!`: the answers are megabytes long
        assert!(got == expected, "{name}: {count} parts differ from the undivided run");
    }
    expected.map_or_else(Value::String, |t| serde_json::from_str(&t).unwrap())
}

/// #497/AK1: 1'000 paths in 1, 3 and 8 parts, for every return source with many paths.
#[test]
fn issue_497_ak1_simulation_in_parts_is_the_undivided_one() {
    for source in ["bootstrap", "parametric", "rolling"] {
        let args = json!({ "plan": example(source, 1000), "path": null });
        let v = same_in_parts(source, "run_simulation", &args, &[1, 3, 8]);
        assert!(v["error"].is_null(), "{source}: {}", v["error"]);
        let runs = v["batch"]["summary"]["runs"].as_u64().unwrap();
        assert!(
            if source == "rolling" { runs > 100 } else { runs == 1000 },
            "{source}: {runs}"
        );
        assert_eq!(v["batch"]["details"].as_array().unwrap().len(), 6, "{source}");
    }
}

/// #497/AK2: Variations, with a combination that cannot be computed in between.
#[test]
fn issue_497_ak2_scenarios_in_parts_are_the_undivided_ones() {
    for source in ["bootstrap", "parametric", "rolling"] {
        let mut plan = short_series(example(source, 100));
        plan["scenarios"]["sweeps"] = json!([
            { "param": "flows.spendingFactor", "from": 0.9, "to": 1.3, "step": 0.2 },
            { "param": "wealth.stockShare", "from": 0.6, "to": 1.4, "step": 0.4 }
        ]);
        let v = same_in_parts(source, "run_simulation", &json!({ "plan": plan }), &[1, 3, 8]);
        let results = v["scenarios"]["results"].as_array().unwrap();
        assert_eq!(results.len(), 9, "{source}");
        assert!(results.iter().any(|r| r["runs"].as_u64() > Some(20)), "{source}");
        assert!(v["batch"].is_object(), "{source}");
    }
}

/// #497/AK2: Recomputed runs of a variation step, also with fewer runs than parts and with every kind of error.
#[test]
fn issue_497_ak2_recomputed_runs_in_parts_are_the_undivided_ones() {
    let mut plan = example("bootstrap", 200);
    plan["scenarios"] = json!({ "sweeps": [], "select": [{ "param": "wealth.stockShare", "value": 0.4 }] });
    let mut broken = plan.clone();
    broken["scenarios"]["select"] = json!([{ "param": "gibt.es.nicht", "value": 1 }]);
    let picks = json!([[0, 17], [1, 3], [5, 199], [50, 0], [95, 42], [99, 17]]);
    let many: Vec<Value> = (0..=api::MAX_PICKS).map(|i| json!([50, i])).collect();
    let cases = [
        ("six runs", json!({ "plan": plan, "picks": picks }), 6),
        ("one run", json!({ "plan": plan, "picks": [[50, 7]] }), 1),
        ("no run", json!({ "plan": plan, "picks": [] }), 0),
        (
            "unknown path",
            json!({ "plan": plan, "picks": [[0, 1], [1, 2], [5, 200], [50, 900]] }),
            0,
        ),
        ("too many", json!({ "plan": plan, "picks": many }), 0),
        ("bad selection", json!({ "plan": broken, "picks": picks }), 0),
    ];
    for (name, args, details) in cases {
        let v = same_in_parts(name, "rerun_paths", &args, &[1, 3, 8]);
        assert_eq!(v["details"].as_array().unwrap().len(), details, "{name}");
        assert_eq!(v["error"].is_null(), details > 0 || name == "no run", "{name}");
    }
    // unreadable requests are an error of the command, not of the answer
    for picks in [json!("x"), Value::Null] {
        let v = same_in_parts(
            "unreadable",
            "rerun_paths",
            &json!({ "plan": plan, "picks": picks }),
            &[1, 3],
        );
        assert!(v.is_string(), "{v}");
    }
}

fn request() -> Value {
    json!({ "strategies": ["standard", "fixed_rate"], "paths": 12, "checkPaths": 20, "samples": 2,
            "seed": 3, "property": "both" })
}

/// #497/AK3: The recommendation (order, parameters, values for the plan) and all metrics of an optimization.
// slow: four searches, undivided and in three divisions
#[test]
fn issue_497_ak3_optimization_in_parts_is_the_undivided_one() {
    for source in ["bootstrap", "parametric"] {
        let args = json!({ "plan": example(source, 100), "request": request() });
        let v = same_in_parts(source, "optimize", &args, &[1, 3, 8]);
        let outcomes = v["outcomes"].as_array().unwrap_or_else(|| panic!("{source}: {v}"));
        assert!(outcomes.len() >= 3, "{source}");
        assert!(outcomes.iter().all(|o| o["evaluations"].as_u64() > Some(5)), "{source}");
        assert!(v["reference"]["metrics"]["median"].as_f64() > Some(0.0), "{source}");
    }
}

/// #497/AK3: The comparison of the strategies without search.
#[test]
fn issue_497_ak3_comparison_in_parts_is_the_undivided_one() {
    for source in ["bootstrap", "parametric", "rolling"] {
        let args = json!({ "plan": short_series(example(source, 50)), "request": { "compare": true } });
        let v = same_in_parts(source, "optimize", &args, &[1, 3, 8, 12]);
        assert_eq!(v["outcomes"].as_array().map(Vec::len), Some(7), "{source}: {v}");
    }
}

/// #497/AK4: Fewer paths than parts, and a single path (fixed returns, historical course), with and without variations.
#[test]
fn issue_497_ak4_few_paths_and_a_single_path() {
    let sweeps = json!([{ "param": "wealth.stockShare", "from": 0.4, "to": 0.6, "step": 0.1 }]);
    for (source, paths) in [
        ("bootstrap", 3),
        ("parametric", 1),
        ("bootstrap", 2),
        ("fixed", 0),
        ("historical", 0),
    ] {
        let mut plan = example(source, paths);
        plan["returns"]["startDate"] = json!("1970-01");
        for with_sweeps in [false, true] {
            if with_sweeps {
                plan["scenarios"]["sweeps"] = sweeps.clone();
            }
            let name = format!("{source} {paths}");
            let v = same_in_parts(&name, "run_simulation", &json!({ "plan": plan }), &[1, 3, 8]);
            assert!(v["error"].is_null(), "{name}: {}", v["error"]);
            assert_eq!(v["single"].is_object(), paths < 2, "{name}");
            assert_eq!(v["scenarios"].is_object(), with_sweeps, "{name}");
        }
    }
}

/// #497/AK4: Errors are those of the undivided computation.
#[test]
fn issue_497_ak4_errors_are_the_undivided_ones() {
    let mut no_series = example("bootstrap", 50);
    no_series["returns"]["series"] = json!("library:Fehlt.csv");
    for (name, plan) in [
        ("no plan", json!({})),
        ("no series", no_series),
        ("no paths", example("bootstrap", 0)),
    ] {
        let v = same_in_parts(name, "run_simulation", &json!({ "plan": plan }), &[1, 3]);
        assert!(v["error"].is_object(), "{name}: {v}");
    }
    let plan = example("bootstrap", 50);
    for (name, request) in [
        ("unknown strategy", json!({ "strategies": ["x"] })),
        ("no paths", json!({ "paths": 0 })),
        ("unreadable", json!({ "paths": "x" })),
    ] {
        let v = same_in_parts(name, "optimize", &json!({ "plan": plan, "request": request }), &[1, 3]);
        assert!(v.is_string(), "{name}: {v}");
    }
}
