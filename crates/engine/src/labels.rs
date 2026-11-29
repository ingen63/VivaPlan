//! #333/AK5: Labels of the app for field paths, so that the AI names a change in the words of the app
//! («Untergrenze: 95 % → 81 %»).
//!
//! The labels come from the user interface itself: the calls that build an input (`F("wealth.cash", tr("…"))`,
//! `Series(…)`, `Chk(…)`) name the path and the text key; the text is that of the language of the app.

use std::sync::OnceLock;

use serde_json::Value;

const APP_JS: &str = include_str!("../../app/ui/app.js");

/// An input of the app: path pattern (segments, `*` for an index or, in front, for any prefix), text key and whether
/// it edits a course (`Series(…)`).
type Input = (Vec<String>, String, bool);

/// Every input of the app.
fn inputs() -> &'static Vec<Input> {
    static INPUTS: OnceLock<Vec<Input>> = OnceLock::new();
    INPUTS.get_or_init(|| {
        let mut out = vec![];
        for call in ["F(", "Series(", "Chk("] {
            let mut rest = APP_JS;
            while let Some(i) = rest.find(call) {
                rest = &rest[i + call.len()..];
                let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '`') else {
                    continue;
                };
                let Some(end) = rest[1..].find(q) else { continue };
                let path = &rest[1..1 + end];
                let after = rest[1 + end + 1..].trim_start();
                let Some(key) = after
                    .strip_prefix(',')
                    .map(str::trim_start)
                    .and_then(|a| a.strip_prefix("tr(\""))
                    .and_then(|a| a.split('"').next())
                else {
                    continue;
                };
                let segments = normalized(path);
                if !segments.is_empty() && !out.iter().any(|(s, _, _)| *s == segments) {
                    out.push((segments, key.to_string(), call == "Series("));
                }
            }
        }
        out
    })
}

/// Segments of a path of the app: `${…}` becomes `*`.
fn normalized(path: &str) -> Vec<String> {
    let mut s = String::new();
    let mut depth = 0;
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek() == Some(&'{') {
            depth += 1;
            chars.next();
            s.push('*');
        } else if depth > 0 {
            if c == '}' {
                depth -= 1;
            }
        } else {
            s.push(c);
        }
    }
    if s.chars()
        .any(|c| !(c.is_ascii_alphanumeric() || c == '.' || c == '*' || c == '_'))
    {
        return vec![];
    }
    s.split('.').map(str::to_string).collect()
}

fn fits(pattern: &[String], path: &[&str]) -> bool {
    let seg = |p: &String, x: &&str| p == x || p == "*" || x.parse::<usize>().is_ok() && p == "*";
    if pattern.len() == path.len() {
        return pattern.iter().zip(path).all(|(p, x)| seg(p, x));
    }
    // `${prefix}.capital`: a `*` in front stands for any prefix
    pattern.first().is_some_and(|p| p == "*")
        && pattern.len() < path.len()
        && pattern[1..]
            .iter()
            .zip(&path[path.len() - pattern.len() + 1..])
            .all(|(p, x)| seg(p, x))
}

/// Label of the app for a field path (`withdrawal.floor` → «Untergrenze»), `None` without an input in the app.
/// #347: a part of a course (`flows.spending.rows.0.value`) has the label of the course, a row with its number
/// («Lebenshaltung, Zeile 1»).
pub fn field_label(language: &str, path: &str) -> Option<String> {
    let path = path.split('@').next().unwrap_or(path);
    let parts: Vec<&str> = path.split('.').collect();
    if let Some((_, key, _)) = input(&parts) {
        return text(language, key);
    }
    let (i, key) = (1..parts.len()).rev().find_map(|i| match input(&parts[..i]) {
        Some((_, key, true)) => Some((i, key)),
        _ => None,
    })?;
    let course = text(language, key)?;
    let row = match parts[i..] {
        ["rows" | "points", n, ..] => n.parse::<usize>().ok(),
        _ => None,
    };
    Some(
        match row.and_then(|n| crate::choices::label(language, "deductions.rowN").map(|t| (n, t))) {
            Some((n, t)) => format!("{course}, {}", t.replace("{n}", &(n + 1).to_string())),
            None => course,
        },
    )
}

/// The input of the app for the path `parts`: the most specific pattern (fewest `*`).
fn input(parts: &[&str]) -> Option<&'static Input> {
    let mut found: Vec<&Input> = inputs().iter().filter(|(p, _, _)| fits(p, parts)).collect();
    found.sort_by_key(|(p, _, _)| p.iter().filter(|s| *s == "*").count());
    found.first().copied()
}

fn text(language: &str, key: &str) -> Option<String> {
    crate::choices::label(language, key).map(|t| t.trim_end_matches(':').trim().to_string())
}

/// Unit of a field from the catalog (`share`, `CHF`, …).
fn unit(path: &str) -> Option<&'static str> {
    let parts: Vec<&str> = path.split('.').collect();
    crate::describe::UNITS.iter().find_map(|(p, u, _)| {
        let pp: Vec<&str> = p.split('.').collect();
        (pp.len() == parts.len()
            && pp
                .iter()
                .zip(&parts)
                .all(|(a, b)| a == b || (*a == "*" && b.parse::<usize>().is_ok())))
        .then_some(*u)
    })
}

/// A value for the text of a change: shares in percent, numbers in the Swiss format, other values as JSON.
fn shown(v: &Value, unit: Option<&str>) -> String {
    match (v, unit) {
        (Value::Number(n), Some("share" | "rate/year")) => {
            let p = n.as_f64().unwrap_or(0.0) * 100.0;
            format!("{} %", trim(p))
        }
        (Value::Number(n), _) => trim(n.as_f64().unwrap_or(0.0)),
        (Value::Null, _) => "–".to_string(),
        (Value::String(s), _) => s.clone(),
        _ => v.to_string(),
    }
}

/// Up to two decimals, without trailing zeros, thousands with «'».
fn trim(x: f64) -> String {
    let s = format!("{:.2}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let (int, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('\'');
        }
        grouped.push(c);
    }
    format!("{sign}{grouped}{}", frac.map(|f| format!(".{f}")).unwrap_or_default())
}

/// #333/AK5: a change in the words of the app: label (or the path without a label), old and new value.
pub fn change_text(language: &str, path: &str, old: &Value, new: &Value) -> String {
    let u = unit(path);
    let name = field_label(language, path).unwrap_or_else(|| path.to_string());
    format!("{name}: {} → {}", shown(old, u), shown(new, u))
}
