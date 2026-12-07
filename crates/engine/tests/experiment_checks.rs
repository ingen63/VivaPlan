//! #422/AK2: Experiment: checks at their limits, the estimate, the hints on the paths and the reuse of the paths of
//! the search – cases the mutation test of 6.12.2026 found untested. Fictitious plans only.

use std::path::{Path, PathBuf};
use std::time::Instant;

use engine::experiment::{self, EvaluateOut, Status};
use serde_json::{json, Value};

use crate::plan_builder::{parametric, PlanBuilder};

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn evaluate(plan: &Value, exp: &Value) -> EvaluateOut {
    experiment::evaluate(plan, exp, &library(), Some(&library()))
}

fn codes(out: &EvaluateOut) -> Vec<&'static str> {
    out.errors.iter().map(|m| m.code()).collect()
}

/// Fictitious household: 55 years old at the start 2030-01, retirement 2040-01, end 2059-12 (360 months).
fn plan(paths: Option<usize>) -> Value {
    let mut b = PlanBuilder::new("Experiment").dates("2030-01", "2040-01", "2059-12");
    if let Some(n) = paths {
        b = b.parametric(parametric(n, 7));
    }
    let mut v = b.build();
    v["household"]["persons"][0]["birth"] = json!("1975-01");
    v["flows"] = json!({ "income": { "mode": "timed", "rows": [
        { "from": "start", "value": 9000 }, { "from": "retire", "value": 2500 } ] }, "spending": 6500 });
    v["wealth"] = json!({ "stocks": 500000, "bonds": 300000, "cash": 50000, "stockShare": 0.6, "reserveMonths": 6 });
    v
}

fn ruin() -> Value {
    json!({ "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } })
}

fn end50() -> Value {
    json!({ "name": "end50", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "quantile", "q": 0.5 } })
}

/// Errors of the experiment `exp` (with the metric `ruin`) on the example plan.
fn errors(exp: Value) -> Vec<&'static str> {
    let mut exp = exp;
    exp["metrics"] = json!([ruin()]);
    codes(&evaluate(&engine::api::example_plan(), &exp))
}

// ---------------------------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------------------------

/// #422/AK2: A wrong value is quoted in full up to 40 characters (with quotes), longer ones shortened with «…».
#[test]
fn issue_422_ak2_wrong_value_shortened_after_40_characters() {
    let text = |n: usize| {
        let out = evaluate(
            &engine::api::example_plan(),
            &json!({ "search": { "method": "x".repeat(n) } }),
        );
        out.errors[0].text().to_string()
    };
    let full = text(38);
    assert!(
        full.contains(&format!("\"{}\"", "x".repeat(38))) && !full.contains('…'),
        "{full}"
    );
    let cut = text(39);
    assert!(cut.contains(&format!("\"{}…", "x".repeat(39))), "{cut}");
}

/// #422/AK2: A missing required key of an object is named.
#[test]
fn issue_422_ak2_missing_key_of_a_metric() {
    let exp = json!({ "metrics": [ { "name": "x", "reduce": "atEnd", "aggregate": { "kind": "mean" } } ] });
    assert_eq!(
        codes(&evaluate(&engine::api::example_plan(), &exp)),
        ["experiment_key_missing"]
    );
}

/// #422/AK2: A range has exactly three entries: two or four are wrong, three are right.
#[test]
fn issue_422_ak2_range_needs_three_entries() {
    let vary = |r: Value| json!({ "vary": [ { "path": "wealth.stockShare", "range": r } ] });
    assert_eq!(errors(vary(json!([0.1, 0.2]))), ["experiment_items_count"]);
    assert_eq!(errors(vary(json!([0.1, 0.2, 0.1, 0.4]))), ["experiment_items_count"]);
    assert!(!errors(vary(json!([0.1, 0.2, 0.1]))).contains(&"experiment_items_count"));
    // a negative step is wrong; a step of 0 too (#423, below)
    assert_eq!(errors(vary(json!([0.1, 0.2, -0.1]))), ["experiment_range_invalid"]);
}

/// #423/AK1: A range with step 0 is reported as wrong instead of crashing the count of the variants, also with
/// equal bounds.
#[test]
fn issue_423_ak1_range_with_step_zero_is_invalid() {
    let vary = |r: Value| json!({ "vary": [ { "path": "wealth.stockShare", "range": r } ] });
    assert_eq!(errors(vary(json!([0.1, 0.2, 0.0]))), ["experiment_range_invalid"]);
    assert_eq!(errors(vary(json!([0.2, 0.2, 0.0]))), ["experiment_range_invalid"]);
}

/// #423/AK2: A range with a tiny step is counted without listing its values: a billion variants are too many
/// for the grid (before, the check listed all values and needed gigabytes of memory).
#[test]
fn issue_423_ak2_tiny_step_is_counted_without_listing_the_values() {
    let exp = json!({ "vary": [ { "path": "wealth.stockShare", "range": [0.0, 1.0, 1e-9] } ] });
    assert_eq!(errors(exp), ["experiment_too_many_variants"]);
}

/// #422/AK2: A group stands alone: with a path, a form or an offset the variation is wrong.
#[test]
fn issue_422_ak2_group_without_path_form_or_offset() {
    let group = json!([ { "set": { "wealth.stockShare": 0.5 } } ]);
    for extra in [
        json!({ "path": "wealth.stockShare" }),
        json!({ "values": [0.5] }),
        json!({ "offset": 0.1 }),
    ] {
        let mut d = extra.clone();
        d["group"] = group.clone();
        assert_eq!(errors(json!({ "vary": [d] })), ["experiment_variation_form"], "{extra}");
    }
    assert!(errors(json!({ "vary": [ { "group": group } ] })).is_empty());
}

/// #422/AK2: Paths, top and confirmation paths need at least 1, the margin at least 0.
#[test]
fn issue_422_ak2_budget_limits() {
    let budget = |b: Value| errors(json!({ "budget": b }));
    for k in ["paths", "top", "confirmPaths"] {
        assert_eq!(budget(json!({ k: 0 })), ["experiment_budget_invalid"], "{k}");
    }
    assert_eq!(budget(json!({ "margin": -0.1 })), ["experiment_budget_invalid"]);
    assert!(budget(json!({ "paths": 1, "top": 1, "confirmPaths": 1, "margin": 0 })).is_empty());
}

/// #422/AK2: A grid with exactly 10'000 variants is allowed (here stopped by another error, the budget).
#[test]
fn issue_422_ak2_grid_of_exactly_the_maximum() {
    let values: Vec<f64> = (0..100).map(|i| f64::from(i) / 100.0).collect();
    let exp = json!({ "vary": [
        { "path": "wealth.stockShare", "values": values },
        { "path": "withdrawal.endowment.rate", "values": values } ], "budget": { "paths": 0 } });
    assert_eq!(errors(exp.clone()), ["experiment_budget_invalid"]);
    let mut more = exp;
    more["vary"][0]["values"].as_array_mut().unwrap().push(json!(1.0));
    assert_eq!(
        errors(more),
        ["experiment_budget_invalid", "experiment_too_many_variants"]
    );
}

/// #422/AK2: A variant that is no valid plan is named (here an unknown time reference).
#[test]
fn issue_422_ak2_invalid_variant_is_named() {
    let exp = json!({ "vary": [ { "path": "pension.ahv.at", "values": ["nowhere"] } ] });
    assert_eq!(errors(exp), ["experiment_variant_invalid"]);
}

// ---------------------------------------------------------------------------------------------
// Paths, estimate and result
// ---------------------------------------------------------------------------------------------

/// #422/AK2: The Monte Carlo paths of search and confirmation must fit into memory: exactly the maximum
/// (50'000'000 path months / 360 months = 138'888 paths) is allowed, one path more is not.
#[test]
fn issue_422_ak2_paths_up_to_the_memory_limit() {
    let exp = |n: usize| {
        let values: Vec<f64> = (0..100).map(|i| f64::from(i) / 100.0).collect();
        json!({ "vary": [ { "path": "wealth.stockShare", "values": values } ], "metrics": [ruin()],
            "budget": { "paths": n } })
    };
    let p = plan(Some(10));
    let at = evaluate(&p, &exp(138_888));
    assert_eq!(at.status, Status::NeedsConfirmation, "{:?}", codes(&at));
    let over = evaluate(&p, &exp(138_889));
    assert_eq!(codes(&over), ["paths_memory"]);
}

/// #422/AK2: At most 20'000'000 runs: exactly the maximum is allowed (100 variants × 200'000 paths on a plan of 120
/// months), one variant more is not.
#[test]
fn issue_422_ak2_runs_up_to_the_maximum() {
    let mut p = plan(Some(10));
    p["milestones"][2]["date"] = json!("2039-12");
    p["milestones"][1]["date"] = json!("2035-01");
    let exp = |n: usize| {
        let values: Vec<f64> = (0..n).map(|i| i as f64 / n as f64).collect();
        json!({ "vary": [ { "path": "wealth.stockShare", "values": values } ], "metrics": [ruin()],
            "budget": { "paths": 200_000 } })
    };
    let at = evaluate(&p, &exp(100));
    assert_eq!(at.status, Status::NeedsConfirmation, "{:?}", codes(&at));
    assert_eq!(at.estimate.unwrap().runs, 20_000_000);
    assert_eq!(codes(&evaluate(&p, &exp(101))), ["experiment_too_many_runs"]);
}

/// #422/AK2: Runs of the estimate: (variants × search paths + confirmed × confirmation paths) × passes; a pass for
/// the metrics and one for the score. Fixed returns: one path each.
#[test]
fn issue_422_ak2_estimate_counts_the_passes() {
    let p = plan(None);
    let vary = json!([ { "path": "wealth.stockShare", "values": [0.4, 0.5, 0.6] } ]);
    let runs = |exp: Value| {
        let out = evaluate(&p, &exp);
        assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
        out.estimate.expect("estimate")
    };
    let e = runs(json!({ "vary": vary, "metrics": [ruin()], "objective": { "score": {} },
        "budget": { "top": 2 }, "confirm": true }));
    assert_eq!((e.variants, e.runs), (3, (3 + 2) * 2));
    let e = runs(json!({ "vary": vary, "objective": { "score": {} }, "budget": { "top": 2 }, "confirm": true }));
    assert_eq!(e.runs, 3 + 2);
    let e = runs(json!({ "vary": vary, "metrics": [ruin()], "confirm": true }));
    assert_eq!(e.runs, 3);
}

/// #422/AK2: The pattern search estimates its evaluations per branch (samples + 2 + 12 per range).
#[test]
fn issue_422_ak2_estimate_of_the_pattern_search() {
    let out = evaluate(
        &plan(None),
        &json!({ "vary": [ { "path": "wealth.stockShare", "range": [0.2, 0.8, 0.1] } ], "metrics": [end50()],
            "objective": { "maximize": "end50" }, "search": { "method": "pattern", "samples": 3 }, "confirm": true }),
    );
    assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
    assert_eq!(out.estimate.unwrap().variants, 3 + 2 + 12);
}

/// #422/AK2: The pattern search evaluates a branch without a range once.
#[test]
fn issue_422_ak2_pattern_search_evaluates_a_branch_without_range_once() {
    let out = evaluate(
        &plan(None),
        &json!({ "vary": [ { "path": "wealth.stockShare", "values": [0.4, 0.6] } ], "metrics": [end50()],
            "objective": { "maximize": "end50" }, "search": { "method": "pattern" }, "confirm": true }),
    );
    assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
    assert_eq!(out.result.unwrap().variants, 2);
}

/// #422/AK2: Hint and flag of the paths: the same paths for search and confirmation with fixed returns and an
/// objective (hint); independent paths only with Monte Carlo and an objective.
#[test]
fn issue_422_ak2_hint_and_flag_of_independent_paths() {
    let vary = json!([ { "path": "wealth.stockShare", "values": [0.4, 0.6] } ]);
    let with = json!({ "vary": vary, "metrics": [end50()], "objective": { "maximize": "end50" },
        "budget": { "paths": 20, "confirmPaths": 20 }, "confirm": true });
    let without = json!({ "vary": vary, "metrics": [end50()], "budget": { "paths": 20 }, "confirm": true });
    let result = |p: &Value, exp: &Value| {
        let out = evaluate(p, exp);
        assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
        let r = out.result.unwrap();
        let hint = r.hints.iter().any(|m| m.code() == "experiment_confirm_same_paths");
        (hint, r.paths.independent)
    };
    assert_eq!(result(&plan(None), &with), (true, false));
    assert_eq!(result(&plan(None), &without), (false, false));
    assert_eq!(result(&plan(Some(20)), &with), (false, true));
    assert_eq!(result(&plan(Some(20)), &without), (false, false));
}

/// #422/AK2: Without an objective the listed variants are numbered from 1; the duration is measured in milliseconds.
#[test]
fn issue_422_ak2_listed_ranks_and_duration() {
    let t = Instant::now();
    let out = evaluate(
        &plan(None),
        &json!({ "vary": [ { "path": "wealth.stockShare", "values": [0.4, 0.6] } ], "metrics": [end50()],
            "confirm": true }),
    );
    let outside = t.elapsed().as_secs_f64() * 1e3;
    let r = out.result.expect("result");
    let ranks: Vec<usize> = r.listed.iter().map(|x| x.rank).collect();
    assert_eq!(ranks, [1, 2]);
    assert!(r.elapsed_ms <= outside, "{} {outside}", r.elapsed_ms);
    assert!(r.elapsed_ms > outside / 1000.0, "{} {outside}", r.elapsed_ms);
}

/// #422/AK2: A variant with other Monte Carlo inputs computes on its own paths, not on those of the search.
#[test]
fn issue_422_ak2_other_monte_carlo_inputs_use_their_own_paths() {
    let p = plan(Some(20));
    let out = evaluate(
        &p,
        &json!({ "vary": [ { "path": "returns.parametric.mu", "values": [0.06, 0.02] } ], "metrics": [end50()],
            "budget": { "paths": 20 }, "confirm": true }),
    );
    let r = out.result.expect("result");
    let mut seen: Vec<u64> = r
        .listed
        .iter()
        .map(|x| x.search.figures[0].value.unwrap().to_bits())
        .collect();
    seen.dedup();
    assert_eq!(seen.len(), 2, "the mean return changes the result");
}

/// #422/AK2: With fixed returns a variant that starts a year later (same length, same curves with dates only)
/// computes on its own path: the rate change on 2035-01 lies one year earlier in its months.
#[test]
fn issue_422_ak2_fixed_paths_of_another_start_are_not_reused() {
    let mut p = plan(None);
    p["returns"] = json!({ "source": "fixed", "fixed": {
        "stocks": { "mode": "timed", "rows": [ { "from": "2030-01", "value": 0.05 }, { "from": "2035-01", "value": -0.02 } ] },
        "bonds": 0.01, "inflation": 0.01 } });
    let out = evaluate(
        &p,
        &json!({ "vary": [ { "group": [
            { "set": { "milestones.0.date": "2030-01", "milestones.2.date": "2059-12" } },
            { "set": { "milestones.0.date": "2031-01", "milestones.2.date": "2060-12" } } ] } ],
            "metrics": [end50()], "confirm": true }),
    );
    let r = out.result.expect("result");
    for x in &r.listed {
        let set: Vec<String> = x.settings.iter().map(|s| format!("{}={}", s.path, s.value)).collect();
        let v = engine::api::set_fields(&p, &set).expect("set");
        let own = engine::api::measure(&v, &[end50()], &library(), Some(&library())).expect("measure")[0].value;
        assert_eq!(
            x.search.figures[0].value.map(f64::to_bits),
            own.map(f64::to_bits),
            "{set:?}"
        );
    }
}

/// #422/AK2: A variant with a later end (more months) computes on its own fixed path.
#[test]
fn issue_422_ak2_fixed_paths_of_another_length_are_not_reused() {
    let p = plan(None);
    let out = evaluate(
        &p,
        &json!({ "vary": [ { "path": "milestones.2.date", "values": ["2059-12", "2063-12"] } ], "metrics": [end50()],
            "confirm": true }),
    );
    assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
    assert_eq!(out.result.unwrap().listed.len(), 2);
}

/// #422/AK2: The objective `score` computes with its parameters, not with the defaults.
#[test]
fn issue_422_ak2_score_uses_its_parameters() {
    let p = plan(Some(20));
    let value = |score: Value| {
        let out = evaluate(
            &p,
            &json!({ "vary": [ { "path": "wealth.stockShare", "values": [0.6] } ], "objective": { "score": score },
                "budget": { "paths": 20, "confirmPaths": 20 }, "confirm": true }),
        );
        assert_eq!(out.status, Status::Done, "{:?}", codes(&out));
        out.result.unwrap().ranking[0].search.objective.expect("objective")
    };
    let (a, b) = (value(json!({})), value(json!({ "goal": "keepProperty" })));
    assert_ne!(a.to_bits(), b.to_bits(), "{a} {b}");
}

/// #422/AK2: The result names the variants left out of the list only if there are any (more than 50).
#[test]
fn issue_422_ak2_omitted_variants_only_when_there_are_any() {
    let omitted = |n: usize| {
        let values: Vec<f64> = (0..n).map(|i| i as f64 / 100.0).collect();
        let out = evaluate(
            &plan(None),
            &json!({ "vary": [ { "path": "wealth.stockShare", "values": values } ], "metrics": [end50()],
                "confirm": true }),
        );
        serde_json::to_value(out.result.expect("result"))
            .unwrap()
            .get("omitted")
            .cloned()
    };
    assert_eq!(omitted(2), None);
    assert_eq!(omitted(52), Some(json!(2)));
}

/// #422/AK2: Every object of the schema of the experiment with properties is closed (`additionalProperties: false`):
/// an unknown key is always an error. The check of open objects (no message) therefore never applies; the exclusion
/// of its mutant in .cargo/mutants.toml relies on this.
#[test]
fn issue_422_ak2_every_object_of_the_schema_is_closed() {
    fn open(v: &Value, path: &str, out: &mut Vec<String>) {
        if let Some(o) = v.as_object() {
            if o.contains_key("properties") && o.get("additionalProperties") != Some(&Value::Bool(false)) {
                out.push(path.to_string());
            }
            for (k, x) in o {
                open(x, &format!("{path}/{k}"), out);
            }
        } else if let Some(a) = v.as_array() {
            for (i, x) in a.iter().enumerate() {
                open(x, &format!("{path}/{i}"), out);
            }
        }
    }
    let mut out = vec![];
    open(experiment::schema(), "", &mut out);
    assert!(out.is_empty(), "{out:?}");
}
