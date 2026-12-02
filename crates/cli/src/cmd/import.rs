//! Command `import-legacy`: plan from the configuration of the earlier program.

use std::path::{Path, PathBuf};

use crate::{opt, positional, R};

pub(crate) fn cmd_import(args: &[String]) -> R {
    let path = positional(args).ok_or("config.json missing")?;
    let year: i32 = opt(args, &["--start-year"]).ok_or("--start-year missing")?.parse()?;
    let base = opt(args, &["--base"])
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?);
    let text = std::fs::read_to_string(path)?;
    let name = Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let imp = engine::legacy::import(&text, year, &base, &name)?;
    for n in &imp.notes {
        eprintln!("Note: {n}");
    }
    let json = imp.plan.to_json();
    match opt(args, &["-o", "--out"]) {
        Some(out) => {
            // #136: atomic; an existing file stays unchanged on error
            engine::api::write_atomic(Path::new(&out), json.as_bytes()).map_err(|e| format!("{out}: {e}"))?;
            eprintln!("Saved: {out}");
        }
        None => println!("{json}"),
    }
    Ok(())
}
