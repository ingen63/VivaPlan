//! #207: Field paths of the plan, as the validation messages name them (`wealth.stockShare`,
//! `household.persons.0.name`): set values by path with a check of path and type against the schema of the plan,
//! choose a step of a course over time with a point in time (`@<milestone>`, `@age:<years>`, `@<YYYY-MM>`), and list
//! the differences between two plans.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::message::{arg, Message};
use crate::model::Plan;
use crate::resolve::Resolver;
use crate::time::YearMonth;

/// Reference of the definition of a course over time in the schema.
const SERIES_REF: &str = "#/definitions/Series";

fn schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::to_value(schemars::schema_for!(Plan)).expect("schema is serializable"))
}

/// Follows a `$ref` to its definition.
fn resolve_ref(node: &Value) -> &Value {
    match node.get("$ref").and_then(Value::as_str) {
        Some(r) => r
            .strip_prefix("#/definitions/")
            .and_then(|name| schema()["definitions"].get(name))
            .unwrap_or(&Value::Null),
        None => node,
    }
}

/// The node and all alternatives it combines (`allOf`, `anyOf`, `oneOf`), each with its references followed.
fn alternatives(node: &Value) -> Vec<&Value> {
    let node = resolve_ref(node);
    let mut out = vec![node];
    for key in ["allOf", "anyOf", "oneOf"] {
        for sub in node.get(key).and_then(Value::as_array).into_iter().flatten() {
            out.extend(alternatives(sub));
        }
    }
    out
}

/// Schema nodes of the child `key` (property name or array index).
fn child<'a>(node: &'a Value, key: &str) -> Vec<&'a Value> {
    let index = key.parse::<usize>().is_ok();
    let mut out = vec![];
    for alt in alternatives(node) {
        if let Some(p) = alt.get("properties").and_then(|p| p.get(key)) {
            out.push(p);
        } else if let (true, Some(items)) = (index, alt.get("items")) {
            out.push(items);
        } else if let Some(extra) = alt.get("additionalProperties").filter(|a| a.is_object()) {
            out.push(extra);
        }
    }
    out
}

/// Schema nodes of a path (empty: the path does not exist in the schema).
fn nodes_at(path: &[&str]) -> Vec<&'static Value> {
    let mut nodes = vec![schema()];
    for key in path {
        nodes = nodes.iter().flat_map(|n| child(n, key)).collect();
        if nodes.is_empty() {
            break;
        }
    }
    nodes
}

/// Whether the node refers to the course over time (`Series`), directly or in a combination (#218: also in the
/// combination of a referenced definition, `StateSeries`).
fn is_series(node: &Value) -> bool {
    node.get("$ref").and_then(Value::as_str) == Some(SERIES_REF)
        || [node, resolve_ref(node)].into_iter().any(|n| {
            ["allOf", "anyOf", "oneOf"]
                .iter()
                .filter_map(|k| n.get(*k).and_then(Value::as_array))
                .flatten()
                .any(is_series)
        })
}

/// JSON type names of a value («integer» also for a whole number).
fn type_names(v: &Value) -> &'static [&'static str] {
    match v {
        Value::Null => &["null"],
        Value::Bool(_) => &["boolean"],
        Value::Number(n) if n.is_i64() || n.is_u64() => &["integer", "number"],
        Value::Number(_) => &["number"],
        Value::String(_) => &["string"],
        Value::Array(_) => &["array"],
        Value::Object(_) => &["object"],
    }
}

/// Allowed values of one alternative: type names and fixed values (`enum`). `None`: any value.
fn allowed(alt: &Value) -> Option<Vec<String>> {
    if let Some(values) = alt.get("enum").and_then(Value::as_array) {
        return Some(values.iter().map(Value::to_string).collect());
    }
    match alt.get("type") {
        Some(Value::String(t)) => Some(vec![t.clone()]),
        Some(Value::Array(ts)) => Some(ts.iter().filter_map(Value::as_str).map(str::to_string).collect()),
        _ => None,
    }
}

/// Checks the type of a value against the schema nodes of its path; `Err` with the expected types.
fn check_type(nodes: &[&Value], value: &Value) -> Result<(), Vec<String>> {
    let mut expected = BTreeSet::new();
    for alt in nodes.iter().flat_map(|n| alternatives(n)) {
        if alt.get("allOf").or(alt.get("anyOf")).or(alt.get("oneOf")).is_some() && allowed(alt).is_none() {
            // Only a combination: its alternatives decide.
            continue;
        }
        let Some(list) = allowed(alt) else {
            return Ok(());
        };
        let fits = if alt.get("enum").is_some() {
            list.contains(&value.to_string())
        } else {
            type_names(value).iter().any(|t| list.iter().any(|l| l == t))
        };
        if fits {
            return Ok(());
        }
        expected.extend(list);
    }
    Err(expected.into_iter().collect())
}

/// One change `path[@time]=value`.
struct Assignment<'a> {
    path: &'a str,
    keys: Vec<&'a str>,
    at: Option<&'a str>,
    value: Value,
}

/// Splits `path[@time]=value`. The value is read as JSON (number, `true`, `"text"`, `{…}`); anything else is a text.
fn parse_assignment(text: &str) -> Result<Assignment<'_>, Message> {
    let (target, raw) = text
        .split_once('=')
        .filter(|(p, _)| !p.trim().is_empty())
        .ok_or_else(|| msg!(field_assignment_invalid, text = text))?;
    let (path, at) = match target.split_once('@') {
        Some((p, a)) => (p.trim(), Some(a.trim())),
        None => (target.trim(), None),
    };
    let value = serde_json::from_str(raw.trim()).unwrap_or_else(|_| Value::String(raw.to_string()));
    Ok(Assignment {
        path,
        keys: path.split('.').collect(),
        at,
        value,
    })
}

/// Month and time reference of a point in time `@<milestone>`, `@age:<years>` (first person) or `@<YYYY-MM>`.
fn point_in_time(plan: &Plan, path: &str, at: &str) -> Result<(YearMonth, String), Message> {
    let unknown = || msg!(field_time_unknown, path = path, at = at);
    if let Some(years) = at.strip_prefix("age:") {
        let years: f64 = years.trim().parse().map_err(|_| unknown())?;
        let birth = plan.household.persons.first().ok_or_else(unknown)?.birth;
        let m = birth.plus((years * 12.0).round() as i32);
        return Ok((m, m.iso()));
    }
    if let Ok(m) = at.parse::<YearMonth>() {
        return Ok((m, m.iso()));
    }
    let r = Resolver::new(plan).map_err(|e| e.message())?;
    let m = r.milestone(at).map_err(|_| unknown())?;
    Ok((m, at.to_string()))
}

/// Sets the step of a course over time from month `m` (time reference `from`): the step that starts in this month,
/// otherwise a new step. A constant value becomes a course that starts with it.
fn set_step(series: &Value, plan: &Plan, m: YearMonth, from: String, value: Value) -> Result<Value, Message> {
    let mut rows = match series {
        Value::Object(o) if o.get("mode") == Some(&json!("timed")) => {
            o.get("rows").and_then(Value::as_array).cloned().unwrap_or_default()
        }
        Value::Object(o) => vec![json!({ "from": "start", "value": o.get("value").cloned().unwrap_or(json!(0.0)) })],
        Value::Null => vec![json!({ "from": "start", "value": 0.0 })],
        other => vec![json!({ "from": "start", "value": other })],
    };
    let r = Resolver::new(plan).map_err(|e| e.message())?;
    let month_of = |row: &Value| {
        row.get("from")
            .and_then(Value::as_str)
            .and_then(|f| r.resolve(&crate::time::TimeRef(f.to_string())).ok().flatten())
    };
    if let Some(row) = rows.iter_mut().rev().find(|row| month_of(row) == Some(m)) {
        row["value"] = value;
    } else {
        let pos = rows
            .iter()
            .rposition(|row| month_of(row).is_some_and(|x| x <= m))
            .map_or(0, |i| i + 1);
        rows.insert(pos, json!({ "from": from, "value": value }));
    }
    Ok(json!({ "mode": "timed", "rows": rows }))
}

/// Writes `value` at `keys`; missing objects on the way are created, array indexes must exist.
fn put(target: &mut Value, keys: &[&str], value: Value) -> bool {
    let Some((key, rest)) = keys.split_first() else {
        *target = value;
        return true;
    };
    if target.is_null() {
        *target = Value::Object(Map::new());
    }
    let next = match target {
        Value::Object(o) => o.entry(key.to_string()).or_insert(Value::Null),
        Value::Array(a) => match key.parse::<usize>().ok().and_then(|i| a.get_mut(i)) {
            Some(x) => x,
            None => return false,
        },
        _ => return false,
    };
    put(next, rest, value)
}

/// The value at `keys` (`null` if missing).
fn get<'a>(v: &'a Value, keys: &[&str]) -> &'a Value {
    v.pointer(&format!("/{}", keys.join("/"))).unwrap_or(&Value::Null)
}

/// Parses the plan for points in time; the plan before the change must be valid.
fn parsed(plan: &Value) -> Result<Plan, Message> {
    serde_json::from_value(plan.clone()).map_err(|e| msg!(plan_incomplete_detail, detail = e.to_string()))
}

/// Applies one change to `plan`.
fn apply(plan: &mut Value, a: &Assignment) -> Result<(), Message> {
    let nodes = nodes_at(&a.keys);
    if nodes.is_empty() || a.keys.iter().any(|k| k.is_empty()) {
        return Err(msg!(field_path_unknown, path = a.path));
    }
    let wrong_type = |expected: Vec<String>| {
        msg!(
            field_type_wrong,
            path = a.path,
            value = a.value.to_string(),
            expected = arg(&expected)
        )
    };
    let value = match a.at {
        None => {
            check_type(&nodes, &a.value).map_err(wrong_type)?;
            a.value.clone()
        }
        Some(at) => {
            if !nodes.iter().any(|n| is_series(n)) {
                return Err(msg!(field_not_series, path = a.path));
            }
            if !a.value.is_number() {
                return Err(wrong_type(vec!["number".into()]));
            }
            // #217: a straight line, a table or a factor has no steps to set.
            let current = get(plan, &a.keys);
            if let Some(mode) = current
                .get("mode")
                .and_then(Value::as_str)
                .filter(|m| !matches!(*m, "const" | "timed"))
            {
                return Err(msg!(field_series_form_fixed, path = a.path, mode = mode));
            }
            let p = parsed(plan)?;
            let (m, from) = point_in_time(&p, a.path, at)?;
            set_step(get(plan, &a.keys), &p, m, from, a.value.clone())?
        }
    };
    if put(plan, &a.keys, value) {
        Ok(())
    } else {
        Err(msg!(field_path_unknown, path = a.path))
    }
}

/// Sets all changes `path[@time]=value` in a copy of the plan. All or none: every unknown path, wrong type or unknown
/// point in time gives a message, and the plan stays unchanged. The changed plan must still be readable as a plan;
/// the content is checked by the validation as usual.
pub fn set(plan: &Value, assignments: &[String]) -> Result<Value, Vec<Message>> {
    let mut v = plan.clone();
    let mut errors = vec![];
    for text in assignments {
        if let Err(e) = parse_assignment(text).and_then(|a| apply(&mut v, &a)) {
            errors.push(e);
        }
    }
    if errors.is_empty() {
        if let Err(e) = serde_json::from_value::<Plan>(v.clone()) {
            errors.push(msg!(field_changes_invalid, detail = e.to_string()));
        }
    }
    if errors.is_empty() {
        Ok(v)
    } else {
        Err(errors)
    }
}

/// A difference between two plans: field path, old and new value (`null` if missing).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Change {
    pub path: String,
    pub old: Value,
    pub new: Value,
}

fn diff_into(path: &str, a: Option<&Value>, b: Option<&Value>, out: &mut Vec<Change>) {
    let join = |k: &str| {
        if path.is_empty() {
            k.to_string()
        } else {
            format!("{path}.{k}")
        }
    };
    match (a, b) {
        (Some(Value::Object(x)), Some(Value::Object(y))) => {
            let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            for k in keys {
                diff_into(&join(k), x.get(k), y.get(k), out);
            }
        }
        (Some(Value::Array(x)), Some(Value::Array(y))) => {
            for i in 0..x.len().max(y.len()) {
                diff_into(&join(&i.to_string()), x.get(i), y.get(i), out);
            }
        }
        _ if a != b => out.push(Change {
            path: path.to_string(),
            old: a.cloned().unwrap_or(Value::Null),
            new: b.cloned().unwrap_or(Value::Null),
        }),
        _ => {}
    }
}

/// All differences from `a` to `b`, in the order of the paths (object keys sorted, array elements by index).
pub fn diff(a: &Value, b: &Value) -> Vec<Change> {
    let mut out = vec![];
    diff_into("", Some(a), Some(b), &mut out);
    out
}

#[cfg(test)]
mod tests;
