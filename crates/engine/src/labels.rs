//! #333/AK5: Labels of the app for field paths, so that the AI names a change in the words of the app
//! («Untergrenze: 95 % → 81 %»).
//!
//! The labels come from the user interface itself: the calls that build an input (`F("wealth.cash", tr("…"))`,
//! `Series(…)`, `Chk(…)`) name the path and the text key; the text is that of the language of the app.

use std::sync::OnceLock;

use serde_json::Value;

/// The scripts of the user interface in the order of loading (#318: `app.js` split per area, see `index.html`).
const APP_JS: &str = concat!(
    include_str!("../../app/ui/app.js"),
    include_str!("../../app/ui/form.js"),
    include_str!("../../app/ui/editor.js"),
    include_str!("../../app/ui/editor-optimize.js"),
    include_str!("../../app/ui/editor-taxes.js"),
    include_str!("../../app/ui/editor-deductions-realestate-scenarios.js"),
    include_str!("../../app/ui/render.js"),
    include_str!("../../app/ui/commands.js"),
    include_str!("../../app/ui/actions.js"),
    include_str!("../../app/ui/settings.js"),
    include_str!("../../app/ui/results.js"),
    include_str!("../../app/ui/results-render.js"),
    include_str!("../../app/ui/compare.js"),
    include_str!("../../app/ui/start.js"),
);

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
/// #349/AK2: a field the app does not show has the label of the hint when opening (`hidden.<path>`); #349/AK4: a
/// choice field the label of its choice ([`CHOICE_FIELDS`]).
/// #433/AK1: without a plan the simulation start of a label («Altersguthaben per Simulationsstart (…)») is left out
/// with its parentheses; [`plan_field_label`] fills it in.
pub fn field_label(language: &str, path: &str) -> Option<String> {
    plan_field_label(language, &Value::Null, path)
}

/// #433/AK1, AK3: the label of a field path as [`field_label`], `{startTxt}` filled with the simulation start of
/// `plan` as the app shows it (MM.YYYY in every language); without a start the parentheses are left out.
/// #433/AK2: `{esc}` (the person of an income, «· Name») likewise with the name of the person or left out.
pub fn plan_field_label(language: &str, plan: &Value, path: &str) -> Option<String> {
    let label = raw_label(language, path)?;
    let label = match start_text(plan) {
        Some(start) => label.replace("{startTxt}", &start),
        None => label.replace(" ({startTxt})", "").replace("{startTxt}", ""),
    };
    let who = usize::from(path.starts_with("partner."));
    let name = plan["household"]["persons"][who]["name"]
        .as_str()
        .filter(|n| !n.trim().is_empty());
    Some(match name {
        Some(name) => label.replace("{esc}", name),
        None => label.replace(" · {esc}", "").replace("{esc}", ""),
    })
}

/// The simulation start of `plan` as the app shows it (`startTxt()` in `app.js`): MM.YYYY.
fn start_text(plan: &Value) -> Option<String> {
    let start = plan["milestones"].as_array()?.iter().find(|m| m["id"] == "start")?;
    milestone_month(plan, start).map(|m| format!("{:02}.{}", m % 12 + 1, m / 12))
}

/// The month of a milestone: its date or the birth of its person plus its age.
fn milestone_month(plan: &Value, m: &Value) -> Option<i64> {
    match m["kind"].as_str() {
        Some("date") => month(m["date"].as_str()?),
        Some("age") => Some(birth(plan, m["person"].as_str())? + (m["years"].as_f64()? * 12.0).round() as i64),
        _ => None,
    }
}

/// The month of birth of the person `id` of `plan`, of the first person without `id`.
fn birth(plan: &Value, id: Option<&str>) -> Option<i64> {
    plan["household"]["persons"]
        .as_array()?
        .iter()
        .find(|p| id.is_none_or(|id| p["id"] == id))
        .and_then(|p| month(p["birth"].as_str()?))
}

/// The label of a field path as the text table holds it (with `{startTxt}`).
fn raw_label(language: &str, path: &str) -> Option<String> {
    let path = path.split('@').next().unwrap_or(path);
    let parts: Vec<&str> = path.split('.').collect();
    if let Some((_, key, _)) = input(&parts) {
        return text(language, key);
    }
    if let Some(key) = OTHER_INPUTS
        .iter()
        .find(|(p, _)| pattern_fits(p, path))
        .map(|(_, k)| *k)
    {
        let property = crate::choices::label(language, "params.property").unwrap_or_default();
        return text(language, key).map(|t| t.replace("{nm}", &property));
    }
    if let Some(label) = custom_rule_label(language, &parts) {
        return Some(label);
    }
    if let Some(h) = crate::hidden::find(path) {
        return text(language, &format!("hidden.{}", h.path));
    }
    let (i, key) = (1..parts.len())
        .rev()
        .find_map(|i| course_key(&parts[..i]).map(|key| (i, key)))?;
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

/// The text key of the label of the course at `parts`: an input `Series(…)` of the app or, #436/AK2, a course the
/// app labels otherwise ([`OTHER_COURSES`]).
fn course_key(parts: &[&str]) -> Option<&'static str> {
    match input(parts) {
        Some((_, key, true)) => Some(key.as_str()),
        _ => {
            let path = parts.join(".");
            OTHER_COURSES
                .contains(&path.as_str())
                .then(|| OTHER_INPUTS.iter().find(|(p, _)| *p == path).map(|(_, k)| *k))
                .flatten()
        }
    }
}

/// #436/AK2: courses of the app among [`OTHER_INPUTS`] (`Series(…)` with a label the app chooses at run time).
const OTHER_COURSES: &[&str] = &["flows.income"];

/// #328/AK1, AK4: the own rule (#323) as the app shows it: a parameter with its name, a tree with the label of its
/// formula.
fn custom_rule_label(language: &str, parts: &[&str]) -> Option<String> {
    match parts {
        ["withdrawal", "custom", "params", name] => {
            text(language, "customRule.paramLabel").map(|t| t.replace("{name}", name))
        }
        ["withdrawal", "custom", tree @ ("budget" | "memory"), ..] => Some(format!(
            "{}: {}",
            text(language, "strat.custom")?,
            text(language, &format!("customRule.{tree}"))?
        )),
        ["withdrawal", "custom", ..] => text(language, "strat.custom"),
        _ => None,
    }
}

/// #349/AK2, AK4: inputs the app builds otherwise than with `F(…)`, `Series(…)` or `Chk(…)` (choice fields as a list
/// of choices, lists, the exceptions of the inflation): field path and text key of the label. `{nm}` in the text
/// stands for the name of a property.
pub const OTHER_INPUTS: &[(&str, &str)] = &[
    ("returns.source", "params.source"),
    ("withdrawal.strategy", "section.withdrawal"),
    ("optimization.goal", "optimize.goal"),
    ("returns.extrapolation.method", "returns.extrapolationTitle"),
    ("returns.strategy.bonds", "strategy.bonds"),
    ("returns.strategy.stocks", "strategy.stocks"),
    ("taxes.location.church", "taxes.church"),
    ("taxes.relocations.*.church", "taxes.church"),
    ("taxes.propertyGain.model", "gain.title"),
    ("realestate.properties.*.taxValue.kind", "realestate.taxValue"),
    (
        "realestate.properties.*.mortgage.tranches.*.periods.*.type",
        "mortgage.type",
    ),
    ("flows.income", "flows.income"),
    ("flows.extras", "infl.extras"),
    ("realestate.properties.*.inflationValue", "infl.value"),
    ("realestate.properties.*.inflationRent", "infl.rent"),
    ("realestate.properties.*.inflationFixCosts", "infl.fixCosts"),
    // #350: points in time of a property (`Ref(…)`) and the affordability (settings of the app)
    ("realestate.properties.*.sell", "realestate.sellFrom"),
    ("realestate.properties.*.buy", "realestate.buyFrom"),
    ("realestate.properties.*.from", "realestate.rentFrom"),
    ("realestate.affordability", "realestate.affordability"),
    ("realestate.affordability.sustainability", "realestate.maxIncomeShare"),
    ("realestate.affordability.imputedRate", "realestate.imputedRate"),
    ("realestate.affordability.fixCosts", "realestate.costs"),
    ("realestate.affordability.maxLoanToValue", "realestate.maxLtv"),
    (
        "realestate.affordability.maxLoanToValueRetired",
        "realestate.maxLtvRetired",
    ),
    ("realestate.affordability.wealthDrawdown", "realestate.drawdown"),
    ("realestate.affordability.wealthDrawdownRate", "realestate.drawdownRate"),
    ("realestate.affordability.saronMargin", "settings.saronMargin"),
    ("realestate.affordability.fixedMargin", "settings.fixedMargin"),
    // #433/AK1: the balances at the simulation start (the app builds the paths of these inputs from a variable)
    ("wealth", "wealth.balances"),
    ("pillar3a.*.balance", "pillar3a.balance"),
    ("realestate.properties.*.worth", "realestate.marketValue"),
    // #436/AK1: the place of residence (the app shows the municipality as a search, the canton as a text)
    ("taxes.location", "taxes.location"),
    ("taxes.location.canton", "taxes.canton"),
    ("taxes.location.municipality", "taxes.municipality"),
    ("taxes.relocations.*.canton", "taxes.canton"),
    ("taxes.relocations.*.municipality", "taxes.municipality"),
    ("realestate.properties.*.canton", "realestate.gainCanton"),
];

/// Whether the path `path` (indices as numbers) matches the pattern `pattern` (`*` for an index).
fn pattern_fits(pattern: &str, path: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (pattern.split('.').collect(), path.split('.').collect());
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(x, y)| x == y || (*x == "*" && (*y == "*" || y.parse::<usize>().is_ok())))
}

/// #349/AK4: label of a value of a choice field in the app (`returns.source`, `bootstrap` → the label of
/// `source.bootstrap`), as `describe` section `choices` names it first.
pub fn choice_label(language: &str, path: &str, value: &str) -> Option<String> {
    let path = path.split('@').next().unwrap_or(path);
    crate::choices::LABELS
        .iter()
        .find(|(p, v, _)| *v == value && pattern_fits(p, path))
        .and_then(|(_, _, keys)| keys.first())
        .and_then(|k| crate::choices::label(language, k))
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

/// A value for the text of a change: shares in percent, numbers in the Swiss format, values of a choice field with
/// their label in the app (#349/AK4). #350/AK1: a reference to a milestone with its name and age, «never» and «after
/// sale» with the label of the app, a month as MM.YYYY; #350/AK2: an object as the list of its fields with label and
/// value, a list as its entries, yes/no for a switch.
/// #436/AK1: a canton or a municipality with its name, an empty text as «–».
fn shown(language: &str, plan: &Value, path: &str, v: &Value, unit: Option<&str>) -> String {
    if let Some(name) = place(path, v) {
        return name;
    }
    match (v, unit) {
        (Value::String(s), _) if s.trim().is_empty() => "–".to_string(),
        (Value::String(s), _) if choice_label(language, path, s).is_some() => {
            choice_label(language, path, s).unwrap_or_default()
        }
        (Value::Number(n), Some("share" | "rate/year")) => {
            let p = n.as_f64().unwrap_or(0.0) * 100.0;
            format!("{} %", trim(p))
        }
        // #432/AK2: an amount the app shows per year and stores per month, as the app shows it
        (Value::Number(n), _) if shown_per_year(path) => trim(n.as_f64().unwrap_or(0.0) * 12.0),
        // #328/AK4: parameters of the own rule are free numbers, shown as the app shows them (up to 6 decimals)
        (Value::Number(n), _) if path.starts_with("withdrawal.custom.params.") => trim_to(n.as_f64().unwrap_or(0.0), 6),
        (Value::Number(n), _) => trim(n.as_f64().unwrap_or(0.0)),
        (Value::Null, _) => "–".to_string(),
        (Value::Bool(b), _) => {
            text(language, if *b { "common.yes" } else { "common.no" }).unwrap_or_else(|| b.to_string())
        }
        (Value::String(s), _) if is_free_text(path) => s.clone(),
        (Value::String(s), _) => reference(language, plan, s).unwrap_or_else(|| s.clone()),
        (Value::Object(o), _) if is_course(path) && o.get("mode").and_then(Value::as_str) == Some("const") => {
            let p = format!("{path}.value");
            shown(language, plan, &p, &o["value"], unit.or_else(|| self::unit(&p)))
        }
        (Value::Object(o), _) => {
            let own = plan_field_label(language, plan, path);
            o.iter()
                .map(|(k, x)| {
                    let p = format!("{path}.{k}");
                    let name = plan_field_label(language, plan, &p)
                        .filter(|l| Some(l) != own.as_ref())
                        .unwrap_or_else(|| k.clone());
                    format!("{name}: {}", nested(language, plan, &p, x))
                })
                .collect::<Vec<_>>()
                .join(", ")
        }
        (Value::Array(a), _) => a
            .iter()
            .enumerate()
            .map(|(i, x)| nested(language, plan, &format!("{path}.{i}"), x))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

/// A value inside an object or a list: an object or a list in parentheses.
fn nested(language: &str, plan: &Value, path: &str, v: &Value) -> String {
    let s = shown(language, plan, path, v, unit(path));
    match v {
        Value::Object(_) | Value::Array(_) if !s.is_empty() => format!("({s})"),
        _ => s,
    }
}

/// #432/AK2: whether the field is an income the app shows per year and stores per month (`chfyear`): the constant
/// value, a row or a point of the course.
fn shown_per_year(path: &str) -> bool {
    let parts: Vec<&str> = path.split('.').collect();
    matches!(
        parts[..],
        ["flows" | "partner", "income"]
            | ["flows" | "partner", "income", "value"]
            | ["flows" | "partner", "income", "rows" | "points", _, "value"]
    )
}

/// Whether the field holds a text the user enters freely (never a reference).
fn is_free_text(path: &str) -> bool {
    matches!(path.rsplit('.').next(), Some("name" | "label"))
}

/// Whether the field is a course of the app (`Series(…)`).
fn is_course(path: &str) -> bool {
    let parts: Vec<&str> = path.split('.').collect();
    course_key(&parts).is_some()
}

/// #436/AK1, AK4: a canton or a municipality as the app shows it: the canton with its name, the municipality with its
/// name (a number without a name in the tax data as the number); `None` for any other field.
fn place(path: &str, v: &Value) -> Option<String> {
    let field = path.rsplit('.').next()?;
    let location = ["taxes.location.", "taxes.relocations.", "realestate.properties."]
        .iter()
        .any(|p| path.starts_with(p));
    let data = crate::taxdata::builtin();
    match (field, v) {
        _ if !location => None,
        ("canton", Value::String(id)) if !id.is_empty() => {
            Some(data.canton(id).map_or_else(|| id.clone(), |c| c.name.clone()))
        }
        ("municipality", Value::Number(n)) => {
            let name = n.as_u64().and_then(|b| data.municipality(u32::try_from(b).ok()?));
            Some(name.map_or_else(|| n.to_string(), |m| m.1.clone()))
        }
        _ => None,
    }
}

/// #350/AK1: a point in time as the app names it in its choice (`Ref`): «nie», «nach Verkauf (von …)», a milestone
/// with its name and the age of the first person («Meilenstein 6 (Alter 85)»), a month as MM.YYYY; `None` for any
/// other text.
fn reference(language: &str, plan: &Value, s: &str) -> Option<String> {
    let label = |key: &str| crate::choices::label(language, key);
    match s {
        "never" => return label("ref.never"),
        "afterSale" => return label("ref.afterSale"),
        _ => {}
    }
    if let Some(id) = s.strip_prefix("afterSale:") {
        let name = plan["realestate"]["properties"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| p["id"] == id)
            .and_then(|p| p["name"].as_str())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or("?");
        return label("ref.afterSaleOf").map(|t| t.replace("{propById}", name));
    }
    if let Some(m) = month(s) {
        return Some(format!("{:02}.{}", m % 12 + 1, m / 12));
    }
    let list = plan["milestones"].as_array();
    let found = list.into_iter().flatten().enumerate().find(|(_, m)| m["id"] == s);
    let fixed = FIXED_MILESTONES.contains(&s);
    let name = match found {
        _ if fixed => label(&format!("milestone.{s}"))?,
        Some((_, m)) if m["name"].as_str().is_some_and(|n| !n.trim().is_empty()) => {
            m["name"].as_str().unwrap_or_default().to_string()
        }
        Some((i, _)) => format!("{} {}", label("ref.milestone")?, i + 1),
        None => return None,
    };
    let at = found.and_then(|(_, m)| milestone_month(plan, m));
    Some(match at.zip(birth(plan, None)) {
        Some((at, b)) => sentence(
            language,
            "ai.milestone",
            &[
                ("name", &name),
                ("age", &trim((((at - b) as f64) / 12.0 * 10.0).round() / 10.0)),
            ],
        ),
        None => name,
    })
}

/// Fixed milestones: they store no name, the app takes it from the text table by the id (#170/AK8).
const FIXED_MILESTONES: &[&str] = &["start", "end", "retire", "ahv", "retire2", "ahv2"];

/// A month `YYYY-MM` as months since the year 0.
fn month(s: &str) -> Option<i64> {
    let (y, m) = s.split_once('-')?;
    let ok = y.len() == 4 && m.len() == 2 && s.bytes().filter(u8::is_ascii_digit).count() == 6;
    let (y, m): (i64, i64) = (y.parse().ok()?, m.parse().ok()?);
    (ok && (1..=12).contains(&m)).then_some(y * 12 + m - 1)
}

/// Up to two decimals, without trailing zeros, thousands with «'».
fn trim(x: f64) -> String {
    trim_to(x, 2)
}

/// A number with at most `places` decimals, trailing zeros removed, thousands with «'».
fn trim_to(x: f64, places: usize) -> String {
    let s = format!("{x:.places$}");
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
/// `plan` gives the milestones and properties a value may refer to (#350/AK3).
pub fn change_text(language: &str, plan: &Value, path: &str, old: &Value, new: &Value) -> String {
    let u = unit(path);
    let name = plan_field_label(language, plan, path).unwrap_or_else(|| path.to_string());
    format!(
        "{name}: {} → {}",
        shown(language, plan, path, old, u),
        shown(language, plan, path, new, u)
    )
}

/// #349/AK3: a value of a field in the words of the app: «Untergrenze: 95 %», a choice with the label of the
/// value.
/// `plan` gives the milestones and properties a value may refer to (#350/AK1).
pub fn setting_text(language: &str, plan: &Value, path: &str, value: &Value) -> String {
    let path = path.split('@').next().unwrap_or(path);
    let name = plan_field_label(language, plan, path).unwrap_or_else(|| path.to_string());
    format!("{name}: {}", shown(language, plan, path, value, unit(path)))
}

/// A sentence of the text tables with its placeholders `{name}` filled in.
fn sentence(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut t = crate::choices::label(language, key).unwrap_or_else(|| key.to_string());
    for (name, value) in values {
        t = t.replace(&format!("{{{name}}}"), value);
    }
    t
}

/// The labels of the fields of the app named in `instead` of a field the app does not show (#333/AK1), joined with
/// «, »; the text itself if it names none.
fn instead_labels(language: &str, plan: &Value, instead: &str) -> String {
    let mut out: Vec<String> = vec![];
    for word in instead.split([' ', ',', '(', ')']).filter(|w| w.contains('.')) {
        if let Some(label) = plan_field_label(language, plan, word).filter(|l| !out.contains(l)) {
            out.push(label);
        }
    }
    if out.is_empty() {
        instead.to_string()
    } else {
        out.join(", ")
    }
}

/// #349/AK1–AK3: a setting of a variant in the words of the app. A field the app shows: «Untergrenze: 95 %». A field
/// the app does not show (#333/AK1): with `translated` (the changes of the translation into fields the app shows, as
/// texts) «Faktor …: 0.85 entspricht Untergrenze: 95 % → 81 %; …»; without a translation the fields of the app to
/// change instead, or that the program sets it.
pub fn variant_setting_text(
    language: &str,
    plan: &Value,
    path: &str,
    value: &Value,
    translated: Option<&[String]>,
) -> String {
    let setting = setting_text(language, plan, path, value);
    let Some(h) = crate::hidden::find(path) else {
        return setting;
    };
    match (translated, h.instead) {
        (Some([]), _) => sentence(language, "ai.setting_unchanged", &[("setting", &setting)]),
        (Some(changes), _) => sentence(
            language,
            "ai.setting_translated",
            &[("setting", &setting), ("changes", &changes.join("; "))],
        ),
        (None, Some(instead)) => sentence(
            language,
            "ai.setting_instead",
            &[
                ("setting", &setting),
                ("instead", &instead_labels(language, plan, instead)),
            ],
        ),
        (None, None) => sentence(language, "ai.setting_program", &[("setting", &setting)]),
    }
}

#[cfg(test)]
mod tests;
