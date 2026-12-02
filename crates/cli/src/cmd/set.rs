//! Command `set`.

use std::path::{Path, PathBuf};

use engine::validate::Severity;

use crate::{opt, positionals, R};

/// #207/AK2, AK3: Sets values by field path. The engine checks path and type; on an error nothing is written. Without
/// `-o` the result goes to the next free file `<name>-1.vplan`, `<name>-2.vplan`, … next to the plan; an existing file
/// is only replaced with `--overwrite`, after a backup `<file>.bak`.
pub(crate) fn cmd_set(args: &[String]) -> R {
    let list = positionals(args);
    let (path, assignments) = list.split_first().ok_or("Project file missing")?;
    if assignments.is_empty() {
        return Err("Changes missing: <path>=<value>".into());
    }
    let plan = engine::api::read_plan(Path::new(path.as_str()))?;
    let assignments: Vec<String> = assignments.iter().map(|s| s.to_string()).collect();
    let changed = match engine::api::set_fields(&plan, &assignments) {
        Ok(v) => v,
        Err(errors) => {
            for e in &errors {
                eprintln!("Error: {e}");
            }
            return Err("No change made.".into());
        }
    };
    let overwrite = args.iter().any(|a| a == "--overwrite");
    let target = match opt(args, &["-o", "--out"]) {
        Some(out) => PathBuf::from(out),
        None if overwrite => PathBuf::from(path.as_str()),
        None => next_free(Path::new(path.as_str())),
    };
    if target.exists() {
        if !overwrite {
            return Err(format!("{} exists; use --overwrite to replace it", target.display()).into());
        }
        let backup = backup_path(&target);
        std::fs::copy(&target, &backup).map_err(|e| format!("{}: {e}", backup.display()))?;
        eprintln!("Backup: {}", backup.display());
    }
    engine::api::write_plan(&target, &changed)?;
    for i in engine::api::validate(&changed) {
        let tag = if i.severity == Severity::Error { "ERROR" } else { "Note" };
        eprintln!("{tag} [{}] {}", i.section, i.message);
    }
    println!("{}", target.display());
    Ok(())
}

/// `<name>-1.<ext>`, `<name>-2.<ext>`, … : the first that does not exist, next to `path`.
fn next_free(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (1..)
        .map(|n| path.with_file_name(format!("{stem}-{n}{ext}")))
        .find(|p| !p.exists())
        .expect("a free name exists")
}

/// `<file>.bak` next to the file.
fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bak");
    path.with_file_name(name)
}
