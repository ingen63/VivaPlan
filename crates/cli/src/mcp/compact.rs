//! #449: Compact answers of the MCP server: the year rows in columns (names once, values as lists) and computed
//! numbers rounded by the unit of their field. Only the answers of the MCP server: engine, command line and app keep
//! their numbers (AK4).

use serde_json::{json, Map, Value};

/// #449/AK1: Fields of a row as flat columns: a nested object (`flows`) becomes columns with a dot (`flows.ahv`).
fn flatten(prefix: &str, row: &Value, out: &mut Vec<(String, Value)>) {
    match row {
        Value::Object(o) => {
            for (k, v) in o {
                let name = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten(&name, v, out);
            }
        }
        v => out.push((prefix.to_string(), v.clone())),
    }
}

/// #449/AK1: Rows of objects in the column format: `columns` names every field once (`year` first, then in the order
/// of their first appearance), `rows` holds the values of each row in the same order, `null` for a missing field.
pub(crate) fn columns(rows: &[Value]) -> Value {
    let flat: Vec<Map<String, Value>> = rows
        .iter()
        .map(|r| {
            let mut fields = Vec::new();
            flatten("", r, &mut fields);
            fields.into_iter().collect()
        })
        .collect();
    let mut names: Vec<String> = Vec::new();
    if flat.iter().any(|r| r.contains_key("year")) {
        names.push("year".into());
    }
    for r in &flat {
        for k in r.keys() {
            if !names.contains(k) {
                names.push(k.clone());
            }
        }
    }
    let values: Vec<Value> = flat
        .iter()
        .map(|r| Value::Array(names.iter().map(|n| r.get(n).cloned().unwrap_or(Value::Null)).collect()))
        .collect();
    json!({ "columns": names, "rows": values })
}

/// #449/AK3: Rounding of a computed number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Unit {
    /// Currency: whole units.
    Money,
    /// Shares, rates, standard errors and other small numbers: 4 significant digits, below 1e-9 in size 0.
    Share,
    /// Times in milliseconds: whole ms.
    Millis,
    /// Times in seconds: whole ms.
    Seconds,
}

/// Fields that hold inputs of the plan or of the experiment: not rounded (AK3).
const INPUTS: &[&str] = &["set", "settings", "changes", "commonChanges", "inAppTerms", "defaults"];

/// Numbers that are not amounts: shares, rates, the age, the computing time per run.
const SHARES: &[&str] = &[
    "inflation",
    "stdError",
    "usPerRun",
    "age",
    "q",
    "margin",
    "objectiveWeight",
];

/// The unit of a field by its name; a number of another field is an amount (AK3).
pub(crate) fn unit_of(key: &str) -> Unit {
    let last = key.rsplit('.').next().unwrap_or(key);
    if last.ends_with("Ms") {
        Unit::Millis
    } else if last == "seconds" {
        Unit::Seconds
    } else if last == "rate"
        || last.ends_with("Rate")
        || last.to_lowercase().contains("share")
        || SHARES.contains(&last)
    {
        Unit::Share
    } else {
        Unit::Money
    }
}

/// #449/AK3: The number rounded to its unit; whole numbers as integers.
pub(crate) fn rounded(x: f64, unit: Unit) -> Value {
    let whole = |x: f64| json!(x.round() as i64);
    match unit {
        Unit::Money | Unit::Millis => whole(x),
        Unit::Seconds => json!((x * 1000.0).round() / 1000.0),
        Unit::Share if x.abs() < 1e-9 => json!(0),
        Unit::Share => {
            // Four significant digits in the shortest text (0.05123, not 0.051230000000000005).
            let r: f64 = format!("{x:.3e}").parse().unwrap_or(x);
            if r.fract() == 0.0 && r.abs() < 9e15 {
                whole(r)
            } else {
                json!(r)
            }
        }
    }
}

/// The unit of the value of a metric of an experiment: amounts unless the metric counts, measures a share or a
/// probability, an age or an index.
fn metric_unit(m: &Value) -> Unit {
    const NOT_MONEY: &[&str] = &[
        "age",
        "priceIndex",
        "stockIndex",
        "bondIndex",
        "depleted",
        "atFloor",
        "emergencySales",
        "lumpSums",
        "affordabilitySales",
        "unaffordableRenewals",
    ];
    let kind = m["aggregate"]["kind"].as_str().unwrap_or_default();
    let reduce = m["reduce"].as_str().unwrap_or_default();
    let quantity = m["quantity"].as_str().unwrap_or_default();
    if ["probability", "count"].contains(&kind)
        || ["firstWhen", "share", "any", "volatility", "shareOfStartLiquid"].contains(&reduce)
        || NOT_MONEY.contains(&quantity)
    {
        Unit::Share
    } else {
        Unit::Money
    }
}

/// The units of the metrics of an experiment by name (`#1`, … without a name) and of `objective`.
pub(crate) fn metric_units(experiment: &Value) -> Map<String, Value> {
    let mut units = Map::new();
    for (i, m) in experiment["metrics"].as_array().into_iter().flatten().enumerate() {
        let name = m["name"].as_str().map_or_else(|| format!("#{}", i + 1), str::to_string);
        units.insert(name, json!(metric_unit(m) == Unit::Money));
    }
    let objective = &experiment["objective"];
    let goal = ["maximize", "minimize"].iter().find_map(|k| objective[*k].as_str());
    if let Some(money) = goal.and_then(|g| units.get(g)).cloned() {
        units.insert("objective".into(), money);
    }
    units
}

/// #449/AK3: Rounds every computed number of an answer by the unit of its field; inputs (`INPUTS`, the experiment
/// as given) stay as they are. `metrics`: units of the metrics of an experiment ([`metric_units`]), for `figures` and
/// `objective`.
pub(crate) fn round(v: &mut Value, metrics: &Map<String, Value>) {
    round_at(v, "", metrics);
}

fn metric(metrics: &Map<String, Value>, name: &str) -> Unit {
    match metrics.get(name).and_then(Value::as_bool) {
        Some(true) => Unit::Money,
        _ => Unit::Share,
    }
}

fn round_at(v: &mut Value, key: &str, metrics: &Map<String, Value>) {
    match v {
        Value::Number(n) if n.is_f64() => {
            *v = rounded(n.as_f64().unwrap_or_default(), unit_of(key));
        }
        Value::Array(a) => a.iter_mut().for_each(|x| round_at(x, key, metrics)),
        Value::Object(o) => {
            let names = o.get("columns").and_then(Value::as_array).cloned();
            if let Some(names) = &names {
                for row in o.get_mut("rows").and_then(Value::as_array_mut).into_iter().flatten() {
                    for (x, n) in row.as_array_mut().into_iter().flatten().zip(names) {
                        round_at(x, n.as_str().unwrap_or_default(), metrics);
                    }
                }
            }
            // A key figure of a variant of an experiment: in the unit of its metric.
            let figure = o
                .get("name")
                .and_then(Value::as_str)
                .filter(|_| !metrics.is_empty())
                .map(|n| metric(metrics, n));
            for (k, x) in o.iter_mut() {
                let echo = k == "experiment" && x.get("vary").is_some();
                if INPUTS.contains(&k.as_str()) || echo || k == "rows" && names.is_some() {
                    continue;
                }
                match (k.as_str(), figure, x.as_f64()) {
                    ("value", Some(unit), Some(f)) if x.is_f64() => *x = rounded(f, unit),
                    ("objective", _, Some(f)) if x.is_f64() => *x = rounded(f, metric(metrics, "objective")),
                    _ => round_at(x, k, metrics),
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
