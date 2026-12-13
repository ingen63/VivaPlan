//! Sections from the schemas of metric, experiment and state variables (#219).

use serde_json::{json, Value};

use super::answer::{item, ExperimentForms, Item, MetricBlocks, SeriesForms};
use super::schema::{alternatives, doc, plan_schema, resolve, schema_meaning, short};

/// Values of an enumeration with their meanings (`oneOf` of single values, or `enum`).
fn enum_items(root: &Value, def: &str) -> Vec<Item> {
    let node = &root["definitions"][def];
    let mut out = vec![];
    for alt in alternatives(root, node) {
        let meaning = if alt.get("oneOf").is_some() {
            String::new()
        } else {
            short(&doc(alt))
        };
        for v in alt.get("enum").and_then(Value::as_array).into_iter().flatten() {
            let name = v.as_str().unwrap_or_default().to_string();
            // An `enum` with several values shares no meaning (the text of the type).
            let shared = alt["enum"].as_array().is_some_and(|a| a.len() > 1) || node.get("oneOf").is_none();
            out.push(item(name, if shared { String::new() } else { meaning.clone() }));
        }
    }
    out
}

/// Properties of a definition with their meanings.
fn property_items(root: &Value, def: &Value) -> Vec<Item> {
    let def = resolve(root, def);
    def.get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(k, p)| item(k.clone(), short(&schema_meaning(root, &[p]))))
        .collect()
}

pub(super) fn series_forms() -> SeriesForms {
    let root = plan_schema();
    let mut forms = vec![item("<number>", "constant value")];
    for alt in root["definitions"]["SeriesDef"]["oneOf"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let mode = alt["properties"]["mode"]["enum"][0].as_str().unwrap_or_default();
        let keys: Vec<&str> = alt["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.as_str())
            .filter(|k| *k != "mode")
            .collect();
        let text = short(&doc(alt));
        let meaning = if text.is_empty() {
            format!("keys {}", keys.join(", "))
        } else {
            format!("keys {}: {text}", keys.join(", "))
        };
        forms.push(item(mode, meaning));
    }
    forms.push(item(
        "curve",
        format!(
            "keys input, points [[x, y]…], eval (yearly|monthly): {} Only fields of type series|curve.",
            short(&doc(&root["definitions"]["StateCurve"]))
        ),
    ));
    forms.extend([
        item("rows", "timed: [{\"from\": <point in time>, \"value\": v}…]"),
        item(
            "points",
            "table, linear: {\"at\": <point in time>, \"value\": v} or {\"age\": 70, \"value\": v}",
        ),
    ]);
    let points_in_time = vec![
        item(
            "<milestone id>",
            "start, end and the plan's milestones (field milestones)",
        ),
        item("YYYY-MM", "a month"),
        item(
            "age:<years>",
            "age of the first person, in a field path: wealth.stockShare@age:70",
        ),
        item(
            "@<point in time>",
            "field path to a step of a course over time: wealth.stockShare@retire (set, vary)",
        ),
    ];
    SeriesForms { forms, points_in_time }
}

pub(super) fn state_items() -> Vec<Item> {
    enum_items(plan_schema(), "StateInput")
}

pub(super) fn metric_blocks() -> MetricBlocks {
    let root = &crate::measure::schema();
    let aggregate = root["definitions"]["Aggregate"]["oneOf"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            let kind = a["properties"]["kind"]["enum"][0].as_str().unwrap_or_default();
            let keys: Vec<&str> = a["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, _)| k.as_str())
                .filter(|k| *k != "kind")
                .collect();
            let text = short(&doc(a));
            let meaning = match (keys.is_empty(), text.is_empty()) {
                (true, _) => text,
                (false, true) => format!("keys {}", keys.join(", ")),
                (false, false) => format!("keys {}: {text}", keys.join(", ")),
            };
            item(kind, meaning)
        })
        .collect();
    MetricBlocks {
        shape: json!({ "name": "cons15", "quantity": "consumption", "real": true,
            "window": { "from": "retirement", "years": 15 }, "reduce": "annualSums",
            "condition": { "op": "gt", "value": 0 }, "aggregate": { "kind": "mean" } }),
        quantities: enum_items(root, "Quantity"),
        window: property_items(root, &root["definitions"]["Window"]),
        reduce: enum_items(root, "Reduce"),
        aggregate,
        ops: enum_items(root, "Op"),
        notes: vec![
            "Amounts are nominal (CHF of each month); real: true divides by the price index (prices of the start month).",
            "Window points: start, retirement (last pension fund payout), end, a milestone id or YYYY-MM.",
            "condition is for reduce firstWhen, share and any (default: greater than 0).",
            "Probabilities and means come with a standard error (stdError).",
        ],
    }
}

/// #445: Meaning of `feasible` (search with the margin, confirmation without; `experiment::bound_violation`).
pub const FEASIBLE: &str = "search: constraints met by budget.margin × stdError; confirm: met without margin.";

pub(super) fn experiment_forms() -> ExperimentForms {
    let root = crate::experiment::schema();
    let defaults = json!({
        "search": crate::experiment::ExperimentSearch::default(),
        "budget": crate::experiment::ExperimentBudget::default(),
    });
    ExperimentForms {
        keys: property_items(root, root),
        vary: vec![
            item(
                "{\"path\", \"values\": [..]}",
                "list of values (numbers, texts, objects)",
            ),
            item(
                "{\"path\", \"range\": [from, to, step]}",
                "grid in steps; pattern search and cma: the interval",
            ),
            item(
                "{\"path\", \"follows\": <path>, \"offset\": x}",
                "coupled: value of another path plus offset",
            ),
            item(
                "{\"simplex\": [paths..], \"total\": 1, \"step\": 0.1}",
                "weights adding up to total: grid in steps; pattern search and cma: any shares",
            ),
            item(
                "{\"group\": [{\"set\", \"vary\"}..]}",
                "alternatives not combined with each other (e.g. one per strategy)",
            ),
        ],
        objective: property_items(root, &root["definitions"]["ExperimentObjective"]),
        constraint: json!({ "metric": "ruin", "op": "le", "value": 0.02 }),
        methods: enum_items(root, "Method"),
        defaults,
        max_variants: crate::experiment::MAX_VARIANTS,
        confirm_seconds: crate::experiment::CONFIRM_SECONDS,
        feasible: FEASIBLE,
    }
}

#[cfg(test)]
mod tests;
