use super::*;

/// #311: A run without generating its path counts at least half the measured time, also if the measurement of
/// the generation under load comes out as large as the whole run; otherwise the measured difference counts.
#[test]
fn issue_311_estimate_keeps_half_the_run_time_under_load() {
    let quiet = estimate_seconds(1_000_000, 50.0, 100.0, 20.0);
    assert!((quiet - (80.0 + 0.001)).abs() < 1e-9, "{quiet}");
    for us_generate in [60.0, 100.0, 150.0] {
        let loaded = estimate_seconds(1_000_000, 0.0, 100.0, us_generate);
        assert!((loaded - 50.0).abs() < 1e-9, "{us_generate}: {loaded}");
    }
    // 19 million runs at 10 µs stay above the confirmation even with a generation measured too large.
    assert!(estimate_seconds(19_000_000, 1.0, 10.0, 12.0) >= CONFIRM_SECONDS);
}

/// Lines of code of a source file: without empty lines and comment lines.
fn code_lines(source: &str) -> usize {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

/// #401/AK1: `experiment.rs` is split into one module per section under `experiment/`; every file has at most about
/// 500 lines of code (without tests).
#[test]
fn issue_401_ak1_one_module_per_section_and_files_short() {
    let files = [
        ("experiment.rs", include_str!("../experiment.rs")),
        ("format.rs", include_str!("format.rs")),
        ("result.rs", include_str!("result.rs")),
        ("check.rs", include_str!("check.rs")),
        ("space.rs", include_str!("space.rs")),
        ("evaluate.rs", include_str!("evaluate.rs")),
    ];
    let has = |name: &str, text: &str| files.iter().any(|(n, s)| *n == name && s.contains(text));
    assert!(has("format.rs", "pub struct Experiment {"));
    assert!(has("format.rs", "pub fn schema()"));
    assert!(has("result.rs", "pub struct EvaluateOut {"));
    assert!(has("result.rs", "pub struct ExperimentResult {"));
    assert!(has("check.rs", "pub fn parse("));
    assert!(has("check.rs", "fn check_nodes("));
    assert!(has("check.rs", "fn check_vary("));
    assert!(has("space.rs", "pub(super) struct Branch {"));
    assert!(has("space.rs", "pub(super) fn expand("));
    assert!(has("experiment.rs", "pub fn evaluate("));
    assert!(!has("experiment.rs", "pub struct Experiment {"));
    for (name, source) in files {
        let lines = code_lines(source);
        assert!(lines <= 500, "{name} has {lines} lines of code");
    }
}

/// Invalid experiments: not an object, unknown field path, wrong values and keys, wrong content, a wrong value and
/// time reference, too many variants.
fn invalid_experiments() -> Vec<Value> {
    let ruin =
        json!({ "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } });
    vec![
        json!(5),
        json!({ "set": { "wealth.nothing": 1 } }),
        json!({ "varry": [], "constraints": [ { "metric": "ruin", "op": "<=", "value": 0.02 } ] }),
        json!({ "vary": "x", "budget": { "paths": -3 }, "search": { "method": "random" } }),
        json!({
            "vary": [
                { "path": "wealth.stockShar", "values": [0.5] },
                { "path": "wealth.stockShare@start", "range": [0.8, 0.4, 0.1] },
                { "path": "wealth.stockShare@retire", "follows": "wealth.cash", "offset": -0.2 },
                { "path": "wealth.stockShare", "values": [0.5], "range": [0.1, 0.2, 0.1] }
            ],
            "metrics": [ ruin ],
            "constraints": [ { "metric": "ruin15", "op": "le", "value": 0.02 } ],
            "objective": { "maximize": "ruin", "minimize": "ruin" }
        }),
        json!({
            "vary": [ { "path": "withdrawal.strategy", "values": ["fixed_rate", "sometimes"] } ],
            "metrics": [ { "name": "x", "quantity": "total", "window": { "from": "nowhere" }, "reduce": "atEnd",
                "aggregate": { "kind": "mean" } } ]
        }),
        json!({ "vary": [ { "path": "wealth.stockShare", "range": [0.0, 1.0, 0.0000001] } ] }),
    ]
}

/// #401/AK2: Check and messages of `evaluate` are unchanged by the split: every invalid experiment gives the same
/// codes and texts as before (taken from the output before the split, in the issue; the JSON schema was compared
/// there as well).
#[test]
fn issue_401_ak2_messages_of_evaluate_unchanged() {
    let expected: [&[(&str, &str)]; 7] = [
        &[
            ("experiment_value_wrong", ": 5 does not fit; expected: object"),
        ],
        &[
            ("experiment_invalid", "set: Unknown field path “wealth.nothing”"),
        ],
        &[
            ("experiment_value_wrong", "constraints[0].op: \"<=\" does not fit; expected: ge, gt, le, lt"),
            ("experiment_key_unknown", "varry: unknown key; valid: budget, confirm, constraints, metrics, objective, search, set, vary"),
        ],
        &[
            ("experiment_value_wrong", "search.method: \"random\" does not fit; expected: cma, grid, pattern"),
            ("experiment_value_wrong", "vary: \"x\" does not fit; expected: array"),
        ],
        &[
            ("experiment_invalid", "vary[0].values[0]: Unknown field path “wealth.stockShar”"),
            ("experiment_range_invalid", "vary[1].range: a range [from, to, step] needs from ≤ to and a step above 0"),
            ("experiment_follows_unknown", "vary[2].follows: “wealth.cash” is neither set nor varied in the experiment"),
            ("experiment_variation_form", "vary[3]: a variation needs a “path” with exactly one of “values”, “range” or “follows” (“offset” only with “follows”), or only a “group”"),
            ("experiment_metric_unknown", "constraints[0].metric: unknown metric “ruin15”; defined: ruin"),
            ("experiment_objective_form", "objective: the objective needs exactly one of “maximize”, “minimize”, “weighted” or “score”"),
        ],
        &[
            ("experiment_invalid", "vary[0].values[1]: “withdrawal.strategy”: \"sometimes\" does not fit, expected \"custom\", \"endowment\", \"fixed_rate\", \"guardrails\", \"standard\", \"three_buckets\", \"vpw\""),
            ("metric_invalid", "Metric x: Unknown time reference “nowhere”"),
        ],
        &[
            ("experiment_values_empty", "metrics: the list is empty"),
            ("experiment_too_many_variants", "The experiment has 10'000'001 variants; at most 10'000 are possible."),
        ],
    ];
    let plan = crate::api::example_plan();
    let cases = invalid_experiments();
    assert_eq!(cases.len(), expected.len());
    for (case, want) in cases.iter().zip(expected) {
        let out = evaluate(&plan, case, Path::new("."), None);
        assert_eq!(out.status, Status::Invalid, "{case}");
        let got: Vec<(&str, &str)> = out.errors.iter().map(|m| (m.code(), m.text())).collect();
        assert_eq!(got, want, "{case}");
    }
}

/// #423/AK3: Values, last value and count of a range at the limits: noise of the binary fractions removed, equal
/// bounds give one value, a count above u64 saturates instead of overflowing.
#[test]
fn issue_423_ak3_range_values_and_count_at_the_limits() {
    let range = |r: [f64; 3]| -> Vec<Variation> {
        serde_json::from_value(serde_json::json!([ { "path": "wealth.stockShare", "range": r } ])).unwrap()
    };
    assert_eq!(space::steps([0.1, 0.3, 0.1]), [0.1, 0.2, 0.3]);
    assert_eq!(space::last_step([0.1, 0.3, 0.1]), 0.3);
    assert_eq!(space::count(&range([0.1, 0.3, 0.1])), 3);
    assert_eq!(space::steps([0.0, 1.0, 1.0]), [0.0, 1.0]);
    assert_eq!(space::steps([0.0, 0.0, 1.0]), [0.0]);
    assert_eq!(space::last_step([0.0, 1.0, 0.25]), 1.0);
    assert_eq!(space::count(&range([0.0, 1e30, 1.0])), u128::from(u64::MAX));
    assert_eq!(space::count(&range([0.0, 1.0, 0.0])), 1);
}

/// #434/AK1, #434/AK3: The margin of a probability stays within 0..1; a value at the edge of the range that meets the
/// limit is feasible, `lt 0` and `gt 1` stay strict.
#[test]
fn issue_434_ak1_ak3_margin_of_a_probability_stays_in_range() {
    // One path, limit 0.05, margin 2 standard errors: sqrt(0.05 * 0.95) * 2 = 0.436.
    let m = 2.0 * (0.05f64 * 0.95).sqrt();
    for op in [Op::Le, Op::Lt] {
        assert_eq!(bound_violation(op, 0.0, 0.05, m, true), 0.0, "{op:?}");
        assert!(bound_violation(op, 0.01, 0.05, m, true) > 0.0, "{op:?}");
    }
    for op in [Op::Ge, Op::Gt] {
        assert_eq!(bound_violation(op, 1.0, 0.95, m, true), 0.0, "{op:?}");
        assert!(bound_violation(op, 0.99, 0.95, m, true) > 0.0, "{op:?}");
    }
    // Strict at the limit itself (the standard error at 0 and 1 is 0).
    // The violation is above the threshold of 1e-12 below which a variant counts as feasible.
    assert!(bound_violation(Op::Lt, 0.0, 0.0, 0.0, true) > 1e-12);
    assert!(bound_violation(Op::Gt, 1.0, 1.0, 0.0, true) > 1e-12);
    assert_eq!(bound_violation(Op::Le, 0.0, 0.0, 0.0, true), 0.0);
    assert_eq!(bound_violation(Op::Ge, 1.0, 1.0, 0.0, true), 0.0);
    // A limit outside the range stays as entered.
    assert_eq!(bound_violation(Op::Le, 0.0, -0.1, 0.0, true), 0.1);
    assert_eq!(bound_violation(Op::Ge, 1.0, 1.5, 0.0, true), 0.5);
}

/// #434/AK2: Where the margin fits into the range it works as before, and other metrics are not limited to 0..1.
#[test]
fn issue_434_ak2_margin_inside_the_range_unchanged() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-12;
    // Probability: 0.04 is below the limit 0.05 but above 0.05 - 0.02.
    assert!(close(bound_violation(Op::Le, 0.04, 0.05, 0.02, true), 0.01));
    assert!(close(bound_violation(Op::Lt, 0.04, 0.05, 0.02, true), 0.01));
    assert!(close(bound_violation(Op::Ge, 0.96, 0.95, 0.02, true), 0.01));
    assert!(close(bound_violation(Op::Gt, 0.96, 0.95, 0.02, true), 0.01));
    assert_eq!(bound_violation(Op::Le, 0.03, 0.05, 0.02, true), 0.0);
    // Strict at the bound with the margin.
    assert_eq!(bound_violation(Op::Lt, 0.25, 0.5, 0.25, true), STRICT_VIOLATION);
    assert_eq!(bound_violation(Op::Gt, 0.75, 0.5, 0.25, true), STRICT_VIOLATION);
    // Other metrics (amounts): the bound may be negative or above 1.
    assert_eq!(bound_violation(Op::Le, 0.0, 0.5, 2.0, false), 1.5);
    assert_eq!(bound_violation(Op::Ge, 1.0, 0.5, 2.0, false), 1.5);
    assert_eq!(bound_violation(Op::Lt, -1.5, 0.5, 2.0, false), STRICT_VIOLATION);
}
