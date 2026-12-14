//! #449: Compact answers of the MCP server: the year rows in columns (names once, values as lists).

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

#[cfg(test)]
mod tests;
