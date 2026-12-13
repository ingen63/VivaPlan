//! Walking the schema of the plan (#219): leaves with type, allowed values and meaning.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::Value;

use super::answer::{Field, MEANING_CHARS};
use super::units::{MEANINGS, UNITS};
use crate::model::Plan;

/// Schema of the plan.
pub(super) fn plan_schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::to_value(schemars::schema_for!(Plan)).expect("schema is serializable"))
}

pub(super) fn resolve<'a>(root: &'a Value, node: &'a Value) -> &'a Value {
    match node.get("$ref").and_then(Value::as_str) {
        Some(r) => r
            .strip_prefix("#/definitions/")
            .and_then(|name| root["definitions"].get(name))
            .unwrap_or(&Value::Null),
        None => node,
    }
}

/// The node and all alternatives it combines, each with its references followed.
pub(super) fn alternatives<'a>(root: &'a Value, node: &'a Value) -> Vec<&'a Value> {
    let node = resolve(root, node);
    let mut out = vec![node];
    for key in ["allOf", "anyOf", "oneOf"] {
        for sub in node.get(key).and_then(Value::as_array).into_iter().flatten() {
            out.extend(alternatives(root, sub));
        }
    }
    out
}

/// The definition a node refers to, directly or as the only member of `allOf`.
fn referenced(node: &Value) -> Option<&str> {
    node.get("$ref")
        .or_else(|| node.get("allOf").and_then(|a| a.get(0)).and_then(|a| a.get("$ref")))
        .and_then(Value::as_str)
        .and_then(|r| r.strip_prefix("#/definitions/"))
}

/// Course over time (`Series`) or parameter with a characteristic curve (`StateSeries`), directly or in a combination.
fn series_kind(root: &Value, node: &Value) -> Option<&'static str> {
    match referenced(node) {
        Some("Series") => return Some("series"),
        Some("StateSeries") => return Some("series|curve"),
        _ => {}
    }
    let node = resolve(root, node);
    ["anyOf", "oneOf"]
        .iter()
        .filter_map(|k| node.get(*k).and_then(Value::as_array))
        .flatten()
        .find_map(|n| series_kind(root, n))
}

/// Title and description of a node (schemars splits the doc comment into both).
pub(super) fn doc(node: &Value) -> String {
    let part = |k: &str| node.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let (t, d) = (part("title"), part("description"));
    match (t.is_empty(), d.is_empty()) {
        (false, false) => format!("{t} {d}"),
        (false, true) => t,
        _ => d,
    }
}

/// Short meaning: without the issue number in front, the first sentence, at most [`MEANING_CHARS`] characters.
pub fn short(text: &str) -> String {
    let mut words: Vec<String> = vec![];
    for w in text.split_whitespace() {
        if !is_issue_ref(w) {
            words.push(w.to_string());
        } else if w.starts_with('(') && w.ends_with(':') {
            // "Empty (#170): …" keeps its colon.
            if let Some(last) = words.last_mut() {
                last.push(':');
            }
        }
    }
    let mut t = words.join(" ");
    // "63: …" in front
    if let Some((head, rest)) = t.split_once(": ") {
        if !head.is_empty() && head.chars().all(|c| c.is_ascii_digit()) {
            t = rest.to_string();
        }
    }
    // The first sentence; "p.a. " and "e.g. " do not end one.
    let mut from = 0;
    while let Some(i) = t[from..].find(". ").map(|i| i + from) {
        if ["p.a", "e.g", "i.e"].iter().any(|a| t[..i].ends_with(a)) {
            from = i + 2;
            continue;
        }
        t.truncate(i + 1);
        break;
    }
    if t.chars().count() > MEANING_CHARS {
        let cut: String = t.chars().take(MEANING_CHARS - 1).collect();
        let at = cut.rfind(' ').unwrap_or(cut.len());
        t = format!("{}…", cut[..at].trim_end_matches([',', ';', ' ']));
    }
    t
}

/// A reference to an issue in a doc comment: `#218:`, `(#170)`, `(#170):`, `#52;`.
fn is_issue_ref(word: &str) -> bool {
    let w = word.trim_start_matches('(').trim_end_matches([')', ':', ';', ',']);
    w.strip_prefix('#')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Meaning of a field from the schema: its own text or that of the definition it refers to.
pub(super) fn schema_meaning(root: &Value, nodes: &[&Value]) -> String {
    for n in nodes {
        let own = doc(n);
        if !own.is_empty() {
            return own;
        }
        if referenced(n).is_some() {
            let def = doc(resolve(root, n.get("allOf").and_then(|a| a.get(0)).unwrap_or(n)));
            if !def.is_empty() {
                return def;
            }
        }
    }
    String::new()
}

/// A leaf of the schema: path, type and allowed values, meaning from the schema.
#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    pub path: String,
    pub kind: String,
    pub values: Vec<String>,
    pub meaning: String,
    /// #304: Meaning of single values from the schema (doc comment of an enum variant); values without one are missing.
    pub value_meanings: BTreeMap<String, String>,
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "recursive walk over the JSON schema: one branch per kind of schema node (series, object, list, enum, map)"
)]
fn walk<'a>(root: &'a Value, nodes: &[&'a Value], path: &str, out: &mut Vec<Leaf>) {
    if let Some(kind) = nodes.iter().find_map(|n| series_kind(root, n)) {
        out.push(Leaf {
            path: path.to_string(),
            kind: kind.to_string(),
            values: vec![],
            meaning: schema_meaning(root, nodes),
            value_meanings: BTreeMap::new(),
        });
        return;
    }
    let alts: Vec<&Value> = nodes.iter().flat_map(|n| alternatives(root, n)).collect();
    let mut props: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut items = vec![];
    let mut types = vec![];
    let mut values = vec![];
    let mut value_meanings = BTreeMap::new();
    let mut map = false;
    for a in &alts {
        for (k, p) in a.get("properties").and_then(Value::as_object).into_iter().flatten() {
            props.entry(k.as_str()).or_default().push(p);
        }
        if let Some(i) = a.get("items").filter(|i| i.is_object()) {
            items.push(i);
        }
        map |= a.get("additionalProperties").is_some_and(Value::is_object);
        match a.get("type") {
            Some(Value::String(t)) => types.push(t.as_str()),
            Some(Value::Array(ts)) => types.extend(ts.iter().filter_map(Value::as_str)),
            _ => {}
        }
        for v in a.get("enum").and_then(Value::as_array).into_iter().flatten() {
            let v = v.as_str().map_or_else(|| v.to_string(), str::to_string);
            if !values.contains(&v) {
                values.push(v);
            }
        }
        // #304: an alternative with a single value carries the meaning of that value.
        if let Some([v]) = a.get("enum").and_then(Value::as_array).map(Vec::as_slice) {
            let text = doc(a);
            if !text.is_empty() {
                let v = v.as_str().map_or_else(|| v.to_string(), str::to_string);
                value_meanings.entry(v).or_insert(text);
            }
        }
    }
    if !props.is_empty() {
        for (k, ns) in props {
            walk(root, &ns, &join(path, k), out);
        }
        return;
    }
    let records = items
        .iter()
        .flat_map(|i| alternatives(root, i))
        .any(|a| a.get("properties").is_some());
    if records {
        walk(root, &items, &join(path, "*"), out);
        return;
    }
    let kind = if !values.is_empty() {
        "enum"
    } else if types.contains(&"array") {
        "array"
    } else if map || types.contains(&"object") {
        "object"
    } else if types.contains(&"number") {
        "number"
    } else {
        types.iter().copied().find(|t| *t != "null").unwrap_or("any")
    };
    out.push(Leaf {
        path: path.to_string(),
        kind: kind.to_string(),
        values,
        meaning: schema_meaning(root, nodes),
        value_meanings,
    });
}

/// All leaves of the schema of the plan, sorted by path. A course over time and a characteristic curve are one leaf
/// (their forms are in the section `series`), a list of records has `*` as its index, a table (list of lists) is one
/// leaf of type `array`.
pub fn schema_leaves() -> Vec<Leaf> {
    let root = plan_schema();
    let mut out = vec![];
    walk(root, &[root], "", &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// The fields of the plan: leaves of the schema with unit and range from [`UNITS`] and the meaning from the schema or
/// from [`MEANINGS`].
pub fn fields() -> Vec<Field> {
    let units: BTreeMap<&str, (&str, &str)> = UNITS.iter().map(|&(p, u, r)| (p, (u, r))).collect();
    let meanings: BTreeMap<&str, &str> = MEANINGS.iter().copied().collect();
    schema_leaves()
        .into_iter()
        .map(|l| {
            let (unit, range) = units.get(l.path.as_str()).copied().unwrap_or(("", ""));
            let meaning = meanings
                .get(l.path.as_str())
                .map_or_else(|| short(&l.meaning), |m| m.to_string());
            Field {
                path: l.path,
                kind: l.kind,
                values: l.values,
                unit,
                range,
                meaning,
            }
        })
        .collect()
}

/// #439: Bounds of the field `path` from its range in [`UNITS`]: `a..b` gives both, `>= a` the lower one; other
/// ranges (`> 0`, `0..legal maximum`, texts) give no bound on the side without a number. `*` in the table matches
/// an index.
pub fn field_bounds(path: &str) -> (Option<f64>, Option<f64>) {
    let parts: Vec<&str> = path.split('.').collect();
    let range = UNITS.iter().find_map(|(p, _, r)| {
        let pp: Vec<&str> = p.split('.').collect();
        (pp.len() == parts.len()
            && pp
                .iter()
                .zip(&parts)
                .all(|(a, b)| a == b || (*a == "*" && b.parse::<usize>().is_ok())))
        .then_some(*r)
    });
    let first = range.and_then(|r| r.split(',').next()).unwrap_or("").trim();
    let num = |t: &str| t.trim().parse::<f64>().ok();
    if let Some(lo) = first.strip_prefix(">=") {
        (num(lo), None)
    } else if let Some((lo, hi)) = first.split_once("..") {
        (num(lo), num(hi))
    } else {
        (None, None)
    }
}

#[cfg(test)]
mod tests;
