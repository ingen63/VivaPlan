//! Data folder of the app and the project file of a command (#206).

use std::path::{Path, PathBuf};

use engine::model::Plan;

use crate::opt;

/// Data library of the development server `ui-dev`: `--library`, otherwise the folder crates/engine/data/ of the project.
pub(crate) fn dev_library_dir(args: &[String]) -> PathBuf {
    opt(args, &["--library"]).map(PathBuf::from).unwrap_or_else(|| {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
        std::fs::canonicalize(&p).unwrap_or(p)
    })
}

/// #206: What the command line calculates with, as the app: data library and settings of the app's data folder.
pub(crate) struct AppData {
    /// Data library; `None` = only the built-in series.
    pub(crate) library: Option<PathBuf>,
    /// Settings (`einstellungen.json`); empty = defaults.
    pub(crate) settings: serde_json::Map<String, serde_json::Value>,
}

impl AppData {
    pub(crate) fn library(&self) -> Option<&Path> {
        self.library.as_deref()
    }

    /// #304: Language of the app's user interface: the choice in the settings, with «wie System» the locale of the
    /// environment (`LC_ALL`, `LC_MESSAGES`, `LANG`), otherwise German.
    pub(crate) fn language(&self) -> &'static str {
        let choice = self.settings.get("language").and_then(serde_json::Value::as_str);
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty());
        engine::choices::ui_language(choice, locale.as_deref())
    }

    /// Reads a plan and adds the settings as the app does with every calculation (limits, affordability).
    pub(crate) fn read_plan(&self, path: &Path) -> Result<serde_json::Value, engine::Error> {
        let mut plan = engine::api::read_plan(path)?;
        engine::appdata::apply(&mut plan, &self.settings);
        Ok(plan)
    }
}

/// #206/AK5: The note on the missing data folder appears once per call.
static MISSING_NOTE: std::sync::Once = std::sync::Once::new();

/// #206/AK2–AK5: Data folder of the app (`--data-dir`, otherwise as in the app per operating system) with its library
/// («Zeitreihen») and settings; `--library` replaces the library. Without the app's data folder: built-in series and
/// default limits, with a note on the standard error output.
pub(crate) fn app_data(args: &[String]) -> Result<AppData, String> {
    let given = opt(args, &["--data-dir"]).map(PathBuf::from);
    if let Some(d) = given.as_ref().filter(|d| !d.is_dir()) {
        return Err(format!("Data folder not found: {}", d.display()));
    }
    let candidate = given.or_else(engine::appdata::default_dir);
    let dir = candidate.clone().filter(|d| d.is_dir());
    if dir.is_none() {
        MISSING_NOTE.call_once(|| {
            let place = candidate.map(|d| format!(" ({})", d.display())).unwrap_or_default();
            eprintln!(
                "Note: data folder of the app not found{place}; calculating with the built-in series and the default limits."
            );
        });
    }
    let library = opt(args, &["--library"])
        .map(PathBuf::from)
        .or_else(|| dir.as_deref().map(engine::appdata::library_dir).filter(|l| l.is_dir()));
    let settings = dir.as_deref().map(engine::appdata::read_settings).unwrap_or_default();
    Ok(AppData { library, settings })
}

/// #206: Folder of the data library for `library` and the imports: `--library`, otherwise «Zeitreihen» in the data folder
/// of the app (`--data-dir` or as in the app); created if needed, as in the app.
pub(crate) fn library_folder(args: &[String]) -> Result<PathBuf, String> {
    if let Some(l) = opt(args, &["--library"]) {
        return Ok(PathBuf::from(l));
    }
    opt(args, &["--data-dir"])
        .map(PathBuf::from)
        .or_else(engine::appdata::default_dir)
        .map(|d| engine::appdata::library_dir(&d))
        .ok_or_else(|| "Data folder of the app unknown; give the data library with --library".into())
}

/// #397: The project file given as first positional argument, read with the settings of the app's data folder: the
/// sequence «project file from the arguments, data folder, load» of `run`, `validate`, `bench` and `optimize`.
pub(crate) struct Project<'a> {
    /// Path as given on the command line.
    pub(crate) path: &'a str,
    /// Folder of the plan (relative series and files refer to it).
    pub(crate) base: PathBuf,
    pub(crate) data: AppData,
    /// The plan with the settings of the app.
    pub(crate) value: serde_json::Value,
}

/// #397: Reads the project file of `args`; errors in this order: file missing, data folder, plan.
pub(crate) fn project(args: &[String]) -> Result<Project<'_>, Box<dyn std::error::Error>> {
    let path = crate::positional(args).ok_or("Project file missing")?;
    let data = app_data(args)?;
    let value = data.read_plan(Path::new(path))?;
    let base = Path::new(path).parent().map(Path::to_path_buf).unwrap_or_default();
    Ok(Project {
        path,
        base,
        data,
        value,
    })
}

impl Project<'_> {
    /// The plan as model of the engine.
    pub(crate) fn plan(&self) -> Result<Plan, Box<dyn std::error::Error>> {
        Ok(Plan::from_json(&self.value.to_string())?)
    }
}

#[cfg(test)]
mod tests;
