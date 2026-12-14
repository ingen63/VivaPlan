//! #210: Reading tools of the MCP server: open, read, look up and check plans, results of the session, data library and
//! the catalog for AIs (`describe`). Thin layer: check the arguments, call the engine through `dispatch::call`, shape
//! the answer. The computing tools are in `compute.rs` (#211), changing and saving in `edit.rs` (#212).

use std::path::Path;

use serde_json::{json, Map, Value};

use super::privacy::neutral_plan;
use super::session::{Session, Stamp};

// #397: the tools for plans and for results each in a module of their own.
mod plan;
mod result;

use plan::*;
pub(crate) use result::*;

/// Answer of a tool before names, paths and size are handled.
#[derive(Debug)]
pub(crate) struct Answer {
    pub(crate) data: Value,
    /// Answer with results: ends with the disclaimer (AK6); #449/AK3: computed numbers rounded.
    pub(crate) results: bool,
    /// #449/AK3: Units of the metrics of an experiment (`compact::metric_units`) for rounding its key figures.
    pub(crate) units: Map<String, Value>,
}

impl Answer {
    pub(crate) fn data(data: Value) -> Self {
        Answer {
            data,
            results: false,
            units: Map::new(),
        }
    }
    pub(crate) fn results(data: Value) -> Self {
        Answer {
            data,
            results: true,
            units: Map::new(),
        }
    }
    /// #449/AK3: The key figures of the variants of `experiment` rounded in the units of its metrics.
    pub(crate) fn of_experiment(mut self, experiment: &Value) -> Self {
        self.units = super::compact::metric_units(experiment);
        self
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
         explains every value of a choice field with its label in the app, section rules the own withdrawal rule \
         as an expression tree, section recipes experiments with own rules, simplex and cma with holdout, section results \
         the fields of the year rows, real values and simplifications of the model. Without \
         section only the sections with their purpose; read the section you need. With plan section performance \
         measures the computing time on that plan.",
        json!({
            "section": { "type": "string", "enum": sections, "description": "Part of the catalog; without: the list of the sections." },
            "plan": { "type": "string", "description": "Id of an open plan (p1, …) to measure the computing time on." },
        }),
        &[],
    )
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

fn describe(s: &mut Session, args: &Value) -> Outcome {
    let section = arg(args, "section").and_then(engine::describe::Section::parse);
    let Some(section) = section else {
        // #449/AK5: without section only the sections with their purpose
        let all = engine::describe::Section::ALL.iter();
        let format = engine::describe::FORMAT;
        let sections: Map<String, Value> = all.map(|x| (x.name().to_string(), json!(x.purpose()))).collect();
        return Ok(Answer::data(json!({
            "format": format,
            "engine": env!("CARGO_PKG_VERSION"),
            "sections": sections,
            "next": "describe with section for one part, e.g. fields (paths and units) or experiment (form of evaluate).",
        })));
    };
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
    let catalog = engine::api::describe(Some(section), plan.as_ref(), &base, s.data.library(), s.data.language());
    let mut v = serde_json::to_value(catalog).map_err(|e| e.to_string())?;
    // #449/AK5: the list of the sections only without section
    if let Some(o) = v.as_object_mut() {
        o.remove("sections");
    }
    Ok(Answer::data(v))
}

#[cfg(test)]
mod tests;
