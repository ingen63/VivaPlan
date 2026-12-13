//! #210: Answers within the size limit of the tool results (`MAX_CHARS`): long lists are shortened.

use super::*;

pub(crate) fn chars(v: &Value) -> usize {
    v.to_string().chars().count()
}

/// JSON pointer of the largest list with more than one entry (by length of its text), if there is one.
pub(crate) fn largest_list(v: &Value, at: &str, best: &mut Option<(String, usize)>) {
    match v {
        Value::Array(a) => {
            if a.len() > 1 {
                let n = chars(v);
                if best.as_ref().is_none_or(|(_, m)| n > *m) {
                    *best = Some((at.to_string(), n));
                }
            }
            for (i, x) in a.iter().enumerate() {
                largest_list(x, &format!("{at}/{i}"), best);
            }
        }
        Value::Object(o) => {
            for (k, x) in o {
                largest_list(x, &format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), best);
            }
        }
        _ => {}
    }
}

/// #210/AK5: Shortens the answer until its text has at most `budget` characters: the largest list loses entries
/// at the end, and `truncated` says which lists are shortened and how to get the rest.
pub(crate) fn fit(mut data: Value, budget: usize) -> Value {
    let mut cut: Map<String, Value> = Map::new();
    let note = |cut: &Map<String, Value>| {
        json!({
            "lists": cut,
            "hint": "The answer was shortened to stay below 20'000 characters; ask for a part (section, path, view, from/to, variation).",
        })
    };
    loop {
        let mut wrapped = data.clone();
        if !cut.is_empty() {
            if let Some(o) = wrapped.as_object_mut() {
                o.insert("truncated".into(), note(&cut));
            }
        }
        if chars(&wrapped) <= budget {
            return wrapped;
        }
        let mut best = None;
        largest_list(&data, "", &mut best);
        let Some((at, _)) = best else {
            return json!({
                "error": "The answer is too large even when shortened; ask for a smaller part (section, path, view, from/to).",
            });
        };
        let list = data
            .pointer_mut(&at)
            .and_then(Value::as_array_mut)
            .expect("found above");
        let name = if at.is_empty() {
            "(answer)".into()
        } else {
            at[1..].replace('/', ".")
        };
        let total = cut
            .get(&name)
            .and_then(|c| c["of"].as_u64())
            .unwrap_or(list.len() as u64);
        let keep = (list.len() * 2 / 3).max(1);
        list.truncate(keep);
        cut.insert(name, json!({ "shown": keep, "of": total }));
    }
}
