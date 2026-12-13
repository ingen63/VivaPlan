//! #434: The margin on a constraint in the search of `evaluate` stays within the range of a probability (0..1).
//! Fictitious plans only.

use std::path::{Path, PathBuf};

use engine::experiment::{self, ExperimentResult, Status};
use serde_json::{json, Value};

use crate::plan_builder::{parametric, PlanBuilder};

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn done(plan: &Value, exp: &Value) -> ExperimentResult {
    let out = experiment::evaluate(plan, exp, &library(), Some(&library()));
    assert_eq!(out.status, Status::Done, "{:?}", out.errors);
    out.result.expect("result")
}

/// Fixed returns (one path): cash only, returns, inflation and taxes 0; the wealth lasts, the ruin is 0.
fn fixed() -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../assets/new.vplan")).unwrap();
    v["limits"] = json!({"pkMax": 130, "ahvMax": 130});
    v["returns"]["fixed"] = json!({"stocks": 0, "bonds": 0, "inflation": 0, "saron": 0});
    v["returns"]["realWageGrowth"] = json!(0.0);
    v["taxes"] = json!({"multiplier": 1, "income": [[0, 0]], "wealth": [[0, 0]], "capital": [[0, 0]]});
    v["flows"]["spending"] = json!(1000);
    v["wealth"] = json!({"stocks": 0, "bonds": 0, "cash": 400_000, "stockShare": 0, "reserveMonths": 0});
    v["withdrawal"]["strategy"] = json!("fixed_rate");
    v
}

/// Fictitious household with Monte Carlo returns: 55 years old at the start, retirement in 10 years, end at 85.
fn monte_carlo(paths: usize) -> Value {
    let mut v = PlanBuilder::new("Margin")
        .dates("2030-01", "2040-01", "2059-12")
        .parametric(parametric(paths, 7))
        .build();
    v["household"]["persons"][0]["birth"] = json!("1975-01");
    v["flows"] = json!({
        "income": { "mode": "timed", "rows": [
            { "from": "start", "value": 9000 }, { "from": "retire", "value": 2500 } ] },
        "spending": 8000
    });
    v["wealth"] = json!({ "stocks": 500000, "bonds": 300000, "cash": 50000, "stockShare": 0.6, "reserveMonths": 6 });
    v["withdrawal"] = json!({ "strategy": "standard", "endowment": { "rate": 0.04, "smoothing": 0.5 } });
    v
}

fn metrics() -> Value {
    let never = json!({ "op": "le", "value": 0.0 });
    json!([
        { "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } },
        { "name": "success", "quantity": "depleted", "reduce": "atEnd",
          "aggregate": { "kind": "probability", "condition": never } },
        { "name": "end50", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "quantile", "q": 0.5 } }
    ])
}

/// Experiment with one variant (the spending of the plan) and one constraint.
fn experiment(spending: f64, metric: &str, op: &str, value: f64, margin: Option<f64>) -> Value {
    let mut e = json!({
        "vary": [ { "path": "flows.spending", "values": [spending] } ],
        "metrics": metrics(),
        "constraints": [ { "metric": metric, "op": op, "value": value } ],
        "objective": { "maximize": "end50" },
        "confirm": true
    });
    if let Some(m) = margin {
        e["budget"] = json!({ "margin": m });
    }
    e
}

/// Verdict of the search and of the confirmation, and the measured value of `metric` in the search.
fn verdict(plan: &Value, exp: &Value, metric: &str) -> (bool, bool, f64) {
    let r = done(plan, exp);
    let best = &r.ranking[0];
    let x = best
        .search
        .figures
        .iter()
        .find(|f| f.name == metric)
        .and_then(|f| f.value)
        .expect(metric);
    (
        best.search.feasible,
        best.confirm.as_ref().expect("confirm").feasible,
        x,
    )
}

/// #434/AK1: Fixed returns, `ruin le 0.05`, ruin 0: feasible in the search (the bound with the margin was negative).
#[test]
fn issue_434_ak1_ruin_0_with_fixed_returns_is_feasible_in_the_search() {
    let (search, confirm, ruin) = verdict(&fixed(), &experiment(1000.0, "ruin", "le", 0.05, None), "ruin");
    assert_eq!(ruin, 0.0);
    assert!(search, "search.feasible");
    assert!(confirm, "confirm.feasible");
}

/// #434/AK2: With many paths a value between limit − margin × SE and the limit stays infeasible in the search.
// slow: three experiments on 200 search paths
#[test]
fn issue_434_ak2_margin_still_applies_with_many_paths() {
    let p = monte_carlo(200);
    let budget = |margin: f64| json!({ "paths": 200, "confirmPaths": 200, "margin": margin });
    let mut e = experiment(8000.0, "ruin", "le", 1.0, None);
    e["budget"] = budget(2.0);
    let (_, _, ruin) = verdict(&p, &e, "ruin");
    assert!(ruin > 0.0 && ruin < 0.9, "{ruin}");
    // The limit just above the measured value: met without the margin, not met with it.
    let limit = ruin + 0.005;
    let se = (limit * (1.0 - limit) / 200.0).sqrt();
    assert!(limit - 2.0 * se < ruin && limit - 2.0 * se > 0.0, "{ruin} {se}");
    e["constraints"][0]["value"] = json!(limit);
    assert!(!verdict(&p, &e, "ruin").0, "infeasible with the margin");
    e["budget"] = budget(0.0);
    assert!(verdict(&p, &e, "ruin").0, "feasible without the margin");
}

/// #434/AK3: A value at the edge of the range that meets the constraint is feasible in the search; `lt 0` (and
/// `gt 1`) stay violated.
#[test]
fn issue_434_ak3_edge_of_the_range_feasible_strict_limit_violated() {
    let p = fixed();
    for (metric, op, value, expected) in [
        ("ruin", "le", 0.05, true),
        ("ruin", "lt", 0.05, true),
        ("success", "ge", 0.95, true),
        ("success", "gt", 0.95, true),
        ("ruin", "le", 0.0, true),
        ("ruin", "lt", 0.0, false),
        ("success", "ge", 1.0, true),
        ("success", "gt", 1.0, false),
    ] {
        let (search, confirm, x) = verdict(&p, &experiment(1000.0, metric, op, value, None), metric);
        assert_eq!(x, if metric == "ruin" { 0.0 } else { 1.0 }, "{metric}");
        assert_eq!(search, expected, "search: {metric} {op} {value}");
        assert_eq!(confirm, expected, "confirm: {metric} {op} {value}");
    }
}

/// #434/AK5: With `budget.margin: 0` the search and the confirmation give the same verdict for the same variant
/// (fixed returns: both stages compute the same path), for met and for violated constraints.
#[test]
fn issue_434_ak5_margin_0_same_verdict_in_search_and_confirmation() {
    let p = fixed();
    // Ruin 0 and success 1: the first four are met, the last four violated.
    for (metric, op, value, met) in [
        ("ruin", "le", 0.05, true),
        ("ruin", "lt", 0.05, true),
        ("success", "ge", 0.95, true),
        ("success", "gt", 0.95, true),
        ("ruin", "ge", 0.5, false),
        ("ruin", "lt", 0.0, false),
        ("success", "le", 0.5, false),
        ("success", "gt", 1.0, false),
    ] {
        let (search, confirm, ruin) = verdict(&p, &experiment(1000.0, metric, op, value, Some(0.0)), "ruin");
        assert_eq!(ruin, 0.0);
        assert_eq!(search, confirm, "{metric} {op} {value}");
        assert_eq!(search, met, "{metric} {op} {value}");
    }
}
