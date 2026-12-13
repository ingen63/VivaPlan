//! #210: Reading tools for plans: open, read, schema, check.

use super::*;

/// The tools that read and check plans.
pub(crate) fn plan_tools() -> Vec<Value> {
    vec![
    tool(
        "plan_open",
        "Open a plan",
        "Opens a VivaPlan project file (.vplan or an older .rplan) as a working copy in memory, brought up to the current \
         format, and returns its id (p1, …) with an overview without values: period, number of persons and properties, \
         notes of the update, number of check messages. Only the named file is read; folders are not searched. \
         If the user released plan folders, only files inside them are opened. \
         With new: true an empty plan without a file is opened, as «New» in the app: use it when the user wants to \
         compute with their own figures and has no file; the answer lists the missing inputs, ask the user for them \
         and never invent values. With example: true the example plan is opened, only to try out or demonstrate \
         VivaPlan; never compute the user's own situation with its values.",
        json!({
            "path": { "type": "string", "description": "Path of the file (.vplan or .rplan); ~/ stands for the home folder." },
            "new": { "type": "boolean", "description": "Open a new, empty plan without a file (for the user's own figures)." },
            "example": { "type": "boolean", "description": "Open the example plan (only to try out or demonstrate)." },
        }),
        &[],
    ),
    tool(
        "plan_get",
        "Read part of a plan",
        "Reads the values of a section of an open plan (e.g. household, flows, wealth, pension, realestate, taxes, \
         returns, withdrawal, scenarios) or of a single field by field path as in the check messages \
         (household.persons.0.birth). Without section and path: the list of sections with their size. Shares are \
         fractions (0.05 = 5 %), amounts in the currency of the plan, per month or per year as the unit of the field in \
         describe (section fields) says.",
        json!({
            "plan": { "type": "string", "description": "Id of the open plan (p1, …)." },
            "section": { "type": "string", "description": "Top-level section of the plan." },
            "path": { "type": "string", "description": "Field path, dot separated, list entries by number from 0." },
        }),
        &["plan"],
    ),
    tool(
        "plan_schema",
        "Structure of the project file",
        "Looks up the structure of the project file (JSON Schema with descriptions). Without arguments the sections \
         with their description; with section the part of the schema with the definitions it uses; with definition a \
         single definition. Units and the meaning of the fields in short: describe with section fields.",
        json!({
            "section": { "type": "string", "description": "Top-level section of the plan." },
            "definition": { "type": "string", "description": "Name of a definition of the schema (e.g. Person)." },
        }),
        &[],
    ),
    tool(
        "plan_validate",
        "Check a plan",
        "Checks an open plan as the app does: messages with severity (error, warning, info), section, field path and text. \
         A plan with errors cannot be computed.",
        json!({ "plan": { "type": "string", "description": "Id of the open plan (p1, …)." } }),
        &["plan"],
    ),
    ]
}

/// #269/AK2: Inputs a new plan needs from the user, with the field path, while they are still empty (0 or no text).
/// #432/AK1: an amount names the unit of its field as `describe` lists it (per month, per year).
pub(crate) const NEEDED: &[(&str, &str)] = &[
    (
        "household.persons.0.name",
        "Name or neutral label of the person (any label, e.g. «Person 1»)",
    ),
    (
        "flows.income",
        "Net earned income per month until retirement (the app shows the annual amount)",
    ),
    ("flows.spending", "Living costs per month (housing included)"),
    ("wealth.stocks", "Wealth today in shares"),
    ("wealth.bonds", "Wealth today in bonds"),
    ("wealth.cash", "Wealth today in cash and accounts"),
    (
        "pension.pk.capital",
        "Pension fund: retirement capital today (0 without a pension fund)",
    ),
    (
        "pension.pk.contribution",
        "Pension fund: savings credits per month until retirement",
    ),
    (
        "pension.ahv.monthly",
        "AHV: expected pension per month (individual account statement or estimate)",
    ),
    // #272/AK4: new plans calculate with the place of residence, the municipality is the only input of the taxes
    (
        "taxes.location.municipality",
        "Municipality of residence for the taxes: BFS number, with its canton in taxes.location.canton",
    ),
];

/// #269/AK2: Values of a new plan that are assumptions, to confirm with the user.
pub(crate) const ASSUMED: &[(&str, &str)] = &[
    (
        "household.persons.0.birth",
        "Month of birth (assumed: 60 years before the start)",
    ),
    (
        "milestones.1.years",
        "Age at retirement and pension fund payout (assumed: 65)",
    ),
    (
        "milestones.2.years",
        "Age at the start of the AHV pension (assumed: 65)",
    ),
    ("milestones.3.years", "Age at the end of the plan (assumed: 95)"),
    (
        "taxes",
        "Taxes (assumed: no church tax, standard deductions of the canton until and from retirement, pillar 3a \
         deduction, tariffs with inflation, taxable yield 2 % stocks and 1 % bonds)",
    ),
];

/// Whether a value of a new plan is still empty: 0, an empty text or a constant course with the value 0.
pub(crate) fn empty_input(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(t)) => t.trim().is_empty(),
        Some(Value::Object(o)) => o.get("mode").and_then(Value::as_str) == Some("const") && empty_input(o.get("value")),
        Some(_) => false,
    }
}

/// #269/AK2: What the answer of `plan_open` with `new: true` asks the AI to collect from the user.
pub(crate) fn missing_inputs(plan: &Value) -> Value {
    let entry = |(path, ask): &(&str, &str)| json!({ "path": path, "ask": ask });
    let missing: Vec<Value> = NEEDED
        .iter()
        .filter(|(path, _)| empty_input(at_path(plan, path)))
        .map(entry)
        .collect();
    json!({
        "missing": missing,
        "assumed": ASSUMED.iter().map(entry).collect::<Vec<_>>(),
        "alsoAsk": "Partner, pillar 3a accounts, real estate and one-off expenses: add them only if the user has them.",
    })
}

#[allow(
    clippy::too_many_lines,
    reason = "dispatcher: one branch per way of opening (file, example, new), then the answer with checks and notes"
)]
pub(crate) fn plan_open(s: &mut Session, args: &Value) -> Outcome {
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    let (example, new) = (flag("example"), flag("new"));
    if new && (example || arg(args, "path").is_some()) {
        return Err("new: true opens an empty plan without a file; give it without path and example".into());
    }
    let (file, raw, stamp) = match (arg(args, "path"), example) {
        _ if new => (None, s.call("blank_plan", &json!({}), None)?, None),
        (Some(_), true) => return Err("Give either path or example: true, not both".into()),
        (None, false) => {
            return Err(
                "Give the path of a plan (.vplan or .rplan), new: true for an empty plan or example: true".into(),
            )
        }
        (None, true) => (None, s.call("example_plan", &json!({}), None)?, None),
        (Some(p), false) => {
            let path = crate::mcp::with_home(p, s.home.as_deref());
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if ext != "vplan" && ext != "rplan" {
                return Err("Only project files ending in .vplan or .rplan are opened".into());
            }
            let path = if path.is_absolute() {
                path
            } else {
                std::env::current_dir().map_err(|e| e.to_string())?.join(path)
            };
            let path = s.readable(&path)?;
            // #212: the state before reading; a change in between only makes plan_save more careful (rule 4).
            let stamp = Stamp::of(&path);
            let plan = engine::api::read_plan(&path).map_err(|e| e.message().text().to_string())?;
            (Some(path), plan, stamp)
        }
    };
    let up = s.call("upgrade_plan", &json!({ "plan": raw }), file.as_deref())?;
    let plan = up["plan"].clone();
    let notes: Vec<Value> = up["notes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|n| n["text"].clone())
        .collect();
    let issues = s.call("validate", &json!({ "plan": s.with_settings(&plan) }), file.as_deref())?;
    let count = |sev: &str| {
        issues
            .as_array()
            .map_or(0, |a| a.iter().filter(|i| i["severity"] == sev).count())
    };
    let overview = overview(&plan);
    let name = if s.names {
        plan["project"]["name"].clone()
    } else {
        neutral_plan(&plan)["project"]["name"].clone()
    };
    let missing = new.then(|| missing_inputs(&plan));
    s.add_plan(file, plan, stamp);
    let p = s.plans.last_mut().expect("just added");
    p.blank = new;
    let mut out = json!({
        "plan": p.id,
        "file": p.file_name(),
        "name": name,
    });
    let o = out.as_object_mut().expect("object");
    o.extend(overview.as_object().expect("object").clone());
    o.insert("updateNotes".into(), Value::Array(notes));
    o.insert(
        "checks".into(),
        json!({ "errors": count("error"), "warnings": count("warning"), "infos": count("info") }),
    );
    if let Some(m) = missing {
        o.extend(m.as_object().expect("object").clone());
        o.insert(
            "next".into(),
            json!(
                "Ask the user for the missing inputs and confirm the assumed ones; never invent values or take them from \
                 the example plan. Enter the answers with plan_set, check with plan_validate, save with plan_save and a \
                 file name such as `My plan.vplan`: it is saved in the first released plan folder"
            ),
        );
    } else {
        o.insert(
            "next".into(),
            json!(
                "plan_get for the values of a section, plan_validate for the messages, describe for what can be measured"
            ),
        );
    }
    if !s.notice_shown {
        s.notice_shown = true;
        o.insert("privacy".into(), json!(PRIVACY_NOTE));
        o.insert("disclaimer".into(), json!(full_disclaimer()));
    }
    Ok(Answer::data(out))
}

/// Overview of a plan without values: period, counts, sources.
pub(crate) fn overview(plan: &Value) -> Value {
    let len = |v: &Value| v.as_array().map_or(0, Vec::len);
    let period = serde_json::from_value::<engine::model::Plan>(plan.clone())
        .ok()
        .and_then(|p| engine::resolve::Resolver::new(&p).ok())
        .and_then(|r| Some(json!({ "start": r.milestone("start").ok()?, "end": r.milestone("end").ok()? })));
    json!({
        "currency": plan["project"]["currency"],
        "period": period,
        "persons": len(&plan["household"]["persons"]),
        "partner": plan.get("partner").is_some_and(|p| !p.is_null()),
        "properties": len(&plan["realestate"]["properties"]),
        "pillar3aAccounts": len(&plan["pillar3a"]),
        "oneOffExpenses": len(&plan["flows"]["extras"]),
        "milestones": len(&plan["milestones"]),
        "variations": len(&plan["scenarios"]["sweeps"]),
        "returnSource": plan["returns"]["source"],
        "withdrawalStrategy": plan["withdrawal"]["strategy"],
        "sections": plan.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default(),
    })
}

/// Value at a dot separated field path (`household.persons.0.birth`).
pub(crate) fn at_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, seg| match v {
        Value::Object(o) => o.get(seg),
        Value::Array(a) => a.get(seg.parse::<usize>().ok()?),
        _ => None,
    })
}

pub(crate) fn plan_get(s: &mut Session, args: &Value) -> Outcome {
    let p = s.plan(arg(args, "plan").unwrap_or_default())?;
    let plan = if s.names { p.plan.clone() } else { neutral_plan(&p.plan) };
    let sections = || {
        plan.as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>())
            .unwrap_or_default()
    };
    match (arg(args, "section"), arg(args, "path")) {
        (Some(_), Some(_)) => Err("Give either section or path, not both".into()),
        (None, None) => {
            let list: Vec<Value> = plan
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| json!({ "section": k, "characters": v.to_string().chars().count() }))
                .collect();
            Ok(Answer::data(json!({
                "plan": p.id,
                "sections": list,
                "next": "plan_get with section or path",
            })))
        }
        (Some(sec), None) => match plan.get(sec) {
            Some(v) => Ok(Answer::data(json!({ "plan": p.id, "section": sec, "value": v }))),
            None => Err(format!("Unknown section {sec}; sections: {}", sections().join(", "))),
        },
        (None, Some(path)) => match at_path(&plan, path) {
            Some(v) => Ok(Answer::data(json!({ "plan": p.id, "path": path, "value": v }))),
            None => Err(format!(
                "Field path {path} does not exist in plan {}; plan_get with a section shows its fields, plan_schema the possible ones",
                p.id
            )),
        },
    }
}

pub(crate) fn schema() -> Value {
    serde_json::from_str(&engine::schema_json()).expect("schema is JSON")
}

/// Names of the definitions a part of the schema refers to (`#/definitions/<name>`).
pub(crate) fn refs(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            if let Some(name) = o
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|r| r.strip_prefix("#/definitions/"))
            {
                if !out.iter().any(|n| n == name) {
                    out.push(name.to_string());
                }
            }
            o.values().for_each(|x| refs(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| refs(x, out)),
        _ => {}
    }
}

/// Part of the schema that still fits easily in one answer.
pub(crate) const SCHEMA_BUDGET: usize = crate::mcp::MAX_CHARS * 3 / 4;

#[allow(
    clippy::too_many_lines,
    reason = "dispatcher: one branch per request (overview, section, definition), each within the size limit"
)]
pub(crate) fn plan_schema(args: &Value) -> Outcome {
    let schema = schema();
    let defs = &schema["definitions"];
    let props = schema["properties"].as_object().expect("properties");
    match (arg(args, "section"), arg(args, "definition")) {
        (Some(_), Some(_)) => Err("Give either section or definition, not both".into()),
        (None, None) => {
            let list: Map<String, Value> = props
                .iter()
                .map(|(k, v)| {
                    let mut names = Vec::new();
                    refs(v, &mut names);
                    let desc = v
                        .get("description")
                        .or_else(|| names.first().and_then(|n| defs[n].get("description")))
                        .cloned()
                        .unwrap_or(Value::Null);
                    (k.clone(), desc)
                })
                .collect();
            Ok(Answer::data(json!({
                "sections": list,
                "next": "plan_schema with section or definition; describe with section fields for units",
            })))
        }
        (None, Some(d)) => match defs.get(d) {
            Some(v) => Ok(Answer::data(json!({ "definition": d, "schema": v }))),
            None => {
                let names: Vec<&String> = defs.as_object().expect("definitions").keys().collect();
                Err(format!(
                    "Unknown definition {d}; definitions: {}",
                    names.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")
                ))
            }
        },
        (Some(sec), None) => {
            let Some(part) = props.get(sec) else {
                let names: Vec<&str> = props.keys().map(String::as_str).collect();
                return Err(format!("Unknown section {sec}; sections: {}", names.join(", ")));
            };
            // All definitions the section uses, also indirectly.
            let mut names = Vec::new();
            refs(part, &mut names);
            let mut i = 0;
            while i < names.len() {
                let mut more = Vec::new();
                refs(&defs[&names[i]], &mut more);
                for n in more {
                    if !names.contains(&n) {
                        names.push(n);
                    }
                }
                i += 1;
            }
            let all: Map<String, Value> = names.iter().map(|n| (n.clone(), defs[n].clone())).collect();
            if Value::Object(all.clone()).to_string().chars().count() <= SCHEMA_BUDGET {
                return Ok(Answer::data(
                    json!({ "section": sec, "schema": part, "definitions": all }),
                ));
            }
            // Too large: the directly used definitions, the others by name.
            let mut direct = Vec::new();
            refs(part, &mut direct);
            let shown: Map<String, Value> = direct.iter().map(|n| (n.clone(), defs[n].clone())).collect();
            let rest: Vec<&String> = names.iter().filter(|n| !direct.contains(n)).collect();
            Ok(Answer::data(json!({
                "section": sec,
                "schema": part,
                "definitions": shown,
                "moreDefinitions": rest,
                "next": "plan_schema with definition for the further definitions",
            })))
        }
    }
}

pub(crate) fn plan_validate(s: &mut Session, args: &Value) -> Outcome {
    let p = s.plan(arg(args, "plan").unwrap_or_default())?;
    let issues = s.call(
        "validate",
        &json!({ "plan": s.with_settings(&p.plan) }),
        p.file.as_deref(),
    )?;
    let list: Vec<Value> = issues
        .as_array()
        .into_iter()
        .flatten()
        .map(|i| {
            json!({
                "severity": i["severity"],
                "section": i["section"],
                "field": i["field"],
                "code": i["code"],
                "text": i["message"],
            })
        })
        .collect();
    let count = |sev: &str| list.iter().filter(|i| i["severity"] == sev).count();
    Ok(Answer::data(json!({
        "plan": p.id,
        "errors": count("error"),
        "warnings": count("warning"),
        "infos": count("info"),
        "messages": list,
    })))
}
