//! #326: Optimization over many dimensions: weights on a simplex, the search `cma`, the test outside the sample and
//! the budget of runs. Fictitious plans only (the example plan).

use std::path::{Path, PathBuf};

use engine::experiment::{self, EvaluateOut, ExperimentResult, Ranked, Status};
use serde_json::{json, Value};

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn evaluate(plan: &Value, exp: &Value) -> EvaluateOut {
    experiment::evaluate(plan, exp, &library(), Some(&library()))
}

fn done(plan: &Value, exp: &Value) -> ExperimentResult {
    let out = evaluate(plan, exp);
    assert_eq!(out.status, Status::Done, "{:?}", out.errors);
    out.result.expect("result")
}

fn codes(out: &EvaluateOut) -> Vec<&'static str> {
    out.errors.iter().map(|m| m.code()).collect()
}

fn number(r: &Ranked, path: &str) -> f64 {
    r.settings
        .iter()
        .find(|s| s.path == path)
        .and_then(|s| s.value.as_f64())
        .expect(path)
}

/// The example plan with returns from `source` and the fixed rate.
fn plan(source: &str) -> Value {
    let mut p = engine::api::example_plan();
    p["returns"]["source"] = json!(source);
    p["withdrawal"]["strategy"] = json!("fixed_rate");
    p
}

/// Test plan of the pattern search (`calm` in the tests of the optimization): cash only, returns, inflation and taxes
/// 0, with the fixed rate.
fn calm() -> Value {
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

fn end50() -> Value {
    json!({ "name": "end50", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "quantile", "q": 0.5 } })
}

const WEIGHTS: [&str; 3] = [
    "wealth.stockShare",
    "withdrawal.endowment.smoothing",
    "withdrawal.guardrails.adjust",
];

// ---------------------------------------------------------------------------------------------
// AK1: simplex
// ---------------------------------------------------------------------------------------------

/// #326/AK1: Three weights with step 0.1 give 66 variants of the grid, all with the sum 1.
#[test]
fn issue_326_ak1_simplex_grid_has_66_variants_with_sum_1() {
    let exp = json!({
        "vary": [ { "simplex": WEIGHTS, "total": 1, "step": 0.1 } ],
        "metrics": [ end50() ],
        "budget": { "paths": 1 },
        "confirm": true
    });
    let r = done(&plan("fixed"), &exp);
    assert_eq!((r.variants, r.listed.len() + r.omitted), (66, 66));
    let mut seen = std::collections::BTreeSet::new();
    for v in &r.listed {
        let w: Vec<f64> = WEIGHTS.iter().map(|p| number(v, p)).collect();
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{w:?}");
        assert!(w.iter().all(|x| (x * 10.0 - (x * 10.0).round()).abs() < 1e-9), "{w:?}");
        seen.insert(format!("{w:?}"));
    }
    assert_eq!(seen.len(), r.listed.len());
}

/// #326/AK1: The searches stay on the simplex: every variant of `cma` and of the pattern search has the sum `total`.
// slow: two searches on the fixed path
#[test]
fn issue_326_ak1_searches_stay_on_the_simplex() {
    for method in ["cma", "pattern"] {
        let exp = json!({
            "vary": [ { "simplex": ["wealth.stockShare", "withdrawal.endowment.smoothing"], "total": 0.8 } ],
            "metrics": [ end50() ],
            "objective": { "maximize": "end50" },
            "search": { "method": method, "samples": 2, "generations": 5 },
            "budget": { "paths": 1, "confirmPaths": 1, "top": 1 },
            "confirm": true
        });
        let r = done(&plan("fixed"), &exp);
        let best = &r.ranking[0];
        let sum = number(best, "wealth.stockShare") + number(best, "withdrawal.endowment.smoothing");
        assert!((sum - 0.8).abs() < 1e-9, "{method}: {sum}");
    }
}

/// #326/AK1: A simplex without paths, with a total of 0, with a step that does not divide the total or in the grid
/// without a step is refused with its path.
#[test]
fn issue_326_ak1_invalid_simplex() {
    let p = plan("fixed");
    for (simplex, search) in [
        (json!({ "simplex": [], "step": 0.1 }), "grid"),
        (json!({ "simplex": WEIGHTS, "total": 0, "step": 0.1 }), "grid"),
        (json!({ "simplex": WEIGHTS, "step": 0.3 }), "grid"),
        (json!({ "simplex": WEIGHTS }), "grid"),
        (json!({ "simplex": WEIGHTS, "step": -0.1 }), "grid"),
        (json!({ "simplex": WEIGHTS, "step": 2 }), "grid"),
        (json!({ "simplex": WEIGHTS, "path": "wealth.stockShare" }), "cma"),
        (
            json!({ "path": "wealth.stockShare", "values": [0.5], "total": 1 }),
            "grid",
        ),
    ] {
        let exp = json!({ "vary": [simplex], "metrics": [end50()], "objective": { "maximize": "end50" },
            "search": { "method": search } });
        let out = evaluate(&p, &exp);
        assert_eq!(codes(&out), ["experiment_simplex_form"], "{simplex}");
        assert!(out.errors[0].text().starts_with("vary[0]:"), "{}", out.errors[0].text());
    }
}

/// #326/AK1: A step as large as the total gives the corners; a tiny step that divides the total up to rounding is a
/// valid step, the grid is then too large.
#[test]
fn issue_326_ak1_simplex_step_edges() {
    let p = plan("fixed");
    let exp = |step: f64| {
        json!({ "vary": [ { "simplex": WEIGHTS, "step": step } ], "metrics": [end50()],
            "objective": { "maximize": "end50" }, "budget": { "paths": 1, "top": 5 } })
    };
    assert_eq!(done(&p, &exp(1.0)).ranking.len(), 3);
    assert_eq!(codes(&evaluate(&p, &exp(1e-5))), ["experiment_too_many_variants"]);
}

// ---------------------------------------------------------------------------------------------
// AK2, AK3: cma
// ---------------------------------------------------------------------------------------------

/// #326/AK2: `cma` computes lists and groups as an outer loop (one search per combination), with the same seed the
/// same result; it needs an objective and takes at most 30 continuous dimensions.
// slow: four searches on the fixed path
#[test]
fn issue_326_ak2_cma_per_combination_and_same_seed() {
    let p = plan("fixed");
    let exp = |seed: u64| {
        json!({
            "vary": [
                { "path": "wealth.stockShare", "values": [0.3, 0.7] },
                { "path": "withdrawal.fixedRate.rate", "range": [0.02, 0.08, 0.001] }
            ],
            "metrics": [ end50() ],
            "objective": { "score": {} },
            "search": { "method": "cma", "seed": seed, "generations": 8 },
            "budget": { "paths": 1, "confirmPaths": 1, "top": 2 },
            "confirm": true
        })
    };
    let a = done(&p, &exp(5));
    assert_eq!(a.ranking.len(), 2);
    let mut shares: Vec<f64> = a.ranking.iter().map(|r| number(r, "wealth.stockShare")).collect();
    shares.sort_by(f64::total_cmp);
    assert_eq!(shares, [0.3, 0.7]);
    // Starting point and 8 generations of 4 per combination.
    assert_eq!(a.variants, 2 * (1 + 4 * 8));
    let b = done(&p, &exp(5));
    let json = |r: &ExperimentResult| serde_json::to_value(&r.ranking).unwrap();
    assert_eq!(json(&a), json(&b));
    for r in &a.ranking {
        assert!((0.02..=0.08).contains(&number(r, "withdrawal.fixedRate.rate")));
    }

    let mut no_objective = exp(5);
    no_objective.as_object_mut().unwrap().remove("objective");
    assert_eq!(codes(&evaluate(&p, &no_objective)), ["experiment_cma_objective"]);
    let many: Vec<Value> = (0..31)
        .map(|_| json!({ "path": "withdrawal.fixedRate.rate", "range": [0.02, 0.08, 0.01] }))
        .collect();
    let mut wide = exp(5);
    wide["vary"] = json!(many);
    assert_eq!(codes(&evaluate(&p, &wide)), ["experiment_cma_dimensions"]);
}

/// #326/AK3: On a test plan `cma` finds the best withdrawal rate of the fixed rate up to one step of a fine grid
/// (as the test of the pattern search, `search_finds_the_optimum`).
// slow: a fine grid of 121 rates and a search on the fixed path
#[test]
fn issue_326_ak3_cma_finds_the_optimum_of_the_fixed_rate() {
    let p = calm();
    let exp = |method: &str| {
        json!({
            "vary": [ { "path": "withdrawal.fixedRate.rate", "range": [0.02, 0.08, 0.0005] } ],
            "objective": { "score": {} },
            "search": { "method": method, "seed": 1 },
            "budget": { "paths": 1, "confirmPaths": 1, "top": 1 },
            "confirm": true
        })
    };
    let grid = done(&p, &exp("grid"));
    assert_eq!(grid.variants, 121);
    let cma = done(&p, &exp("cma"));
    let (best, found) = (&grid.ranking[0], &cma.ranking[0]);
    let (rate, grid_rate) = (
        number(found, "withdrawal.fixedRate.rate"),
        number(best, "withdrawal.fixedRate.rate"),
    );
    assert!(
        (rate - grid_rate).abs() <= 0.0005 + 1e-9,
        "cma {rate}, grid {grid_rate}"
    );
    let (f, g) = (found.search.objective.unwrap(), best.search.objective.unwrap());
    assert!(f >= g - 1.0, "{f} < {g}");
}

/// #326/AK2: `cma` starts at the value of the plan, scaled into the range and back: the smoothing of the endowment
/// changes nothing for the fixed rate, so the starting point stays the best variant.
#[test]
fn issue_326_ak2_cma_starts_at_the_value_of_the_plan() {
    let mut p = calm();
    p["withdrawal"]["endowment"]["smoothing"] = json!(0.35);
    let exp = json!({
        "vary": [ { "path": "withdrawal.endowment.smoothing", "range": [0.2, 0.8, 0.1] } ],
        "metrics": [ end50() ],
        "objective": { "maximize": "end50" },
        "search": { "method": "cma", "generations": 3 },
        "budget": { "paths": 1, "top": 1 }
    });
    let r = done(&p, &exp);
    let smoothing = number(&r.ranking[0], "withdrawal.endowment.smoothing");
    assert!((smoothing - 0.35).abs() < 1e-12, "{smoothing}");
    // A range of width 0 keeps its single value.
    let mut exp = exp;
    exp["vary"][0]["range"] = json!([0.4, 0.4, 0.1]);
    assert_eq!(
        number(&done(&p, &exp).ranking[0], "withdrawal.endowment.smoothing"),
        0.4
    );
}

// ---------------------------------------------------------------------------------------------
// AK4: test outside the sample
// ---------------------------------------------------------------------------------------------

fn holdout_exp(split: i32) -> Value {
    json!({
        "vary": [ { "path": "withdrawal.fixedRate.rate", "values": [0.03, 0.05] } ],
        "metrics": [ end50() ],
        "objective": { "maximize": "end50" },
        "budget": { "paths": 50, "confirmPaths": 50, "top": 2, "holdout": { "splitYear": split } },
        "confirm": true
    })
}

/// #326/AK4: All historical start dates: the search takes the start years before the split year, the confirmation
/// those from then on; each variant names both values.
// slow: two variants on all start dates of the series
#[test]
fn issue_326_ak4_holdout_on_rolling_start_dates() {
    let p = plan("rolling");
    let all = done(
        &p,
        &json!({ "metrics": [end50()], "budget": { "paths": 1 }, "confirm": true }),
    );
    let r = done(&p, &holdout_exp(1960));
    assert_eq!(r.paths.holdout, Some(1960));
    assert!(r.paths.independent);
    assert_eq!(r.paths.search, 60, "start years 1900 to 1959 of the series");
    assert_eq!(r.paths.search + r.paths.confirm, all.paths.search);
    for v in &r.ranking {
        let c = v.confirm.as_ref().expect("confirmation");
        assert!(v.search.figures[0].value.is_some() && c.figures[0].value.is_some());
        assert_ne!(v.search.figures[0].value, c.figures[0].value);
    }
    assert!(r.hints.iter().all(|h| h.code() != "experiment_confirm_same_paths"));
    // Historical from a start date: all start dates as well.
    let h = done(&plan("historical"), &holdout_exp(1960));
    assert_eq!((h.paths.search, h.paths.confirm), (r.paths.search, r.paths.confirm));
}

/// #326/AK4: Monte Carlo · historical draws the search from the years before the split year and the confirmation
/// from the years after it: other values than without the split.
// slow: Monte Carlo paths of three experiments
#[test]
fn issue_326_ak4_holdout_with_bootstrap() {
    let p = plan("bootstrap");
    let r = done(&p, &holdout_exp(1960));
    let mut plain = holdout_exp(1960);
    plain["budget"].as_object_mut().unwrap().remove("holdout");
    let without = done(&p, &plain);
    assert_eq!((r.paths.search, r.paths.confirm, r.paths.holdout), (50, 50, Some(1960)));
    let values = |r: &ExperimentResult| -> Vec<(f64, f64)> {
        let mut v: Vec<(f64, f64)> = r
            .ranking
            .iter()
            .map(|x| {
                (
                    number(x, "withdrawal.fixedRate.rate"),
                    x.search.figures[0].value.unwrap(),
                )
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };
    assert_ne!(values(&r), values(&without));
    // Another split year gives other search paths.
    assert_ne!(values(&r), values(&done(&p, &holdout_exp(1980))));
}

/// #326/AK4: Every variant draws the search from the years before the split year and the confirmation from those
/// after it, whether it takes the paths of the stage or, with other inputs of the returns, its own: the fixed returns
/// do not count for Monte Carlo · historical, so both variants give the same values.
// slow: Monte Carlo paths of two variants, one with its own paths
#[test]
fn issue_326_ak4_holdout_sides_of_own_paths() {
    let p = plan("bootstrap");
    let mut exp = holdout_exp(1960);
    exp["vary"] = json!([ { "path": "returns.fixed.stocks", "values": [0.05, 0.06] } ]);
    let r = done(&p, &exp);
    assert_eq!(r.ranking.len(), 2);
    let figures = |i: usize| {
        let v = &r.ranking[i];
        (
            v.search.figures[0].value,
            v.confirm.as_ref().expect("confirmation").figures[0].value,
        )
    };
    assert_eq!(figures(0), figures(1));
    assert_ne!(figures(0).0, figures(0).1);
}

/// #326/AK4: Without returns from a series or without paths on one side the experiment is refused.
#[test]
fn issue_326_ak4_holdout_needs_a_series_and_paths_on_both_sides() {
    assert_eq!(
        codes(&evaluate(&plan("fixed"), &holdout_exp(1960))),
        ["experiment_holdout_source"]
    );
    assert_eq!(
        codes(&evaluate(&plan("parametric"), &holdout_exp(1960))),
        ["experiment_holdout_source"]
    );
    let out = evaluate(&plan("rolling"), &holdout_exp(2015));
    assert_eq!(codes(&out), ["experiment_holdout_empty"]);
    assert!(out.errors[0].text().contains("2015"), "{}", out.errors[0].text());
    assert_eq!(
        codes(&evaluate(&plan("bootstrap"), &holdout_exp(1800))),
        ["experiment_holdout_empty"]
    );
}

// ---------------------------------------------------------------------------------------------
// AK5: estimate and budget of runs
// ---------------------------------------------------------------------------------------------

/// #326/AK5: The estimate counts the starting point and the generations of `cma`; from 60 s it needs a confirmation.
// slow: measures the run time on the plan to estimate about 4 million runs
#[test]
fn issue_326_ak5_cma_estimate_needs_confirmation() {
    let mut p = plan("parametric");
    p["returns"]["parametric"]["paths"] = json!(100);
    let exp = json!({
        "vary": [ { "path": "withdrawal.fixedRate.rate", "range": [0.02, 0.08, 0.001] } ],
        "metrics": [ end50() ],
        "objective": { "maximize": "end50" },
        "search": { "method": "cma", "generations": 100 },
        "budget": { "paths": 10000, "confirmPaths": 10000, "top": 1 }
    });
    let out = evaluate(&p, &exp);
    assert_eq!(out.status, Status::NeedsConfirmation, "{:?}", out.errors);
    let e = out.estimate.expect("estimate");
    assert_eq!(e.variants, 1 + 4 * 100);
    assert_eq!(e.runs, 401 * 10_000 + 10_000);
    assert!(e.seconds.unwrap() >= experiment::CONFIRM_SECONDS, "{e:?}");
}

/// #326/AK5: `budget.maxRuns` limits the runs: `cma` takes fewer generations, the grid is refused with the limit.
#[test]
fn issue_326_ak5_max_runs_limits_the_runs() {
    let p = plan("fixed");
    let exp = json!({
        "vary": [ { "path": "withdrawal.fixedRate.rate", "range": [0.02, 0.08, 0.001] } ],
        "objective": { "score": {} },
        "search": { "method": "cma", "generations": 40 },
        "budget": { "paths": 1, "confirmPaths": 1, "top": 1, "maxRuns": 32 },
        "confirm": true
    });
    let out = evaluate(&p, &exp);
    assert_eq!(out.status, Status::Done, "{:?}", out.errors);
    let e = out.estimate.unwrap();
    // 1 confirmation and 1 + 4 · 7 = 29 evaluations fit into 32 runs, 8 generations not.
    assert_eq!((e.variants, e.runs), (29, 30));
    assert!(out.result.unwrap().variants <= 29);
    let mut grid = exp.clone();
    grid["search"] = json!({ "method": "grid" });
    let out = evaluate(&p, &grid);
    assert_eq!(codes(&out), ["experiment_too_many_runs"]);
    assert!(out.errors[0].text().contains("at most 32"), "{}", out.errors[0].text());
    let mut zero = exp.clone();
    zero["budget"]["maxRuns"] = json!(0);
    assert_eq!(codes(&evaluate(&p, &zero)), ["experiment_budget_invalid"]);
}

// ---------------------------------------------------------------------------------------------
// #327/AK3: hints on the next step in the answer
// ---------------------------------------------------------------------------------------------

/// #327/AK3: The answer of `evaluate` carries `next`, also when the grid is too large and nothing is computed; as
/// JSON under the key `next`.
#[test]
fn issue_327_ak3_answer_carries_next() {
    let p = engine::api::example_plan();
    let ranges: Vec<Value> = [
        "wealth.stockShare@start",
        "wealth.stockShare@retire",
        "withdrawal.fixedRate.rate",
    ]
    .iter()
    .map(|x| json!({ "path": x, "range": [0.0, 0.5, 0.01] }))
    .collect();
    let out = evaluate(&p, &json!({ "vary": ranges, "metrics": [end50()] }));
    assert_eq!(out.status, Status::Invalid);
    let next: Vec<&str> = out.next.iter().map(|m| m.code()).collect();
    assert_eq!(next, ["experiment_next_search"]);
    let v = serde_json::to_value(&out).unwrap();
    assert_eq!(v["next"][0]["code"], "experiment_next_search", "{v}");
}

/// #450/AK1, AK2: A simplex needs a total above 0, also without a step (search cma).
#[test]
fn issue_450_ak1_simplex_with_total_zero_without_step() {
    let exp = json!({ "vary": [ { "simplex": WEIGHTS, "total": 0 } ], "metrics": [end50()],
        "objective": { "maximize": "end50" }, "search": { "method": "cma" } });
    assert_eq!(codes(&evaluate(&plan("fixed"), &exp)), ["experiment_simplex_form"]);
}
