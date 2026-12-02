//! #212: Changing and saving over the MCP server (concept `docs/VivaPlan in Claude (MCP).md`, sections 5 and 7):
//! `plan_set`, `plan_changes`, `plan_undo` and `plan_apply` change only the working copy in memory, step by step and
//! undoable; `plan_save` is the only tool that writes a file and keeps the rules 1–6 of section 7 itself, whatever the
//! AI or its program does.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::session::{OpenPlan, Session, Stamp};
use super::tools::{arg, tool, Answer, Outcome};

/// Suffix of the new file of rule 1: `<name> (AI).vplan`, `<name> (AI 2).vplan`, …
const NEW_FILE_TAG: &str = "AI";

/// Changes shown in the question before replacing a file.
const ASKED_CHANGES: usize = 30;

/// Hints of the protocol: the tool changes only the working copy in memory, no file and nothing outside the server, so
/// it counts as reading only (#346/AK1); whether the AI app still asks is its own decision (#346/AK7).
fn in_memory(mut t: Value) -> Value {
    t["annotations"] =
        json!({ "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false });
    t
}

/// The changing tools of `tools/list`.
#[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
pub(crate) fn list() -> Vec<Value> {
    let plan = json!({ "type": "string", "description": "Id of the open plan (p1, …)." });
    let mut save = tool(
        "plan_save",
        "Save a plan",
        "Saves the working copy as a project file (.vplan). Without path and overwrite a new file next to the opened one \
         (<name> (AI).vplan, with a number if needed); an existing file is never touched. path saves to another new file \
         in the folder of the plan or a folder released with --allow-dir; a file name alone is enough. A plan without a file \
         (new or example plan) is saved in the first released plan folder, so give only a file name such as \
         `My plan.vplan`; ~/ stands for the home folder. overwrite: true replaces an existing file, but \
         only after the program asked the user and showed the changes; a backup <file>.bak is kept, a file changed since \
         opening and old .rplan files are never replaced. Answers the file name written.",
        json!({
            "plan": plan,
            "path": { "type": "string", "description": "File to write (.vplan). A file name alone is enough: it is saved in the folder of the plan, for a plan without a file (new or example plan) in the first released plan folder. ~/ stands for the home folder." },
            "overwrite": { "type": "boolean", "description": "Replace an existing file (asks the user first)." },
        }),
        &["plan"],
    );
    save["annotations"] =
        json!({ "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false });
    vec![
        in_memory(tool(
            "plan_set",
            "Change values",
            "Changes values of the working copy by field path as in the check messages (wealth.stockShare, \
             household.persons.0.birth); a step of a course over time with path@<milestone id>, path@age:<years> or \
             path@YYYY-MM. All changes of a call are one step: if one path or type is wrong, none is made. Answers every \
             changed field with old and new value and the check messages afterwards. Nothing is written to a file; \
             plan_undo takes the step back, plan_save saves.",
            json!({
                "plan": plan,
                "changes": {
                    "type": "array",
                    "description": "List of {path, value}; value as JSON (number, text, true/false, object).",
                    "items": {
                        "type": "object",
                        "properties": { "path": { "type": "string" }, "value": {} },
                        "required": ["path", "value"],
                    },
                },
            }),
            &["plan", "changes"],
        )),
        in_memory(tool(
            "plan_changes",
            "Changes against the file",
            "Lists all differences of the working copy against the file as it was opened or last saved: field path, \
             value in the file, current value; with the number of steps plan_undo can take back.",
            json!({ "plan": plan }),
            &["plan"],
        )),
        in_memory(tool(
            "plan_undo",
            "Undo",
            "Takes back the last step of plan_set or plan_apply, with all: true all steps. Answers the values restored and \
             the steps left.",
            json!({
                "plan": plan,
                "all": { "type": "boolean", "description": "Take back all steps." },
            }),
            &["plan"],
        )),
        in_memory(tool(
            "plan_apply",
            "Take over a variant",
            "Takes over a variant of an evaluate result into the plan it was computed from: the fixed values of the \
             experiment (set) and the values of the variant with the rank given (1 = best), as one step like plan_set. \
             The variations of the plan itself stay as they are.",
            json!({
                "result": { "type": "string", "description": "Id of an evaluate result (r1, …)." },
                "rank": { "type": "integer", "description": "Rank of the variant in the result; default 1." },
            }),
            &["result"],
        )),
        save,
    ]
}

/// Answers a call of a changing tool (all but `plan_save`, which the server handles with its question).
pub(crate) fn call(s: &mut Session, name: &str, args: &Value) -> Outcome {
    match name {
        "plan_set" => plan_set(s, args),
        "plan_changes" => plan_changes(s, args),
        "plan_undo" => plan_undo(s, args),
        "plan_apply" => plan_apply(s, args),
        _ => unreachable!("only changing tools are called here"),
    }
}

/// Check messages of the plan as the app computes it: counts, errors and warnings with their field.
fn checks(s: &Session, plan: &Value, file: Option<&Path>) -> Result<Value, String> {
    let issues = s.call("validate", &json!({ "plan": s.with_settings(plan) }), file)?;
    let list = issues.as_array().cloned().unwrap_or_default();
    let count = |sev: &str| list.iter().filter(|i| i["severity"] == sev).count();
    let shown: Vec<Value> = list
        .iter()
        .filter(|i| i["severity"] != "info")
        .map(|i| json!({ "severity": i["severity"], "field": i["field"], "section": i["section"], "message": i["message"] }))
        .collect();
    Ok(json!({
        "errors": count("error"),
        "warnings": count("warning"),
        "infos": count("info"),
        "messages": shown,
    }))
}

/// #333/AK5: the differences with the label of the app (`text`: «Untergrenze: 95 % → 81 %»).
fn changes(language: &str, a: &Value, b: &Value) -> Vec<Value> {
    engine::api::diff_plans(a, b)
        .into_iter()
        .map(|c| {
            let text = engine::labels::change_text(language, b, &c.path, &c.old, &c.new);
            json!({ "path": c.path, "old": c.old, "new": c.new, "text": text })
        })
        .collect()
}

/// #333/AK2: a field the app does not show cannot be changed directly; the message names the field to change instead.
fn refuse_hidden(path: &str) -> Result<(), String> {
    match engine::hidden::find(path) {
        None => Ok(()),
        Some(h) => Err(format!(
            "No change made: {} is not shown in the app ({}){}",
            path.split('@').next().unwrap_or(path),
            h.why,
            h.instead.map(|i| format!("; change {i} instead")).unwrap_or_default()
        )),
    }
}

/// Sets the changes `path[@time]=value` in a copy of `plan`, all or none.
fn set_all(plan: &Value, assignments: &[String]) -> Result<Value, String> {
    engine::api::set_fields(plan, assignments).map_err(|errors| {
        let lines: Vec<String> = errors.iter().map(|m| m.text().to_string()).collect();
        format!("No change made:\n{}", lines.join("\n"))
    })
}

/// One step: sets the changes `path[@time]=value` in the working copy of `id`, all or none.
fn step(s: &mut Session, id: &str, assignments: &[String]) -> Outcome {
    let before = s.plan(id)?.plan.clone();
    let after = set_all(&before, assignments)?;
    let language = s.data.language();
    let changed = changes(language, &before, &after);
    let open = s.plan_mut(id)?;
    if !changed.is_empty() {
        open.history.push(before);
        open.plan = after;
    }
    let (plan, file, steps) = (open.plan.clone(), open.file.clone(), open.history.len());
    Ok(Answer::data(json!({
        "plan": id,
        "changes": changed,
        "checks": checks(s, &plan, file.as_deref())?,
        "steps": steps,
        "next": "plan_undo takes the step back, plan_changes lists all changes, plan_save saves; nothing is written yet",
    })))
}

fn plan_set(s: &mut Session, args: &Value) -> Outcome {
    let id = arg(args, "plan").unwrap_or_default();
    s.plan(id)?;
    let list = args["changes"]
        .as_array()
        .ok_or("Argument changes must be of type array")?;
    if list.is_empty() {
        return Err("changes is empty; give a list of {path, value}".into());
    }
    let mut assignments = vec![];
    for (i, c) in list.iter().enumerate() {
        let (Some(path), Some(value)) = (c.get("path").and_then(Value::as_str), c.get("value")) else {
            return Err(format!("changes.{i} must be an object with path (text) and value"));
        };
        refuse_hidden(path)?;
        assignments.push(format!("{path}={value}"));
    }
    step(s, id, &assignments)
}

fn plan_changes(s: &mut Session, args: &Value) -> Outcome {
    let open = s.plan(arg(args, "plan").unwrap_or_default())?;
    let list: Vec<Value> = engine::api::diff_plans(&open.original, &open.plan)
        .into_iter()
        .map(|c| json!({ "path": c.path, "file": c.old, "current": c.new }))
        .collect();
    Ok(Answer::data(json!({
        "plan": open.id,
        "file": open.file_name(),
        "count": list.len(),
        "changes": list,
        "steps": open.history.len(),
    })))
}

fn plan_undo(s: &mut Session, args: &Value) -> Outcome {
    let all = args.get("all").and_then(Value::as_bool).unwrap_or(false);
    let language = s.data.language();
    let open = s.plan_mut(arg(args, "plan").unwrap_or_default())?;
    if open.history.is_empty() {
        return Err(format!("The plan {} has no step to undo", open.id));
    }
    let restored = if all {
        let first = open.history[0].clone();
        open.history.clear();
        first
    } else {
        open.history.pop().expect("not empty")
    };
    let undone = changes(language, &open.plan, &restored);
    open.plan = restored;
    Ok(Answer::data(json!({
        "plan": open.id,
        "undone": undone,
        "steps": open.history.len(),
        "changesAgainstFile": engine::api::diff_plans(&open.original, &open.plan).len(),
    })))
}

fn plan_apply(s: &mut Session, args: &Value) -> Outcome {
    let rank = args.get("rank").and_then(Value::as_i64).unwrap_or(1);
    let r = s.result(arg(args, "result").unwrap_or_default())?;
    if r.kind != "evaluate" {
        return Err(format!(
            "The result {} is a {}; plan_apply takes over variants of evaluate results",
            r.id, r.kind
        ));
    }
    let found = &r.result["result"];
    let variants = found["ranking"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(found["listed"].as_array().into_iter().flatten());
    let Some(variant) = variants.into_iter().find(|v| v["rank"].as_i64() == Some(rank)) else {
        return Err(format!("The result {} has no variant with rank {rank}", r.id));
    };
    let (plan, result) = (r.plan.clone(), r.id.clone());
    let t = takeover(&s.plan(&plan)?.plan, &r.result["set"], variant)?;
    let mut answer = step(s, &plan, &t.assignments)?;
    answer.data["from"] = json!({ "result": result, "rank": rank });
    if !t.notes.is_empty() {
        answer.data["translated"] = json!({ "flows.spendingFactor": t.factor, "notes": t.notes });
    }
    Ok(answer)
}

/// What `plan_apply` sets to take over a variant of an evaluate result.
pub(crate) struct Takeover {
    /// `path[@time]=value`, only fields the app shows.
    pub(crate) assignments: Vec<String>,
    /// The factor on the spending of the variant, translated into visible fields.
    pub(crate) factor: Option<f64>,
    pub(crate) notes: Vec<String>,
    /// #349/AK1: the fields the translation of the factor sets.
    pub(crate) translated: Vec<String>,
}

/// The assignments with which `plan_apply` takes over `variant` into `plan`: the fixed values `set` of the experiment
/// and the settings of the variant; #333/AK3: the factor on the spending serves only the computation: it is
/// translated into fields the app shows. Other fields the app does not show are refused.
pub(crate) fn takeover(plan: &Value, set: &Value, variant: &Value) -> Result<Takeover, String> {
    let mut assignments: Vec<String> = set
        .as_object()
        .into_iter()
        .flatten()
        .map(|(p, v)| format!("{p}={v}"))
        .collect();
    for setting in variant["settings"].as_array().into_iter().flatten() {
        assignments.push(format!(
            "{}={}",
            setting["path"].as_str().unwrap_or_default(),
            setting["value"]
        ));
    }
    let factor = assignments
        .iter()
        .position(|a| a.starts_with("flows.spendingFactor="))
        .map(|i| assignments.remove(i))
        .and_then(|a| a["flows.spendingFactor=".len()..].parse::<f64>().ok());
    for a in &assignments {
        refuse_hidden(a.split('=').next().unwrap_or_default())?;
    }
    let (mut notes, mut translated) = (vec![], vec![]);
    if let Some(f) = factor {
        let base = set_all(plan, &assignments)?;
        let t = engine::hidden::translate_spending_factor(&base, f).map_err(|m| m.text().to_string())?;
        translated = t
            .assignments
            .iter()
            .map(|a| a.split('=').next().unwrap_or_default().to_string())
            .collect();
        assignments.extend(t.assignments);
        notes = t.notes;
    }
    Ok(Takeover {
        assignments,
        factor,
        notes,
        translated,
    })
}

/// #347/AK1: what taking over `variant` with `plan_apply` would change in `plan`, in the words of the app (without
/// changing anything): `changes` as `plan_apply` answers them, or `refused` with the reason; #349/AK1: with the texts
/// of the changes that come from the translation of the factor (`None` if taking over is refused).
fn terms_and_translation(language: &str, plan: &Value, set: &Value, variant: &Value) -> (Value, Option<Vec<String>>) {
    let after = takeover(plan, set, variant).and_then(|t| Ok((set_all(plan, &t.assignments)?, t.translated)));
    match after {
        Ok((after, translated)) => {
            let changes = changes(language, plan, &after);
            let of_factor = changes
                .iter()
                .filter(|c| {
                    let p = c["path"].as_str().unwrap_or_default();
                    translated
                        .iter()
                        .any(|t| p == t || p.strip_prefix(t.as_str()).is_some_and(|r| r.starts_with('.')))
                })
                .map(|c| c["text"].as_str().unwrap_or_default().to_string())
                .collect();
            (json!({ "changes": changes }), Some(of_factor))
        }
        Err(e) => (json!({ "refused": e }), None),
    }
}

/// #349/AK1–AK3: every setting of `variant` gets `text`, its value in the words of the app; a field the app does not
/// show with the translation into fields the app shows (the same changes as `inAppTerms`) or the field to change
/// instead. With `hidden` the variant also gets `inAppTerms` (#347/AK1).
pub(crate) fn name_variant(language: &str, plan: &Value, set: &Value, variant: &mut Value, hidden: bool) {
    let (terms, translated) = if hidden {
        let (t, tr) = terms_and_translation(language, plan, set, variant);
        (Some(t), tr)
    } else {
        (None, None)
    };
    for setting in variant["settings"].as_array_mut().into_iter().flatten() {
        let path = setting["path"].as_str().unwrap_or_default().to_string();
        let factor = path.split('@').next() == Some("flows.spendingFactor");
        let of_factor = translated.as_deref().filter(|_| factor);
        setting["text"] = json!(engine::labels::variant_setting_text(
            language,
            plan,
            &path,
            &setting["value"],
            of_factor
        ));
    }
    if let Some(t) = terms {
        variant["inAppTerms"] = t;
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Saving

/// A file to replace, waiting for the answer of the user (rule 2).
pub(crate) struct Pending {
    pub(crate) plan: String,
    target: PathBuf,
    /// The working copy at the time of the question: written as shown.
    content: Value,
    /// The question with the list of changes.
    pub(crate) message: String,
}

/// What `plan_save` does next.
pub(crate) enum Save {
    Done(Outcome),
    /// Ask the user before replacing the file.
    Ask(Pending),
}

/// Rule 1: `<name> (AI).vplan`, `<name> (AI 2).vplan`, … next to the opened file: the first that does not exist.
fn new_file(file: &Path) -> PathBuf {
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    (1..)
        .map(|n| {
            let tag = if n == 1 {
                NEW_FILE_TAG.to_string()
            } else {
                format!("{NEW_FILE_TAG} {n}")
            };
            file.with_file_name(format!("{stem} ({tag}).vplan"))
        })
        .find(|p| std::fs::symlink_metadata(p).is_err())
        .expect("a free name exists")
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Rule 6: the folder of the target, if it is the folder of the opened plan or a folder released with `--allow-dir`.
fn allowed_folder(s: &Session, file: Option<&Path>, target: &Path) -> Result<PathBuf, String> {
    s.open_folders()?;
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    // #302/AK4: the way out, without naming a folder.
    let hint = if file.is_some() || !s.allowed.is_empty() {
        "; give only a file name such as `My plan.vplan`: it is saved in the plan folder"
    } else {
        ""
    };
    let folder =
        std::fs::canonicalize(parent).map_err(|_| format!("The folder of {} does not exist{hint}", name_of(target)))?;
    let own = file.and_then(Path::parent).and_then(|d| std::fs::canonicalize(d).ok());
    // #263: a released folder includes its subfolders, as for reading.
    if own.iter().any(|d| *d == folder) || s.allowed.iter().any(|d| folder.starts_with(d)) {
        Ok(folder)
    } else {
        Err(format!(
            "{} is outside the folder of the plan; the server writes only into the folder of the opened plan or a \
             folder released with --allow-dir (rule 6){hint}",
            name_of(target)
        ))
    }
}

/// Rule 4: the opened file is as it was when it was opened or last saved.
fn unchanged(file: &Path, stamp: Option<&Stamp>) -> Result<(), String> {
    if Stamp::of(file).as_ref() == stamp {
        return Ok(());
    }
    Err(format!(
        "{} was changed since it was opened (or removed); it is not replaced (rule 4). Save without overwrite to a new \
         file, or open it again with plan_open and repeat the changes",
        name_of(file)
    ))
}

/// `plan_save` up to the question of rule 2; `can_ask`: the program of the AI can ask the user (elicitation).
pub(crate) fn save(s: &mut Session, args: &Value, can_ask: bool) -> Save {
    match prepare_save(s, args, can_ask) {
        Ok(p) if p.message.is_empty() => Save::Done(write(s, p)),
        Ok(p) => Save::Ask(p),
        Err(e) => Save::Done(Err(e)),
    }
}

/// What to write; with a question (`message`) if an existing file is to be replaced.
fn prepare_save(s: &Session, args: &Value, can_ask: bool) -> Result<Pending, String> {
    let open = s.plan(arg(args, "plan").unwrap_or_default())?;
    let overwrite = args.get("overwrite").and_then(Value::as_bool).unwrap_or(false);
    let file = open.file.as_deref();
    let target = save_target(s, open, arg(args, "path"), overwrite)?;
    let folder = allowed_folder(s, file, &target)?;
    let target = folder.join(target.file_name().ok_or("The path has no file name")?);
    let meta = std::fs::symlink_metadata(&target).ok();
    if meta.as_ref().is_some_and(|m| m.file_type().is_symlink()) {
        return Err(format!(
            "{} is a link; the server does not write through links",
            name_of(&target)
        ));
    }
    if is_opened(file, &target) {
        unchanged(&target, open.stamp.as_ref())?;
    }
    let pending = Pending {
        plan: open.id.clone(),
        target: target.clone(),
        content: open.plan.clone(),
        message: String::new(),
    };
    if meta.is_none() {
        return Ok(pending);
    }
    if !overwrite {
        return Err(format!(
            "{} exists and is not touched (rule 1); save without path to a new file, or with overwrite: true to replace \
             it after asking the user",
            name_of(&target)
        ));
    }
    if !can_ask {
        return Err(format!(
            "{} exists. The program of your AI cannot ask the user (no elicitation), so the server does not replace \
             files (rule 2). Save without path and overwrite: a new file next to the plan (rule 1)",
            name_of(&target)
        ));
    }
    Ok(Pending {
        message: s.redactor().text(&replace_question(open, &target)),
        ..pending
    })
}

/// The file to write before the check of the released folders: the given `path`, the opened file (`overwrite`) or
/// a new file next to it.
fn save_target(s: &Session, open: &OpenPlan, path: Option<&str>, overwrite: bool) -> Result<PathBuf, String> {
    let file = open.file.as_deref();
    let no_file = || {
        format!(
            "The plan {} has no file ({}); give a path (.vplan) in a folder released with --allow-dir",
            open.id,
            if open.blank { "new plan" } else { "example plan" }
        )
    };
    Ok(match (path, overwrite) {
        (Some(p), _) => {
            // #302/AK3: `~/` is the home folder, as for --allow-dir; rule 6 applies afterwards unchanged.
            let p = super::with_home(p, s.home.as_deref());
            // #269/AK4: a plan without a file (new or example plan) saves a relative path into the first released folder
            let base = file
                .and_then(Path::parent)
                .map(Path::to_path_buf)
                .or_else(|| s.allowed.first().cloned());
            let p = match (p.is_absolute(), base) {
                (true, _) => p,
                (false, Some(b)) => b.join(p),
                (false, None) => std::env::current_dir().map_err(|e| e.to_string())?.join(p),
            };
            match extension(&p).as_str() {
                "vplan" => p,
                "rplan" => return Err("Old .rplan files are never written; plans are saved as .vplan (rule 5)".into()),
                _ => return Err("The path must end in .vplan".into()),
            }
        }
        (None, true) => {
            let f = file.ok_or_else(no_file)?;
            if extension(f) == "rplan" {
                return Err(format!(
                    "{} is an old .rplan file and is never replaced (rule 5); save without overwrite to a new .vplan file",
                    name_of(f)
                ));
            }
            f.to_path_buf()
        }
        (None, false) => new_file(file.ok_or_else(no_file)?),
    })
}

/// Question before replacing the existing file `target`, with the changes against it.
fn replace_question(open: &OpenPlan, target: &Path) -> String {
    let base = if is_opened(open.file.as_deref(), target) {
        open.original.clone()
    } else {
        engine::api::read_plan(target).unwrap_or(Value::Null)
    };
    let list = engine::api::diff_plans(&base, &open.plan);
    let mut lines: Vec<String> = list
        .iter()
        .take(ASKED_CHANGES)
        .map(|c| format!("- {}: {} → {}", c.path, c.old, c.new))
        .collect();
    if list.len() > ASKED_CHANGES {
        lines.push(format!("- … and {} more", list.len() - ASKED_CHANGES));
    }
    format!(
        "Replace {} with the working copy {} of VivaPlan? A backup {}.bak is kept. Changes ({}):\n{}",
        name_of(target),
        open.id,
        name_of(target),
        list.len(),
        lines.join("\n")
    )
}

/// The target is the opened file.
fn is_opened(file: Option<&Path>, target: &Path) -> bool {
    file.and_then(|f| Some(std::fs::canonicalize(f.parent()?).ok()?.join(f.file_name()?)))
        .is_some_and(|f| f == target)
}

/// Writes the plan (rules 3 and 4): backup `<file>.bak` before replacing, through a temporary file renamed afterwards.
pub(crate) fn write(s: &mut Session, p: Pending) -> Outcome {
    let open = s.plan(&p.plan)?;
    let opened = is_opened(open.file.as_deref(), &p.target);
    if opened {
        // Again: the file can have changed while the user was asked.
        unchanged(&p.target, open.stamp.as_ref())?;
    }
    let exists = std::fs::symlink_metadata(&p.target).is_ok();
    let backup = exists.then(|| {
        let mut name = p.target.file_name().unwrap_or_default().to_os_string();
        name.push(".bak");
        p.target.with_file_name(name)
    });
    if let Some(b) = &backup {
        std::fs::copy(&p.target, b).map_err(|e| format!("Backup {} not written: {e}", name_of(b)))?;
    }
    engine::api::write_plan(&p.target, &p.content).map_err(|e| e.message().text().to_string())?;
    let language = s.data.language();
    let open = s.plan_mut(&p.plan)?;
    let listed = changes(language, &open.original, &p.content);
    let changed = listed.len();
    if opened {
        open.original = p.content.clone();
        open.stamp = Stamp::of(&p.target);
    }
    let file = open.file_name();
    let next = if opened {
        "plan_changes now lists the changes against the saved file".to_string()
    } else {
        format!("The working copy stays linked to {file}; open the new file with plan_open to go on with it")
    };
    Ok(Answer::data(json!({
        "plan": p.plan,
        "saved": name_of(&p.target),
        "backup": backup.as_deref().map(name_of),
        "changesAgainstOpenedFile": changed,
        "changes": listed,
        "next": next,
    })))
}

#[cfg(test)]
mod tests;
