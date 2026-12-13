//! #443: Titles and descriptions of the JSON schema for readers outside the code. The doc comments keep their issue
//! numbers and Rust references; the schema shows them without: no issue number, no `crate::` path, no reference in
//! square brackets, and the title is the first sentence with the rest in `description`.

use serde_json::{Map, Value};

/// Keys whose values are data, not schema: their texts stay as they are.
const DATA_KEYS: [&str; 4] = ["default", "examples", "enum", "const"];

/// Abbreviations whose period does not end a sentence.
const ABBREVIATIONS: [&str; 7] = ["p.a", "e.g", "i.e", "approx", "incl", "cf", "vs"];

/// Tidies every `title` and `description` of a schema in place; the structure stays the same.
pub fn tidy(v: &mut Value) {
    match v {
        Value::Object(o) => {
            tidy_node(o);
            for (k, x) in o.iter_mut() {
                if !DATA_KEYS.contains(&k.as_str()) {
                    tidy(x);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(tidy),
        _ => {}
    }
}

fn text_of(o: &Map<String, Value>, key: &str) -> Option<String> {
    o.get(key).and_then(Value::as_str).map(|s| s.trim().to_string())
}

fn put(o: &mut Map<String, Value>, key: &str, text: String) {
    if text.is_empty() {
        o.remove(key);
    } else {
        o.insert(key.into(), Value::String(text));
    }
}

/// Title and description of one node. A title of one word without doc comment (a type name) stays.
fn tidy_node(o: &mut Map<String, Value>) {
    let (title, desc) = (text_of(o, "title"), text_of(o, "description"));
    match (title, desc) {
        (Some(t), d) if !t.contains(char::is_whitespace) => {
            if let Some(d) = d {
                put(o, "description", clean(&d));
            }
        }
        (Some(t), d) => {
            let full = clean(&format!("{t} {}", d.unwrap_or_default()));
            let (head, rest) = split_first_sentence(&full);
            put(o, "title", head);
            put(o, "description", rest);
        }
        (None, Some(d)) => put(o, "description", clean(&d)),
        (None, None) => {}
    }
}

/// A text without issue numbers and Rust references.
pub(crate) fn clean(text: &str) -> String {
    let words = drop_issue_refs(text.split_whitespace().collect());
    drop_rust_paths(&drop_rust_refs(&words.join(" ")))
}

/// Parts of a word that refers to an issue: opening bracket, reference, rest (`(#218).` → `(`, `#218`, `).`).
fn issue_ref(word: &str) -> Option<(bool, &str)> {
    let opened = word.starts_with('(');
    let w = word.trim_start_matches('(');
    let end = w.find([')', ':', ';', ',', '.']).unwrap_or(w.len());
    let (core, trail) = w.split_at(end);
    let part_ok = |p: &str| {
        let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        digits(p) || p.strip_prefix('#').is_some_and(digits) || p.strip_prefix("AK").is_some_and(digits)
    };
    let is_ref = core.contains('#') && core.split('/').all(part_ok);
    is_ref.then_some((opened, trail))
}

/// `264: …` or `58/#306: …` in front of a doc comment.
fn is_number_prefix(word: &str) -> bool {
    word.strip_suffix(':').is_some_and(|w| {
        !w.is_empty()
            && w.split('/')
                .all(|p| p.trim_start_matches('#').chars().all(|c| c.is_ascii_digit()))
    }) && word.len() > 1
}

/// The words without the references to issues; brackets and punctuation around them stay readable.
fn drop_issue_refs(words: Vec<&str>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut open_next = false;
    let mut capital_next = false;
    for (i, w) in words.iter().enumerate() {
        if i == 0 && is_number_prefix(w) {
            capital_next = true;
            continue;
        }
        if let Some(phrase) = before_issue(&words, i, &mut out) {
            out.extend(phrase);
            continue;
        }
        if i > 0 && words[i - 1].trim_start_matches('(') == "before" && issue_ref(w).is_some() {
            continue;
        }
        if let Some((opened, trail)) = issue_ref(w) {
            let sentence_start = out.last().is_none_or(|p| p.ends_with('.'));
            attach(&mut out, opened, trail, &mut open_next);
            capital_next |= sentence_start && !opened;
            continue;
        }
        let mut word = (*w).to_string();
        if std::mem::take(&mut capital_next) {
            word = capitalized(&word);
        }
        if std::mem::take(&mut open_next) {
            word.insert(0, '(');
        }
        out.push(word);
    }
    out
}

/// `before #52` names an old version: `(before #52)` goes (`Some(None)`), `from before #132` and `as before #131`
/// stay readable.
fn before_issue(words: &[&str], i: usize, out: &mut [String]) -> Option<Option<String>> {
    let w = words[i];
    let next = words.get(i + 1).and_then(|n| issue_ref(n))?;
    if w == "(before" && next.1.starts_with(')') {
        if let Some(last) = out.last_mut() {
            last.push_str(&next.1[1..]);
        }
        return Some(None);
    }
    if w != "before" {
        return None;
    }
    let phrase = if out.last().is_some_and(|p| p == "from") {
        "an older version"
    } else {
        "in older versions"
    };
    Some(Some(format!("{phrase}{}", next.1)))
}

/// Keeps the punctuation of a dropped reference: `(#218).` leaves `.`, `, #266);` leaves `);`, `(#272:` opens the
/// bracket before the next word.
fn attach(out: &mut [String], opened: bool, trail: &str, open_next: &mut bool) {
    let Some(last) = out.last_mut() else {
        *open_next = opened;
        return;
    };
    match (opened, trail.strip_prefix(')')) {
        (true, Some(rest)) => last.push_str(rest),
        (true, None) => *open_next = true,
        (false, Some(_)) => {
            let keep = last.trim_end_matches([',', ';']).len();
            last.truncate(keep);
            last.push_str(trail);
        }
        (false, None) if trail == "," || trail == ";" => last.push_str(trail),
        (false, None) => {}
    }
}

fn capitalized(word: &str) -> String {
    let mut c = word.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// `[`crate::upgrade`]` becomes `` `upgrade` ``; `(see [`…`])` and `, see [`…`]` go entirely.
fn drop_rust_refs(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("[`") {
        let Some(len) = rest[start..].find("`]") else { break };
        let path = &rest[start + 2..start + len];
        let mut after = &rest[start + len + 2..];
        if after.starts_with('(') {
            if let Some(close) = after.find(')').filter(|c| !after[..*c].contains(' ')) {
                after = &after[close + 1..];
            }
        }
        out.push_str(&rest[..start]);
        if out.ends_with(" (see ") && after.starts_with(')') {
            out.truncate(out.len() - " (see ".len());
            after = &after[1..];
        } else if out.ends_with(", see ") {
            out.truncate(out.len() - ", see ".len());
        } else {
            out.push_str(&format!("`{}`", last_segment(path)));
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// `crate::a::b` outside of square brackets becomes `b`.
fn drop_rust_paths(text: &str) -> String {
    let mut out = text.to_string();
    while let Some(start) = out.find("crate::") {
        let len = out[start..]
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .unwrap_or(out.len() - start);
        let name = last_segment(&out[start..start + len]).to_string();
        out.replace_range(start..start + len, &name);
    }
    out
}

/// The first sentence and the rest. A period ends a sentence only outside brackets and code, followed by a space,
/// and not after an abbreviation such as «e.g.».
pub(crate) fn split_first_sentence(text: &str) -> (String, String) {
    let (mut depth, mut code) = (0i32, false);
    for (i, c) in text.char_indices() {
        match c {
            '`' => code = !code,
            '(' | '[' | '«' if !code => depth += 1,
            ')' | ']' | '»' if !code => depth -= 1,
            '.' if !code
                && depth <= 0
                && text[i + 1..].starts_with(' ')
                && !ABBREVIATIONS.iter().any(|a| text[..i].ends_with(a)) =>
            {
                return (text[..=i].to_string(), text[i + 2..].trim().to_string());
            }
            _ => {}
        }
    }
    (text.to_string(), String::new())
}

#[cfg(test)]
mod tests;
