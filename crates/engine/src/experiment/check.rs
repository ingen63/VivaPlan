//! #216: Check of an experiment against its schema (path, reason, valid values) and of the content after the
//! schema (#401: module of `experiment`).

use super::*;

fn resolve(node: &Value) -> &Value {
    match node.get("$ref").and_then(Value::as_str) {
        Some(r) => r
            .strip_prefix("#/definitions/")
            .and_then(|name| schema()["definitions"].get(name))
            .unwrap_or(&Value::Null),
        None => node,
    }
}

fn alternatives(node: &Value) -> Vec<&Value> {
    let node = resolve(node);
    let mut out = vec![node];
    for key in ["allOf", "anyOf", "oneOf"] {
        for sub in node.get(key).and_then(Value::as_array).into_iter().flatten() {
            out.extend(alternatives(sub));
        }
    }
    out
}

fn type_fits(t: &str, v: &Value) -> bool {
    match (t, v) {
        ("null", Value::Null) | ("boolean", Value::Bool(_)) | ("number", Value::Number(_)) => true,
        ("integer", Value::Number(n)) => n.is_u64() || n.is_i64(),
        ("string", Value::String(_)) | ("array", Value::Array(_)) | ("object", Value::Object(_)) => true,
        _ => false,
    }
}

/// A value shortened for a message.
fn short(v: &Value) -> String {
    let s = v.to_string();
    if s.chars().count() > 40 {
        format!("{}…", s.chars().take(40).collect::<String>())
    } else {
        s
    }
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// Checks `v` against the schema nodes `nodes` (alternatives): type and fixed values, unknown and missing keys, list
/// elements. All problems go to `out`.
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "schema check of a value: one branch per kind of schema node (enum, type, alternatives, object, list)"
)]
fn check_nodes(nodes: &[&Value], v: &Value, path: &str, out: &mut Vec<Message>) {
    let alts: Vec<&Value> = nodes.iter().flat_map(|n| alternatives(n)).collect();
    let mut expected = BTreeSet::new();
    let mut fits = false;
    let mut typed = false;
    for a in &alts {
        if let Some(values) = a.get("enum").and_then(Value::as_array) {
            typed = true;
            fits |= values.contains(v);
            expected.extend(values.iter().map(|x| x.as_str().map_or(x.to_string(), str::to_string)));
        } else if let Some(t) = a.get("type") {
            typed = true;
            let ts: Vec<&str> = match t {
                Value::String(s) => vec![s.as_str()],
                Value::Array(l) => l.iter().filter_map(Value::as_str).collect(),
                _ => vec![],
            };
            fits |= ts.iter().any(|t| type_fits(t, v));
            expected.extend(ts.iter().map(|t| t.to_string()));
        } else if a.get("allOf").or(a.get("anyOf")).or(a.get("oneOf")).is_none() {
            // No restriction (any value).
            fits = true;
        }
    }
    if typed && !fits {
        out.push(msg!(
            experiment_value_wrong,
            path = path,
            value = short(v),
            expected = arg(&expected.into_iter().collect::<Vec<_>>())
        ));
        return;
    }
    match v {
        Value::Object(o) => {
            let mut props: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
            let mut closed = false;
            let mut with_props = 0;
            for a in &alts {
                if let Some(p) = a.get("properties").and_then(Value::as_object) {
                    with_props += 1;
                    for (k, s) in p {
                        props.entry(k.as_str()).or_default().push(s);
                    }
                }
                closed |= a.get("additionalProperties") == Some(&Value::Bool(false));
            }
            if props.is_empty() {
                return;
            }
            for (k, x) in o {
                match props.get(k.as_str()) {
                    Some(subs) => check_nodes(subs, x, &join(path, k), out),
                    None if closed => out.push(msg!(
                        experiment_key_unknown,
                        path = join(path, k),
                        valid = arg(&props.keys().map(|k| k.to_string()).collect::<Vec<_>>())
                    )),
                    None => {}
                }
            }
            if with_props == 1 {
                for a in &alts {
                    for r in a.get("required").and_then(Value::as_array).into_iter().flatten() {
                        if let Some(r) = r.as_str().filter(|r| !o.contains_key(*r)) {
                            out.push(msg!(experiment_key_missing, path = path, key = r));
                        }
                    }
                }
            }
        }
        Value::Array(items) => {
            let subs: Vec<&Value> = alts.iter().filter_map(|a| a.get("items")).collect();
            for a in &alts {
                let n = items.len() as u64;
                let lo = a.get("minItems").and_then(Value::as_u64);
                let hi = a.get("maxItems").and_then(Value::as_u64);
                if lo.is_some_and(|lo| n < lo) || hi.is_some_and(|hi| n > hi) {
                    out.push(msg!(
                        experiment_items_count,
                        path = path,
                        count = n,
                        min = lo.unwrap_or(0),
                        max = hi.unwrap_or(n)
                    ));
                    return;
                }
            }
            if !subs.is_empty() {
                for (i, x) in items.iter().enumerate() {
                    check_nodes(&subs, x, &format!("{path}[{i}]"), out);
                }
            }
        }
        _ => {}
    }
}

/// Reads the experiment: first against the schema (messages with path), then as structure.
pub fn parse(v: &Value) -> std::result::Result<Experiment, Vec<Message>> {
    let mut out = vec![];
    check_nodes(&[schema()], v, "", &mut out);
    if !out.is_empty() {
        return Err(out);
    }
    serde_json::from_value(v.clone()).map_err(|e| {
        vec![msg!(
            experiment_invalid,
            path = "",
            problem = msg!(raw_error, detail = e.to_string())
        )]
    })
}

// Checks of the content (after the schema)

/// #326: In the grid every simplex needs a `step`.
fn check_grid_steps(vary: &[Variation], at: &str, out: &mut Vec<Message>) {
    for (i, d) in vary.iter().enumerate() {
        let here = format!("{at}[{i}]");
        if d.simplex.is_some() && d.step.is_none() {
            out.push(msg!(experiment_simplex_form, path = here.as_str()));
        }
        for (j, m) in d.group.iter().flatten().enumerate() {
            check_grid_steps(&m.vary, &format!("{here}.group[{j}].vary"), out);
        }
    }
}

/// Field paths set or varied (for couplings).
fn known_paths(set: &BTreeMap<String, Value>, vary: &[Variation], out: &mut BTreeSet<String>) {
    out.extend(set.keys().cloned());
    for d in vary {
        if let Some(p) = &d.path {
            out.insert(p.clone());
        }
        out.extend(d.simplex.iter().flatten().cloned());
        for m in d.group.iter().flatten() {
            known_paths(&m.set, &m.vary, out);
        }
    }
}

/// Checks one value at a field path against the plan (path, type, point in time).
fn check_value(base: &Value, where_: &str, path: &str, value: &Value, out: &mut Vec<Message>) {
    if let Err(e) = crate::fieldpath::set(base, &assignments(&[(path.to_string(), value.clone())])) {
        out.extend(
            e.into_iter()
                .map(|m| msg!(experiment_invalid, path = where_, problem = m)),
        );
    }
}

#[allow(
    clippy::cognitive_complexity,
    reason = "checks per form of a variation (group, values, range, follows), each with its own messages"
)]
fn check_vary(base: &Value, vary: &[Variation], at: &str, known: &BTreeSet<String>, out: &mut Vec<Message>) {
    for (i, d) in vary.iter().enumerate() {
        let here = format!("{at}[{i}]");
        let forms = [d.values.is_some(), d.range.is_some(), d.follows.is_some()]
            .iter()
            .filter(|x| **x)
            .count();
        if d.simplex.is_some() || d.total.is_some() || d.step.is_some() {
            check_simplex(base, d, forms, &here, out);
            continue;
        }
        if let Some(g) = &d.group {
            if d.path.is_some() || forms > 0 || d.offset.is_some() {
                out.push(msg!(experiment_variation_form, path = here));
                continue;
            }
            for (j, m) in g.iter().enumerate() {
                let member = format!("{here}.group[{j}]");
                for (p, v) in &m.set {
                    check_value(base, &format!("{member}.set.{p}"), p, v, out);
                }
                check_vary(base, &m.vary, &format!("{member}.vary"), known, out);
            }
            if g.is_empty() {
                out.push(msg!(experiment_values_empty, path = format!("{here}.group")));
            }
            continue;
        }
        let Some(path) = d.path.as_deref().filter(|_| forms == 1) else {
            out.push(msg!(experiment_variation_form, path = here));
            continue;
        };
        if d.offset.is_some() && d.follows.is_none() {
            out.push(msg!(experiment_variation_form, path = here));
            continue;
        }
        if let Some(values) = &d.values {
            if values.is_empty() {
                out.push(msg!(experiment_values_empty, path = format!("{here}.values")));
            }
            for (j, v) in values.iter().enumerate() {
                check_value(base, &format!("{here}.values[{j}]"), path, v, out);
            }
        }
        if let Some(r) = d.range {
            check_range(base, r, &here, path, out);
        }
        if let Some(f) = &d.follows {
            if !known.contains(f) || f == path {
                out.push(msg!(
                    experiment_follows_unknown,
                    path = format!("{here}.follows"),
                    follows = f.as_str()
                ));
            }
        }
    }
}

/// Checks a range [from, to, step] and its first and last value at the field path `path`.
fn check_range(base: &Value, r @ [from, to, step]: [f64; 3], here: &str, path: &str, out: &mut Vec<Message>) {
    if !(from <= to && step > 0.0 && step.is_finite() && from.is_finite() && to.is_finite()) {
        out.push(msg!(experiment_range_invalid, path = format!("{here}.range")));
    } else {
        for (j, v) in [from, last_step(r)].into_iter().enumerate() {
            check_value(base, &format!("{here}.range[{j}]"), path, &json!(v), out);
        }
    }
}

/// #326: Checks a simplex: only field paths with `total` and `step`, a total above 0 that is a multiple of the step,
/// and the values 0 and `total` at every field path.
fn check_simplex(base: &Value, d: &Variation, forms: usize, here: &str, out: &mut Vec<Message>) {
    let total = d.total.unwrap_or(1.0);
    let paths = d.simplex.as_deref().unwrap_or_default();
    let step_ok = d.step.is_none_or(|step| {
        let n = total / step;
        n.is_finite() && n.round() >= 1.0 && (n - n.round()).abs() <= 1e-9 * n
    });
    let ok = forms == 0
        && d.path.is_none()
        && d.offset.is_none()
        && d.group.is_none()
        && !paths.is_empty()
        && total > 0.0
        && total.is_finite()
        && step_ok;
    if !ok {
        out.push(msg!(experiment_simplex_form, path = here));
        return;
    }
    for (j, p) in paths.iter().enumerate() {
        for v in [0.0, total] {
            check_value(base, &format!("{here}.simplex[{j}]"), p, &json!(v), out);
        }
    }
}

/// Names of the metrics as in the result (`#1`, `#2`, … without a name).
fn metric_names(metrics: &[Metric]) -> Vec<String> {
    metrics
        .iter()
        .enumerate()
        .map(|(i, m)| m.name.clone().unwrap_or_else(|| format!("#{}", i + 1)))
        .collect()
}

fn check_metric_ref(names: &[String], at: &str, name: &str, out: &mut Vec<Message>) {
    if !names.iter().any(|n| n == name) {
        out.push(msg!(
            experiment_metric_unknown,
            path = at,
            metric = name,
            valid = arg(&names.to_vec())
        ));
    }
}

/// Checks the numbers of the budget and of the search.
fn check_budget(exp: &Experiment, out: &mut Vec<Message>) {
    let b = &exp.budget;
    for (k, ok) in [
        ("budget.paths", b.paths > 0),
        ("budget.top", b.top > 0),
        ("budget.confirmPaths", b.confirm_paths > 0),
        ("budget.margin", b.margin >= 0.0 && b.margin.is_finite()),
        ("budget.maxRuns", b.max_runs != Some(0)),
        ("search.generations", exp.search.generations != Some(0)),
    ] {
        if !ok {
            out.push(msg!(experiment_budget_invalid, path = k));
        }
    }
}

/// Checks the content of the experiment against the plan `base` (with the changes `set` applied).
pub(super) fn check(exp: &Experiment, base: &Value, out: &mut Vec<Message>) {
    let mut known = BTreeSet::new();
    known_paths(&exp.set, &exp.vary, &mut known);
    check_vary(base, &exp.vary, "vary", &known, out);
    let names = metric_names(&exp.metrics);
    for (i, n) in names.iter().enumerate() {
        if names[..i].contains(n) {
            out.push(msg!(
                experiment_metric_duplicate,
                path = format!("metrics[{i}].name"),
                metric = n.as_str()
            ));
        }
    }
    for (i, c) in exp.constraints.iter().enumerate() {
        check_metric_ref(&names, &format!("constraints[{i}].metric"), &c.metric, out);
    }
    if let Some(o) = &exp.objective {
        let forms = [
            o.maximize.is_some(),
            o.minimize.is_some(),
            o.weighted.is_some(),
            o.score.is_some(),
        ];
        if forms.iter().filter(|x| **x).count() != 1 {
            out.push(msg!(experiment_objective_form, path = "objective"));
        }
        for (k, m) in [("maximize", &o.maximize), ("minimize", &o.minimize)] {
            if let Some(m) = m {
                check_metric_ref(&names, &format!("objective.{k}"), m, out);
            }
        }
        for (i, w) in o.weighted.iter().flatten().enumerate() {
            check_metric_ref(&names, &format!("objective.weighted[{i}].metric"), &w.metric, out);
        }
        if o.weighted.as_ref().is_some_and(Vec::is_empty) {
            out.push(msg!(experiment_values_empty, path = "objective.weighted"));
        }
    } else if exp.search.method == Method::Pattern {
        out.push(msg!(experiment_pattern_objective, path = "objective"));
    } else if exp.search.method == Method::Cma {
        out.push(msg!(experiment_cma_objective, path = "objective"));
    }
    if exp.search.method == Method::Grid {
        check_grid_steps(&exp.vary, "vary", out);
    }
    check_budget(exp, out);
    if exp.metrics.is_empty() && exp.objective.as_ref().is_none_or(|o| o.score.is_none()) {
        out.push(msg!(experiment_values_empty, path = "metrics"));
    }
}
