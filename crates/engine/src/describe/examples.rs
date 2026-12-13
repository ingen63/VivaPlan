//! Examples, performance and limits of the model (#219).

use std::path::Path;
use std::time::Instant;

use serde_json::{json, Value};

use super::answer::{Example, Performance};

/// Probability of ruin (wealth depleted before the end).
fn ruin() -> Value {
    json!({ "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } })
}

/// Mean real annual consumption in the first 15 years from retirement.
fn cons15() -> Value {
    json!({ "name": "cons15", "quantity": "consumption", "real": true, "window": { "from": "retirement", "years": 15 },
        "reduce": "annualSums", "aggregate": { "kind": "mean" } })
}

/// Three example experiments; they run on the example plan and, with its milestone ids, on most plans. Small budgets
/// (a few seconds); raise `budget.paths` and `budget.confirmPaths` for more precise values.
pub fn examples() -> Vec<Example> {
    let parametric = json!({ "returns.source": "parametric" });
    vec![
        Example {
            name: "spending",
            question: "How much can I spend with at most 5 % risk of ruin? (flows.spendingFactor is a helper field: \
                       name variants and the recommendation only in the words of the app from inAppTerms, e.g. \
                       «Untergrenze: 95 % → 81 %», never as a spending factor)",
            experiment: json!({
                "set": parametric,
                "vary": [ { "path": "flows.spendingFactor", "range": [0.8, 1.4, 0.1] } ],
                "metrics": [ ruin(), cons15() ],
                "constraints": [ { "metric": "ruin", "op": "le", "value": 0.05 } ],
                "objective": { "maximize": "cons15" },
                "budget": { "paths": 300, "confirmPaths": 1000, "top": 3 }
            }),
        },
        Example {
            name: "lumpSum",
            question: "Pension fund: pension, half or all as a lump sum? (no objective: all variants side by side)",
            experiment: json!({
                "set": parametric,
                "vary": [ { "path": "pension.pk.lumpsum", "values": [0, 0.5, 1] } ],
                "metrics": [ ruin(), cons15(),
                    { "name": "end10", "quantity": "total", "real": true, "reduce": "atEnd",
                      "aggregate": { "kind": "quantile", "q": 0.1 } } ],
                "budget": { "paths": 300 }
            }),
        },
        Example {
            name: "strategy",
            question: "Stock share before and after retirement and the withdrawal rule, ruin at most 2 %?",
            experiment: json!({
                "set": parametric,
                "vary": [
                    { "path": "wealth.stockShare@start", "values": [0.5, 0.7] },
                    { "path": "wealth.stockShare@retire", "follows": "wealth.stockShare@start", "offset": -0.2 },
                    { "group": [
                        { "set": { "withdrawal.strategy": "fixed_rate" },
                          "vary": [ { "path": "withdrawal.fixedRate.rate", "range": [0.03, 0.05, 0.01] } ] },
                        { "set": { "withdrawal.strategy": "guardrails" },
                          "vary": [ { "path": "withdrawal.guardrails.initialRate", "values": [0.04, 0.05] } ] }
                    ] }
                ],
                "metrics": [ ruin(), cons15() ],
                "constraints": [ { "metric": "ruin", "op": "le", "value": 0.02 } ],
                "objective": { "maximize": "cons15" },
                "budget": { "paths": 300, "confirmPaths": 1000, "top": 3 }
            }),
        },
    ]
}

/// Measures the microseconds per run of the plan (about half a second); `None`: the example plan.
pub fn performance(plan: Option<&Value>, base_dir: &Path, library: Option<&Path>) -> Performance {
    let example;
    let (v, which) = match plan {
        Some(p) => (p, "given"),
        None => {
            // Monte Carlo as in the examples (the example plan itself has fixed returns: one path).
            let mut e = crate::api::example_plan();
            e["returns"]["source"] = json!("parametric");
            example = e;
            (&example, "example")
        }
    };
    let t0 = Instant::now();
    let measured = crate::api::bench(v, base_dir, library);
    let measured_ms = (t0.elapsed().as_secs_f64() * 1e3).round();
    let mut out = Performance {
        plan: which,
        us_per_run: None,
        us_generate: None,
        cores: rayon::current_num_threads(),
        months: None,
        measured_ms,
        estimate: "seconds ≈ variants × paths × (usPerRun − usGenerate) / 1e6 + paths × usGenerate / 1e6, \
                   search and confirmation; evaluate shows its own estimate",
        error: None,
    };
    match measured {
        Ok(b) => {
            out.us_per_run = Some(tenth(b.us_per_run));
            out.us_generate = Some(tenth(b.us_generate));
            out.cores = b.cores;
            out.months = Some(b.months);
        }
        Err(e) => out.error = Some(e),
    }
    out
}

/// A value rounded to one decimal place.
fn tenth(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Limits of the model (analysis, section 9).
pub const LIMITS: &[&str] = &[
    "Parametric returns are drawn independently each year: rules betting on recovery after crashes (curve over \
     drawdown) cannot show an advantage there; test them with historical paths, at the risk of fitting the past.",
    "The more you vary, the larger the selection error (overfitting): the best of many variants or an own rule is \
     overestimated on its search paths. Trust the confirmed values (other paths; budget.holdout: other years).",
    "Probabilities and means carry a standard error; differences between variants are more precise than single \
     values (same paths).",
    "Amounts are nominal unless a metric says real: true.",
    "Once the liquid wealth is depleted the computation goes on below 0 (#406): a negative wealth is an uncovered \
     shortfall, the cumulated spending not financed (yearly values: shortfall, positive; digest: shortfallNominal, \
     shortfallReal of a negative end wealth), not debt. Percentiles stay ordered by the wealth.",
    "result_get view variations: short form; variation (number or name): one in full.",
    "Computing time: 10 000 variants × 10 000 paths take minutes; estimate first (performance), keep a budget.",
    "What the model does not know (care, inheritances, tax law beyond the tables) parametrization does not fix.",
    "Model calculation without guarantee. No tax or investment advice. Taxes are estimates.",
];

#[cfg(test)]
mod tests;
