//! Commands `library`, `import-shiller` and `import-snb`: the data library of the app.

use std::path::{Path, PathBuf};

use crate::data::library_folder;
use crate::{positional, positionals, R};

fn pct(v: f64) -> String {
    if v.is_nan() {
        "–".into()
    } else {
        format!("{:.2} %", v * 100.0)
    }
}

fn print_report(r: &engine::library::ImportReport) {
    for (file, i) in &r.written {
        println!(
            "Written: {file}  ({} – {}, {} months{}; stocks {}, bonds {}, inflation {} per year)",
            i.first,
            i.last,
            i.entries,
            i.saron_range
                .map(|(a, b)| format!(", SARON {a} – {b}"))
                .unwrap_or_default(),
            pct(i.avg_stocks),
            pct(i.avg_bonds),
            pct(i.avg_inflation)
        );
    }
    for n in &r.notes {
        println!("Note: {n}");
    }
}

pub(crate) fn cmd_library(args: &[String]) -> R {
    let dir = library_folder(args)?;
    println!("Data library: {}", dir.display());
    for e in engine::api::library_list(&dir)?.entries {
        match (&e.info, &e.error) {
            (Some(i), _) => println!(
                "  {:<28} {:<4} {} {} – {}{}  stocks {}, bonds {}, inflation {}",
                e.file,
                i.currency.as_deref().unwrap_or("?"),
                if i.monthly { "monthly" } else { "yearly " },
                i.first,
                i.last,
                if i.has_saron { " · SARON" } else { "" },
                pct(i.avg_stocks),
                pct(i.avg_bonds),
                pct(i.avg_inflation)
            ),
            (None, Some(err)) => println!("  {:<28} ERROR: {err}", e.file),
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn cmd_import_shiller(args: &[String]) -> R {
    let file = positional(args).ok_or("Shiller file missing")?;
    let r = engine::api::import_shiller(&library_folder(args)?, Path::new(file))?;
    print_report(&r);
    Ok(())
}

pub(crate) fn cmd_import_snb(args: &[String]) -> R {
    let files: Vec<PathBuf> = positionals(args).into_iter().map(PathBuf::from).collect();
    if files.is_empty() {
        return Err("SNB file missing".into());
    }
    let r = engine::api::import_snb(&library_folder(args)?, &files)?;
    print_report(&r);
    Ok(())
}
