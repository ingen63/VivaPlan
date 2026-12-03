//! #212: Saving over the MCP server: `plan_save`, rules 1–6 of section 7 of the concept.

use super::*;

/// Suffix of the new file of rule 1: `<name> (AI).vplan`, `<name> (AI 2).vplan`, …
pub(crate) const NEW_FILE_TAG: &str = "AI";

/// Changes shown in the question before replacing a file.
pub(crate) const ASKED_CHANGES: usize = 30;

/// A file to replace, waiting for the answer of the user (rule 2).
pub(crate) struct Pending {
    pub(crate) plan: String,
    pub(crate) target: PathBuf,
    /// The working copy at the time of the question: written as shown.
    pub(crate) content: Value,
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
pub(crate) fn new_file(file: &Path) -> PathBuf {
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

pub(crate) fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub(crate) fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Rule 6: the folder of the target, if it is the folder of the opened plan or a folder released with `--allow-dir`.
pub(crate) fn allowed_folder(s: &Session, file: Option<&Path>, target: &Path) -> Result<PathBuf, String> {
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
pub(crate) fn unchanged(file: &Path, stamp: Option<&Stamp>) -> Result<(), String> {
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
pub(crate) fn prepare_save(s: &Session, args: &Value, can_ask: bool) -> Result<Pending, String> {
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
pub(crate) fn save_target(
    s: &Session,
    open: &OpenPlan,
    path: Option<&str>,
    overwrite: bool,
) -> Result<PathBuf, String> {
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
            let p = crate::mcp::with_home(p, s.home.as_deref());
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
pub(crate) fn replace_question(open: &OpenPlan, target: &Path) -> String {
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
pub(crate) fn is_opened(file: Option<&Path>, target: &Path) -> bool {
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
    let (language, names) = (s.data.language(), s.names);
    let open = s.plan_mut(&p.plan)?;
    let listed = changes(language, &open.original, &p.content, names);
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
