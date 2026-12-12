//! #327: Section `recipes` of the catalog: experiments that show how to use the own withdrawal rule (#323), weights on
//! a simplex and the search `cma` with a test outside the sample (#326). They run on the example plan with
//! «Monte Carlo · historical» and check every best variant on the years after the split year.

use serde_json::{json, Value};

use super::answer::Example;

/// Returns for a test outside the sample: Monte Carlo · historical (the search on the years before the split year).
fn bootstrap() -> Value {
    json!({ "returns.source": "bootstrap" })
}

fn ruin() -> Value {
    json!({ "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } })
}

fn cons15() -> Value {
    json!({ "name": "cons15", "quantity": "consumption", "real": true, "window": { "from": "retirement", "years": 15 },
        "reduce": "annualSums", "aggregate": { "kind": "mean" } })
}

/// The changes of an experiment: Monte Carlo · historical plus `extra`.
fn with_bootstrap(extra: Value) -> Value {
    let mut set = bootstrap();
    if let (Some(s), Some(e)) = (set.as_object_mut(), extra.as_object()) {
        s.extend(e.clone());
    }
    set
}

/// Budget of a recipe: small (a few seconds), checked outside the sample from 1970 on.
fn budget(paths: usize) -> Value {
    json!({ "paths": paths, "confirmPaths": 1000, "top": 3, "holdout": { "splitYear": 1970 } })
}

/// The recipes.
pub fn recipes() -> Vec<Example> {
    vec![
        Example {
            name: "ownRule",
            question: "An own rule: rate × liquid wealth, at least a share of the planned spending; which rate and \
                       share keep the ruin at most 5 %? (parameters varied, checked outside the sample)",
            experiment: json!({
                "set": with_bootstrap(json!({ "withdrawal.strategy": "custom", "withdrawal.custom": {
                    "params": { "rate": 0.04, "least": 0.8 },
                    "budget": { "max": [ { "mul": ["$least", "planned"] }, { "mul": ["$rate", "liquid"] } ] } } })),
                "vary": [
                    { "path": "withdrawal.custom.params.rate", "values": [0.035, 0.04, 0.045] },
                    { "path": "withdrawal.custom.params.least", "values": [0.7, 0.8, 0.9] }
                ],
                "metrics": [ ruin(), cons15() ],
                "constraints": [ { "metric": "ruin", "op": "le", "value": 0.05 } ],
                "objective": { "maximize": "cons15" },
                "budget": budget(300)
            }),
        },
        Example {
            name: "simplexBlend",
            question: "Weights on a simplex: an own rule that blends the fixed rate, the planned spending and the \
                       remaining wealth per remaining year; which weights (sum 1) are best?",
            experiment: json!({
                "set": with_bootstrap(json!({ "withdrawal.strategy": "custom", "withdrawal.custom": {
                    "params": { "rate": 0.04, "a": 0.4, "b": 0.3, "c": 0.3 },
                    "budget": { "add": [
                        { "mul": ["$a", "$rate", "liquid"] },
                        { "mul": ["$b", "planned"] },
                        { "mul": ["$c", { "div": ["liquid", { "max": ["yearsLeft", 1] }] }] } ] } } })),
                "vary": [ { "simplex": ["withdrawal.custom.params.a", "withdrawal.custom.params.b",
                    "withdrawal.custom.params.c"], "total": 1, "step": 0.25 } ],
                "metrics": [ ruin(), cons15() ],
                "constraints": [ { "metric": "ruin", "op": "le", "value": 0.05 } ],
                "objective": { "maximize": "cons15" },
                "budget": budget(300)
            }),
        },
        Example {
            name: "cmaHoldout",
            question: "Five continuous dimensions at once (stock share before and after retirement, guardrails) with \
                       cma; the best variants checked on the years from 1970 on (holdout).",
            experiment: json!({
                "set": with_bootstrap(json!({ "withdrawal.strategy": "guardrails" })),
                "vary": [
                    { "path": "wealth.stockShare@start", "range": [0.3, 0.9, 0.05] },
                    { "path": "wealth.stockShare@retire", "range": [0.2, 0.8, 0.05] },
                    { "path": "withdrawal.guardrails.initialRate", "range": [0.03, 0.06, 0.005] },
                    { "path": "withdrawal.guardrails.upper", "range": [0.1, 0.3, 0.05] },
                    { "path": "withdrawal.guardrails.lower", "range": [0.1, 0.3, 0.05] }
                ],
                "metrics": [ ruin(), cons15() ],
                "constraints": [ { "metric": "ruin", "op": "le", "value": 0.05 } ],
                "objective": { "maximize": "cons15" },
                "search": { "method": "cma", "seed": 1, "generations": 8 },
                "budget": budget(200)
            }),
        },
    ]
}
