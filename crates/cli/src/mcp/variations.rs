//! #438: View `variations` of `result_get`: a short form per combination of the variations (name, key figures), one
//! combination in full with the argument `variation` (number from 1 or name).

use serde_json::{json, Map, Value};

/// Most names a wrong choice lists (the rest as a count).
const NAMES_IN_ERROR: usize = 30;

/// Name of a combination: `param=value` per varied field, separated by `, ` (`wealth.stockShare=0.5`).
pub(crate) fn name(params: &[Value], values: &[Value]) -> String {
    params
        .iter()
        .zip(values)
        .map(|(p, v)| {
            let v = v.as_str().map_or_else(|| v.to_string(), str::to_string);
            format!("{}={v}", p.as_str().unwrap_or("?"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// #438/AK3: A combination with a single run has one end wealth instead of identical percentiles: `endWealth` and
/// `endWealthReal` replace p5, p50, p95 and p50Real, `run` the lists of the percentiles (full form).
fn single_run(o: &mut Map<String, Value>) {
    if o.get("runs").and_then(Value::as_u64) != Some(1) {
        return;
    }
    let end = o.remove("p50").unwrap_or(Value::Null);
    let end_real = o.remove("p50Real").unwrap_or(Value::Null);
    for k in ["p5", "p95"] {
        o.remove(k);
    }
    o.insert("endWealth".into(), end);
    o.insert("endWealthReal".into(), end_real);
    let first = o
        .remove("percentiles")
        .and_then(|p| p.get(0).cloned())
        .unwrap_or(Value::Null);
    o.remove("percentilesReal");
    if let Value::Object(mut run) = first {
        for k in ["percent", "label", "index", "endTotal", "endTotalReal"] {
            run.remove(k);
        }
        o.insert("run".into(), Value::Object(run));
    }
}

/// Key figures of a combination without the lists of the percentiles (#438/AK2).
fn short(number: usize, name: String, r: &Value) -> Value {
    let mut o = Map::new();
    o.insert("variation".into(), json!(number));
    o.insert("name".into(), json!(name));
    for k in [
        "runs",
        "successRate",
        "p5",
        "p50",
        "p95",
        "p50Real",
        "atRetirement",
        "earliestDepletion",
    ] {
        o.insert(k.into(), r[k].clone());
    }
    if !r["error"].is_null() {
        o.insert("error".into(), r["error"].clone());
    }
    single_run(&mut o);
    Value::Object(o)
}

/// The combination with its number and name in full (#438/AK1).
fn full(number: usize, name: String, r: &Value) -> Value {
    let mut o = Map::new();
    o.insert("variation".into(), json!(number));
    o.insert("name".into(), json!(name));
    for (k, v) in r.as_object().into_iter().flatten() {
        o.insert(k.clone(), v.clone());
    }
    single_run(&mut o);
    Value::Object(o)
}

/// Index of the chosen combination: a number from 1 (also as text) or a name (#438/AK5: else an error with the names).
fn chosen(pick: &Value, names: &[String]) -> Result<usize, String> {
    let number = pick
        .as_u64()
        .or_else(|| pick.as_str().and_then(|s| s.trim().parse().ok()));
    let found = match number {
        Some(n) => (1..=names.len() as u64).contains(&n).then(|| n as usize - 1),
        None => pick.as_str().and_then(|s| names.iter().position(|n| n == s.trim())),
    };
    found.ok_or_else(|| {
        let mut list: Vec<String> = names
            .iter()
            .take(NAMES_IN_ERROR)
            .enumerate()
            .map(|(i, n)| format!("{} {n}", i + 1))
            .collect();
        if names.len() > NAMES_IN_ERROR {
            list.push(format!("… ({} in all)", names.len()));
        }
        format!(
            "No variation {pick}; variation takes a number from 1 to {} or a name: {}",
            names.len(),
            list.join("; ")
        )
    })
}

/// View `variations`: without `pick` the short form of every combination, with it the chosen combination in full.
pub(crate) fn view(scenarios: &Value, pick: Option<&Value>, out: &mut Map<String, Value>) -> Result<(), String> {
    if scenarios.is_null() {
        return Err("The result has no variations".into());
    }
    let params = scenarios["params"].as_array().cloned().unwrap_or_default();
    let results = scenarios["results"].as_array().cloned().unwrap_or_default();
    let names: Vec<String> = results
        .iter()
        .map(|r| name(&params, r["values"].as_array().map_or(&[], Vec::as_slice)))
        .collect();
    out.insert("params".into(), Value::Array(params));
    match pick {
        Some(p) => {
            let i = chosen(p, &names)?;
            out.insert("variation".into(), full(i + 1, names[i].clone(), &results[i]));
        }
        None => {
            out.insert(
                "select".into(),
                json!(format!(
                    "Short form of {} variations; result_get with variation (number from 1 or name) gives one in full \
                     with the end wealth per percentile.",
                    results.len()
                )),
            );
            let list: Vec<Value> = results
                .iter()
                .zip(names)
                .enumerate()
                .map(|(i, (r, n))| short(i + 1, n, r))
                .collect();
            out.insert("variations".into(), Value::Array(list));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
