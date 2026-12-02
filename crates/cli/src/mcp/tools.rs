//! #210: Reading tools of the MCP server: open, read, look up and check plans, results of the session, data library and
//! the catalog for AIs (`describe`). Thin layer: check the arguments, call the engine through `dispatch::call`, shape
//! the answer. The computing tools are in `compute.rs` (#211), changing and saving in `edit.rs` (#212).

use std::path::Path;

use serde_json::{json, Map, Value};

use super::privacy::neutral_plan;
use super::session::{Session, Stamp};

/// Answer of a tool before names, paths and size are handled.
#[derive(Debug)]
pub(crate) struct Answer {
    pub(crate) data: Value,
    /// Answer with results: ends with the disclaimer (AK6).
    pub(crate) results: bool,
}

impl Answer {
    pub(crate) fn data(data: Value) -> Self {
        Answer { data, results: false }
    }
    pub(crate) fn results(data: Value) -> Self {
        Answer { data, results: true }
    }
}

/// Error of a tool: comes back as a tool result with `isError`, so that the AI can correct the call.
pub(crate) type Outcome = Result<Answer, String>;

/// Hints of the protocol: the tools of #210 only read and touch nothing outside the computer (#212 changes the hints of
/// its tools).
fn read_only() -> Value {
    json!({ "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false })
}

pub(crate) fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        },
        "annotations": read_only(),
    })
}

const VIEWS: &[&str] = &["summary", "yearly", "events", "bands", "variations"];

/// The tool list of `tools/list`.
pub(crate) fn list() -> Vec<Value> {
    let mut list = vec![describe_tool()];
    list.extend(plan_tools());
    list.extend(result_tools());
    list.extend(super::compute::list());
    list.extend(super::edit::list());
    list
}

/// The tool `describe`.
fn describe_tool() -> Value {
    let sections: Vec<&str> = engine::describe::Section::ALL.iter().map(|s| s.name()).collect();
    tool(
        "describe",
        "Catalog for AIs",
        "What VivaPlan can change, vary and measure: field paths with units, forms of time series, state variables, \
         metric building blocks, experiment format, examples, measured computing time and limits; section choices \
         explains every value of a choice field with its label in the app. Without section a compact overview of \
         the other sections; read the section you need. With plan the computing time is measured on that plan.",
        json!({
            "section": { "type": "string", "enum": sections, "description": "Part of the catalog; without: all sections." },
            "plan": { "type": "string", "description": "Id of an open plan (p1, …) to measure the computing time on." },
        }),
        &[],
    )
}

/// The tools that read and check plans.
fn plan_tools() -> Vec<Value> {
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
         fractions (0.05 = 5 %), amounts are per year in the currency of the plan unless the field says otherwise.",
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

/// The tools for the results of the session and the data library.
fn result_tools() -> Vec<Value> {
    vec![
    tool(
        "result_list",
        "Results of the session",
        "Lists the results computed in this session: id (r1, …), plan, tool, number of runs, main key figure. \
         Results stay only in the memory of the server; the results of the desktop app are separate.",
        json!({}),
        &[],
    ),
    tool(
        "result_get",
        "Details of a result",
        "Details of a result of the session. view: summary (key figures and the result in words, default), yearly \
         (one row per calendar year, nominal or real), events (events of the run), bands (wealth per year at the \
         percentiles over all runs), variations (key figures per combination of the variations). With several runs \
         percentile picks the run for yearly and events (0 worst, 1, 5, 50, 95, 99; default 50); the runs of the \
         percentiles are ordered by the nominal end wealth, with real by the end wealth in today's purchasing power \
         (the run of a percentile may differ). from and to limit the calendar years.",
        json!({
            "result": { "type": "string", "description": "Id of the result (r1, …)." },
            "view": { "type": "string", "enum": VIEWS },
            "percentile": { "type": "integer", "enum": [0, 1, 5, 50, 95, 99] },
            "real": { "type": "boolean", "description": "Values in today's purchasing power instead of nominal (yearly, bands); yearly and events take the run of the percentile in the real order." },
            "from": { "type": "integer", "description": "First calendar year." },
            "to": { "type": "integer", "description": "Last calendar year." },
        }),
        &["result"],
    ),
    tool(
        "library_list",
        "Data library",
        "Time series of the data library of the app (folder «Zeitreihen» of its data folder): file, currency, period, \
         monthly or yearly, average returns of stocks and bonds and inflation. Plans refer to them as library:<file>.",
        json!({}),
        &[],
    ),
    ]
}

/// #212/AK3: The tool list of the session: with `--read-only` without the tool that writes files.
pub(crate) fn listed(s: &Session) -> Vec<Value> {
    list()
        .into_iter()
        .filter(|t| !(s.read_only && t["name"] == "plan_save"))
        .collect()
}

/// The arguments of a call to the tool `name`, checked against its schema (`{}` if missing); `None` for an unknown
/// tool (an error of the protocol).
pub(crate) fn checked(name: &str, args: &Value) -> Option<Result<Value, String>> {
    let args = match args {
        Value::Null => Value::Object(Map::new()),
        a => a.clone(),
    };
    let known = list().into_iter().find(|t| t["name"] == name)?;
    Some(check_args(&known, &args).map(|()| args))
}

/// Answers a call of a reading or changing tool; `None` for an unknown tool (an error of the protocol).
pub(crate) fn call(s: &mut Session, name: &str, args: &Value) -> Option<Outcome> {
    if s.read_only && name == "plan_save" {
        return None;
    }
    let args = match checked(name, args)? {
        Ok(a) => a,
        Err(e) => return Some(Err(e)),
    };
    let args = &args;
    Some(match name {
        "describe" => describe(s, args),
        "plan_open" => plan_open(s, args),
        "plan_get" => plan_get(s, args),
        "plan_schema" => plan_schema(args),
        "plan_validate" => plan_validate(s, args),
        "result_list" => Ok(result_list(s)),
        "result_get" => result_get(s, args),
        "library_list" => library_list(s),
        "plan_set" | "plan_changes" | "plan_undo" | "plan_apply" => super::edit::call(s, name, args),
        "plan_save" => Err("plan_save asks the user first; the server handles it".into()),
        _ => Err(format!(
            "The tool {name} computes; the server starts it in its own thread"
        )),
    })
}

/// Unknown arguments and wrong types are errors the AI can correct.
fn check_args(tool: &Value, args: &Value) -> Result<(), String> {
    let Some(given) = args.as_object() else {
        return Err("The arguments must be an object".into());
    };
    let props = tool["inputSchema"]["properties"].as_object().expect("schema");
    for (k, v) in given {
        let Some(p) = props.get(k) else {
            let known: Vec<&str> = props.keys().map(String::as_str).collect();
            return Err(format!("Unknown argument {k}; arguments: {}", known.join(", ")));
        };
        let ok = match p["type"].as_str() {
            Some("string") => v.is_string(),
            Some("boolean") => v.is_boolean(),
            Some("integer") => v.is_i64(),
            Some("object") => v.is_object(),
            Some("array") => v.is_array(),
            _ => true,
        };
        if !ok {
            return Err(format!(
                "Argument {k} must be of type {}",
                p["type"].as_str().unwrap_or("?")
            ));
        }
        if let Some(allowed) = p["enum"].as_array().filter(|a| !a.contains(v)) {
            let list: Vec<String> = allowed.iter().map(|a| a.to_string().replace('"', "")).collect();
            return Err(format!("Argument {k}: {v} is not one of {}", list.join(", ")));
        }
    }
    for r in tool["inputSchema"]["required"].as_array().into_iter().flatten() {
        let r = r.as_str().expect("name");
        if !given.contains_key(r) {
            return Err(format!("Argument {r} missing"));
        }
    }
    Ok(())
}

pub(crate) fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

// ---------------------------------------------------------------------------------------------------------------------
// Plans

/// First answer of `plan_open` in a session: data leaves the computer only through the AI the user connected.
pub(crate) const PRIVACY_NOTE: &str = "The data you query through VivaPlan becomes part of the conversation with your AI \
     and is processed by its provider. VivaPlan itself transfers nothing; with a local model nothing leaves this computer. \
     Names are replaced by neutral ones and answers name only file names.";

/// Full disclaimer of the app (English text of the user interface, #61).
pub(crate) fn full_disclaimer() -> String {
    let en: Value = serde_json::from_str(include_str!("../../../app/ui/i18n/en.json")).expect("valid JSON");
    en["disclaimer.short"]
        .as_str()
        .expect("text of the disclaimer")
        .to_string()
}

/// #269/AK2: Inputs a new plan needs from the user, with the field path, while they are still empty (0 or no text).
const NEEDED: &[(&str, &str)] = &[
    (
        "household.persons.0.name",
        "Name or neutral label of the person (any label, e.g. «Person 1»)",
    ),
    ("flows.income", "Net earned income per year until retirement"),
    ("flows.spending", "Living costs per year (housing included)"),
    ("wealth.stocks", "Wealth today in shares"),
    ("wealth.bonds", "Wealth today in bonds"),
    ("wealth.cash", "Wealth today in cash and accounts"),
    (
        "pension.pk.capital",
        "Pension fund: retirement capital today (0 without a pension fund)",
    ),
    (
        "pension.pk.contribution",
        "Pension fund: savings credits per year until retirement",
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
const ASSUMED: &[(&str, &str)] = &[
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
fn empty_input(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(t)) => t.trim().is_empty(),
        Some(Value::Object(o)) => o.get("mode").and_then(Value::as_str) == Some("const") && empty_input(o.get("value")),
        Some(_) => false,
    }
}

/// #269/AK2: What the answer of `plan_open` with `new: true` asks the AI to collect from the user.
fn missing_inputs(plan: &Value) -> Value {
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

#[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
fn plan_open(s: &mut Session, args: &Value) -> Outcome {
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
            let path = super::with_home(p, s.home.as_deref());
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
fn overview(plan: &Value) -> Value {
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
fn at_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, seg| match v {
        Value::Object(o) => o.get(seg),
        Value::Array(a) => a.get(seg.parse::<usize>().ok()?),
        _ => None,
    })
}

fn plan_get(s: &mut Session, args: &Value) -> Outcome {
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

fn schema() -> Value {
    serde_json::from_str(&engine::schema_json()).expect("schema is JSON")
}

/// Names of the definitions a part of the schema refers to (`#/definitions/<name>`).
fn refs(v: &Value, out: &mut Vec<String>) {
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
const SCHEMA_BUDGET: usize = super::MAX_CHARS * 3 / 4;

#[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
fn plan_schema(args: &Value) -> Outcome {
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

fn plan_validate(s: &mut Session, args: &Value) -> Outcome {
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

fn library_list(s: &mut Session) -> Outcome {
    if s.data.library().is_none() {
        return Ok(Answer::data(json!({
            "entries": [],
            "note": "No data library found (data folder of the app missing); the engine uses its built-in series.",
        })));
    }
    let out = s.call("library_list", &json!({}), None)?;
    let entries: Vec<Value> = out["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| match (&e["info"], &e["error"]) {
            (Value::Object(i), _) => json!({
                "file": e["file"],
                "reference": format!("library:{}", e["file"].as_str().unwrap_or_default()),
                "currency": i.get("currency"),
                "monthly": i.get("monthly"),
                "first": i.get("first"),
                "last": i.get("last"),
                "saron": i.get("hasSaron"),
                "avgStocks": i.get("avgStocks"),
                "avgBonds": i.get("avgBonds"),
                "avgInflation": i.get("avgInflation"),
            }),
            (_, err) => json!({ "file": e["file"], "error": err.get("text").unwrap_or(err) }),
        })
        .collect();
    Ok(Answer::data(json!({
        "entries": entries,
        "note": "Average returns per year as fractions (0.05 = 5 %).",
    })))
}

fn describe(s: &mut Session, args: &Value) -> Outcome {
    let section = arg(args, "section").and_then(engine::describe::Section::parse);
    let (plan, file) = match arg(args, "plan") {
        Some(id) => {
            let p = s.plan(id)?;
            (Some(s.with_settings(&p.plan)), p.file.clone())
        }
        None => (None, None),
    };
    let base = file
        .as_deref()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let catalog = engine::api::describe(section, plan.as_ref(), &base, s.data.library(), s.data.language());
    Ok(Answer::data(serde_json::to_value(catalog).map_err(|e| e.to_string())?))
}

// ---------------------------------------------------------------------------------------------------------------------
// Results

/// Swiss format of an amount: 1'234'567.
fn money(v: &Value) -> String {
    v.as_f64().map_or_else(|| "?".into(), crate::chf)
}

/// `2041-06` → `06.2041`.
fn month(v: &Value) -> String {
    match v.as_str().and_then(|s| s.split_once('-')) {
        Some((y, m)) => format!("{m}.{y}"),
        None => "?".into(),
    }
}

/// #209/#210: The result in words (English, without HTML) from the digest of the engine; the numbers come from it.
pub(crate) fn verdict_text(d: &Value, currency: &str) -> String {
    let end = d["endWealth"]
        .as_array()
        .and_then(|a| a.iter().find(|e| e["percent"] == 50));
    let mut out = match d["verdict"].as_str() {
        Some("lasts") => format!(
            "The wealth lasts until the end of the plan and then amounts to {currency} {} nominal ({currency} {} in today's purchasing power).",
            money(&end.map_or(Value::Null, |e| e["nominal"].clone())),
            money(&end.map_or(Value::Null, |e| e["real"].clone()))
        ),
        Some("depleted") => format!("The wealth is depleted in {}.", month(&d["depleted"])),
        Some(class) => {
            let rate = d["successRate"].as_f64().unwrap_or(0.0) * 100.0;
            let mut t = format!("In {rate:.1} % of the runs ({class}) the wealth lasts until the end of the plan.");
            if !d["depleted"].is_null() {
                t.push_str(&format!(" In the worst run the money is depleted in {}.", month(&d["depleted"])));
            }
            t
        }
        None => String::new(),
    };
    match d["next"].as_str() {
        Some("scenarios") => out.push_str(
            " Next step: variations show how strongly the result depends on spending, stock share or lump sum.",
        ),
        Some("optimize") => {
            out.push_str(" Next step: the optimization looks for a withdrawal strategy that fits the goals better.")
        }
        _ => {}
    }
    out
}

/// #265: Which order of the runs the end wealth per percentile follows (several runs only).
pub(crate) fn percentile_order(d: &Value) -> Option<&'static str> {
    match d["realOrder"].as_bool()? {
        true => Some(
            "endWealth per percentile: nominal from the runs ordered by nominal end wealth, real from the runs ordered \
             by end wealth in today's purchasing power; the run of a percentile may differ between the two.",
        ),
        false => Some(
            "endWealth per percentile: runs ordered by nominal end wealth; real is the value of the same run in \
             today's purchasing power (result saved without the real order), so it need not ascend.",
        ),
    }
}

fn result_list(s: &Session) -> Answer {
    let list: Vec<Value> = s
        .results
        .iter()
        .map(|r| {
            if r.kind == "evaluate" {
                let best = &r.result["result"]["ranking"][0];
                return json!({
                    "result": r.id,
                    "plan": r.plan,
                    "tool": r.kind,
                    "variants": r.result["result"]["variants"],
                    "best": if best.is_null() { Value::Null } else { json!({ "settings": best["settings"], "objective": best["confirm"]["objective"] }) },
                    "secondsAgo": r.at.elapsed().as_secs(),
                });
            }
            let d = s
                .call("digest", &json!({ "result": r.result }), None)
                .unwrap_or(Value::Null);
            json!({
                "result": r.id,
                "plan": r.plan,
                "tool": r.kind,
                "runs": d["runs"],
                "successRate": d.get("successRate"),
                "verdict": d["verdict"],
                "secondsAgo": r.at.elapsed().as_secs(),
            })
        })
        .collect();
    Answer::results(json!({ "results": list }))
}

/// Run of a result for yearly values and events: the single run or a percentile of the batch. #265: with `real` the
/// run of the percentile in the order by real end wealth (results before #265: the nominal order).
fn pick_run(result: &Value, percentile: Option<i64>, real: bool) -> Result<(&Value, Option<i64>), String> {
    if !result["single"].is_null() {
        return Ok((&result["single"], None));
    }
    let real_details = result["batch"]["detailsReal"].as_array().filter(|_| real);
    let details = real_details
        .or_else(|| result["batch"]["details"].as_array())
        .ok_or("The result has no run")?;
    let want = percentile.unwrap_or(50);
    details
        .iter()
        .find(|d| d[0].as_i64() == Some(want))
        .map(|d| (&d[1], Some(want)))
        .ok_or_else(|| {
            let have: Vec<String> = details.iter().map(|d| d[0].to_string()).collect();
            format!("No run at percentile {want}; percentiles: {}", have.join(", "))
        })
}

fn year_of(v: &Value) -> Option<i64> {
    v.as_str()?.split('-').next()?.parse().ok()
}

pub(crate) fn result_get(s: &mut Session, args: &Value) -> Outcome {
    let r = s.result(arg(args, "result").unwrap_or_default())?;
    if r.kind == "evaluate" {
        // #211: An experiment keeps the metrics of its variants, no single runs.
        if arg(args, "view").is_some_and(|v| v != "summary") {
            return Err(format!(
                "The result {} is an experiment (evaluate) and has only the view summary; for yearly values, events \
                 and bands compute the plan with simulation_run",
                r.id
            ));
        }
        return Ok(Answer::results(
            json!({ "result": r.id, "plan": r.plan, "experiment": r.result }),
        ));
    }
    let plan = s.plans.iter().find(|p| p.id == r.plan);
    let currency = plan
        .and_then(|p| p.plan["project"]["currency"].as_str())
        .unwrap_or("CHF")
        .to_string();
    let file = plan.and_then(|p| p.file.clone());
    let v = ViewArgs::of(args);
    if let Some(e) = r.result["error"].get("text") {
        return Err(format!(
            "The result {} has no run: {}",
            r.id,
            e.as_str().unwrap_or_default()
        ));
    }
    let head = json!({ "result": r.id, "plan": r.plan, "currency": currency });
    let mut out = head.as_object().expect("object").clone();
    let result = &r.result;
    match arg(args, "view").unwrap_or("summary") {
        "summary" => summary_view(s, result, &currency, file.as_deref(), &mut out)?,
        "yearly" => yearly_view(s, result, file.as_deref(), &v, &mut out)?,
        "events" => events_view(result, &v, &mut out)?,
        "bands" => bands_view(result, &v, &mut out)?,
        "variations" => {
            let sc = &result["scenarios"];
            if sc.is_null() {
                return Err("The result has no variations".into());
            }
            out.insert("params".into(), sc["params"].clone());
            out.insert("variations".into(), sc["results"].clone());
        }
        _ => unreachable!("checked against the enum"),
    }
    Ok(Answer::results(Value::Object(out)))
}

/// Arguments of `result_get` for the views with years and runs.
struct ViewArgs {
    from: i64,
    to: i64,
    real: bool,
    percentile: Option<i64>,
}

impl ViewArgs {
    fn of(args: &Value) -> Self {
        ViewArgs {
            from: args.get("from").and_then(Value::as_i64).unwrap_or(i64::MIN),
            to: args.get("to").and_then(Value::as_i64).unwrap_or(i64::MAX),
            real: args.get("real").and_then(Value::as_bool).unwrap_or(false),
            percentile: args.get("percentile").and_then(Value::as_i64),
        }
    }

    /// The calendar year is within `from` and `to`.
    fn contains(&self, year: i64) -> bool {
        (self.from..=self.to).contains(&year)
    }

    fn basis(&self) -> &'static str {
        if self.real {
            "real (today's purchasing power)"
        } else {
            "nominal"
        }
    }
}

/// View `summary`: key figures and the result in words.
fn summary_view(
    s: &Session,
    result: &Value,
    currency: &str,
    file: Option<&Path>,
    out: &mut Map<String, Value>,
) -> Result<(), String> {
    let d = s.call("digest", &json!({ "result": result }), file)?;
    out.insert("verdict".into(), json!(verdict_text(&d, currency)));
    if let Some(order) = percentile_order(&d) {
        out.insert("percentileOrder".into(), json!(order));
    }
    out.insert("digest".into(), d);
    out.insert("checks".into(), json!(result["issues"].as_array().map_or(0, Vec::len)));
    out.insert(
        "variations".into(),
        json!(result["scenarios"]["results"].as_array().map_or(0, Vec::len)),
    );
    out.insert("elapsedMs".into(), result["elapsedMs"].clone());
    Ok(())
}

/// View `yearly`: one row per calendar year of the run of the percentile.
fn yearly_view(
    s: &Session,
    result: &Value,
    file: Option<&Path>,
    v: &ViewArgs,
    out: &mut Map<String, Value>,
) -> Result<(), String> {
    let (run, pct) = pick_run(result, v.percentile, v.real)?;
    let y = s.call("yearly", &json!({ "run": run }), file)?;
    let rows: Vec<Value> = y[if v.real { "real" } else { "nominal" }]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["year"].as_i64().is_some_and(|y| v.contains(y)))
        .cloned()
        .collect();
    out.insert("percentile".into(), json!(pct));
    out.insert("basis".into(), json!(v.basis()));
    out.insert("rows".into(), Value::Array(rows));
    Ok(())
}

/// View `events`: events of the run of the percentile.
fn events_view(result: &Value, v: &ViewArgs, out: &mut Map<String, Value>) -> Result<(), String> {
    let (run, pct) = pick_run(result, v.percentile, v.real)?;
    let events: Vec<Value> = run["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| year_of(&e["month"]).is_some_and(|y| v.contains(y)))
        .map(|e| json!({ "month": e["month"], "kind": e["kind"], "text": e["text"] }))
        .collect();
    out.insert("percentile".into(), json!(pct));
    out.insert("events".into(), Value::Array(events));
    Ok(())
}

/// View `bands`: wealth per calendar year at the percentiles over all runs.
fn bands_view(result: &Value, v: &ViewArgs, out: &mut Map<String, Value>) -> Result<(), String> {
    let b = &result["batch"]["bands"];
    if b.is_null() {
        return Err("The result is a single run without bands; use view yearly".into());
    }
    let b = if v.real { &b["real"] } else { b };
    let keys = ["min", "p1", "p5", "p25", "p50", "p75", "p95", "p99"];
    let months = b["months"].as_array().cloned().unwrap_or_default();
    // One row per calendar year: the last month of the year in the plan.
    let rows: Vec<Value> = (0..months.len())
        .filter(|&i| i + 1 == months.len() || year_of(&months[i]) != year_of(&months[i + 1]))
        .filter(|&i| year_of(&months[i]).is_some_and(|y| v.contains(y)))
        .map(|i| {
            let mut row = Map::new();
            row.insert("month".into(), months[i].clone());
            for k in keys {
                row.insert(k.into(), b[k][i].clone());
            }
            Value::Object(row)
        })
        .collect();
    out.insert("basis".into(), json!(v.basis()));
    out.insert(
        "meaning".into(),
        json!("Total wealth at the end of each year at the percentiles over all runs; min is the worst value of the month."),
    );
    out.insert("rows".into(), Value::Array(rows));
    Ok(())
}

#[cfg(test)]
mod tests;
