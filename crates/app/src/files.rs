//! File dialogs and the commands that read or write files: plans, imports, data library.

use super::*;

/// Description of a file dialog: title and file filters (name and extensions). Title and filter name are keys of the
/// text table (#170).
pub(crate) struct Dialog {
    pub(crate) title: &'static str,
    pub(crate) filter: &'static str,
    pub(crate) extensions: &'static [&'static str],
}

pub(crate) const SHILLER_DIALOG: Dialog = Dialog {
    title: "dialog.shiller",
    filter: "dialog.shillerFilter",
    extensions: &["xls", "xlsx", "ods"],
};
pub(crate) const SNB_DIALOG: Dialog = Dialog {
    title: "dialog.snb",
    filter: "dialog.snbFilter",
    extensions: &["csv"],
};
pub(crate) const OPEN_DIALOG: Dialog = Dialog {
    title: "dialog.open",
    filter: "dialog.planFilter",
    extensions: &["vplan", "rplan", "json"], // legacy: RetirementPlanner (rplan)
};
pub(crate) const SAVE_DIALOG: Dialog = Dialog {
    title: "dialog.save",
    filter: "dialog.planFilter",
    extensions: &["vplan"],
};
pub(crate) const LEGACY_DIALOG: Dialog = Dialog {
    title: "dialog.legacy",
    filter: "dialog.legacyFilter",
    extensions: &["json"],
};
/// #108: yearly values as a CSV file for a spreadsheet.
pub(crate) const CSV_DIALOG: Dialog = Dialog {
    title: "dialog.csv",
    filter: "dialog.csvFilter",
    extensions: &["csv"],
};
pub(crate) const SERIES_DIALOG: Dialog = Dialog {
    title: "dialog.series",
    filter: "dialog.seriesFilter",
    extensions: &["csv"],
};

/// File picker of the operating system. Behind a trait so that tests can return fixed paths;
/// `None` means: dialog cancelled.
pub(crate) trait Dialogs: Send + Sync {
    fn pick_file(&self, dialog: &Dialog) -> Option<FilePath>;
    fn pick_files(&self, dialog: &Dialog) -> Option<Vec<FilePath>>;
    fn save_file(&self, dialog: &Dialog, file_name: &str) -> Option<FilePath>;
    /// #263/AK4: a folder, the dialog opened at `start`.
    fn pick_folder(&self, title: &str, start: Option<&Path>) -> Option<FilePath>;
}

/// The shared managed file picker service (see `install_dialogs`).
pub(crate) type Picker = Arc<dyn Dialogs>;

/// Real dialogs via `tauri-plugin-dialog` (blocking, open windows of the operating system).
pub(crate) struct NativeDialogs<R: Runtime>(pub(crate) AppHandle<R>);

impl<R: Runtime> NativeDialogs<R> {
    pub(crate) fn builder(&self, dialog: &Dialog) -> tauri_plugin_dialog::FileDialogBuilder<R> {
        let lang = self.0.state::<i18n::UiLanguage>().language();
        self.0
            .dialog()
            .file()
            .set_title(i18n::tr(&lang, dialog.title))
            .add_filter(i18n::tr(&lang, dialog.filter), dialog.extensions)
    }
}

impl<R: Runtime> Dialogs for NativeDialogs<R> {
    fn pick_file(&self, dialog: &Dialog) -> Option<FilePath> {
        self.builder(dialog).blocking_pick_file()
    }

    fn pick_files(&self, dialog: &Dialog) -> Option<Vec<FilePath>> {
        self.builder(dialog).blocking_pick_files()
    }

    fn save_file(&self, dialog: &Dialog, file_name: &str) -> Option<FilePath> {
        self.builder(dialog).set_file_name(file_name).blocking_save_file()
    }

    fn pick_folder(&self, title: &str, start: Option<&Path>) -> Option<FilePath> {
        let lang = self.0.state::<i18n::UiLanguage>().language();
        let builder = self.0.dialog().file().set_title(i18n::tr(&lang, title));
        match start.filter(|d| d.is_dir()) {
            Some(d) => builder.set_directory(d),
            None => builder,
        }
        .blocking_pick_folder()
    }
}

/// Registers the real dialogs; the commands fetch them as `State<Picker>`.
pub(crate) fn install_dialogs<R: Runtime>(app: &tauri::App<R>) {
    let picker: Picker = Arc::new(NativeDialogs(app.handle().clone()));
    app.manage(picker);
}

pub(crate) fn path_string(p: FilePath) -> Result<PathBuf, String> {
    p.into_path().map_err(|e| e.to_string())
}

/// Suggested file name (without extension) from the project name, otherwise `default`.
pub(crate) fn plan_name<'a>(plan: &'a Value, default: &'a str) -> &'a str {
    plan.pointer("/project/name")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default)
}

/// Adds the extension «vplan» if the chosen path has none; «.rplan» becomes «.vplan» so that an old file
/// is never overwritten.
pub(crate) fn with_default_extension(mut p: PathBuf) -> PathBuf {
    if p.extension().is_none() || legacy_stem(&p.to_string_lossy()).is_some() {
        p.set_extension("vplan");
    }
    p
}

/// legacy: RetirementPlanner – name (without extension) of an old .rplan file, otherwise `None`.
pub(crate) fn legacy_stem(path: &str) -> Option<String> {
    let p = Path::new(path);
    p.extension()
        .and_then(|e| e.to_str())
        .filter(|e| e.eq_ignore_ascii_case("rplan"))?;
    p.file_stem().map(|s| s.to_string_lossy().into_owned())
}

/// Base folder for data paths of an old config.json: the folder of the file or its parent folder,
/// depending on where the referenced file is.
pub(crate) fn legacy_base(path: &Path, text: &str) -> PathBuf {
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let data_file = serde_json::from_str::<Value>(text).ok().and_then(|v| {
        v.pointer("/WealthManagement/HistoricalData")
            .and_then(Value::as_str)
            .map(String::from)
    });
    [Some(dir.clone()), dir.parent().map(Path::to_path_buf)]
        .into_iter()
        .flatten()
        .find(|b| data_file.as_ref().is_some_and(|f| b.join(f).exists()))
        .unwrap_or(dir)
}

#[derive(Serialize)]
pub(crate) struct Opened {
    pub(crate) path: String,
    pub(crate) plan: Value,
}

#[tauri::command]
pub(crate) async fn library_list<R: Runtime>(app: AppHandle<R>) -> Result<api::LibraryOut, CmdError> {
    list_in(&library_dir(&app)?)
}

/// Content of the data library in folder `dir` (creates the shipped time series if needed).
pub(crate) fn list_in(dir: &Path) -> Result<api::LibraryOut, CmdError> {
    api::library_list(dir).map_err(CmdError::from)
}

/// Runs `then` only if something was chosen in the dialog (`pick` then returns `Some`).
pub(crate) fn picked<T, U>(
    pick: impl FnOnce() -> Option<T>,
    then: impl FnOnce(T) -> Result<U, CmdError>,
) -> Result<Option<U>, CmdError> {
    pick().map(then).transpose()
}

#[tauri::command]
pub(crate) async fn import_shiller<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
) -> Result<Option<engine::library::ImportReport>, CmdError> {
    picked(
        || dialogs.pick_file(&SHILLER_DIALOG),
        |file| shiller_from(&library_dir(&app)?, file),
    )
}

pub(crate) fn shiller_from(library: &Path, file: FilePath) -> Result<engine::library::ImportReport, CmdError> {
    api::import_shiller(library, &path_string(file)?).map_err(CmdError::from)
}

#[tauri::command]
pub(crate) async fn import_snb<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
) -> Result<Option<engine::library::ImportReport>, CmdError> {
    picked(
        || dialogs.pick_files(&SNB_DIALOG),
        |files| snb_from(&library_dir(&app)?, files),
    )
}

pub(crate) fn snb_from(library: &Path, files: Vec<FilePath>) -> Result<engine::library::ImportReport, CmdError> {
    let files = files.into_iter().map(path_string).collect::<Result<Vec<_>, _>>()?;
    api::import_snb(library, &files).map_err(CmdError::from)
}

#[tauri::command]
pub(crate) async fn open_plan<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
) -> Result<Option<Opened>, CmdError> {
    let opened = picked(|| dialogs.pick_file(&OPEN_DIALOG), opened_from)?;
    if let Some(o) = &opened {
        remember_plan(&app, &o.path);
    }
    Ok(opened)
}

pub(crate) fn opened_from(file: FilePath) -> Result<Opened, CmdError> {
    let path = path_string(file)?;
    let plan = api::read_plan(&path)?;
    Ok(Opened {
        path: path.to_string_lossy().into_owned(),
        plan,
    })
}

#[tauri::command]
pub(crate) async fn save_plan<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
    plan: Value,
    path: Option<String>,
) -> Result<Option<String>, CmdError> {
    let default = i18n::tr(&app.state::<i18n::UiLanguage>().language(), "dialog.planName");
    let saved = save_with(&plan, path, &default, |name| {
        dialogs.save_file(&SAVE_DIALOG, &format!("{name}.vplan"))
    })?;
    if let Some(p) = &saved {
        remember_plan(&app, p);
    }
    Ok(saved)
}

/// #108: Saves the yearly values (CSV text of the user interface) under a path chosen in the dialog; `name` is the suggested
/// file name without extension. `None`: dialog cancelled, nothing written.
#[tauri::command]
pub(crate) async fn save_csv(
    dialogs: State<'_, Picker>,
    name: String,
    text: String,
) -> Result<Option<String>, CmdError> {
    csv_with(&name, &text, |n| dialogs.save_file(&CSV_DIALOG, n))
}

pub(crate) fn csv_with(
    name: &str,
    text: &str,
    pick: impl FnOnce(&str) -> Option<FilePath>,
) -> Result<Option<String>, CmdError> {
    let target = picked(
        || pick(&format!("{name}.csv")),
        |file| {
            let mut p = path_string(file)?;
            if p.extension().is_none() {
                p.set_extension("csv");
            }
            Ok(p)
        },
    )?;
    target
        .map(|t| {
            api::write_csv(&t, text)?;
            Ok(t.to_string_lossy().into_owned())
        })
        .transpose()
}

/// Saves under the given path, otherwise under the one chosen in the dialog (`pick`, with a suggested name).
/// #44: If the given path is an old .rplan file, the dialog asks like «Speichern unter» and suggests the same
/// name (with .vplan); the .rplan file stays unchanged.
pub(crate) fn save_with(
    plan: &Value,
    path: Option<String>,
    default_name: &str,
    pick: impl FnOnce(&str) -> Option<FilePath>,
) -> Result<Option<String>, CmdError> {
    let legacy = path.as_deref().and_then(legacy_stem);
    let target = match path {
        Some(p) if legacy.is_none() => Some(PathBuf::from(p)),
        _ => {
            let name = legacy.unwrap_or_else(|| plan_name(plan, default_name).to_string());
            picked(|| pick(&name), |file| Ok(with_default_extension(path_string(file)?)))?
        }
    };
    target.map(|t| write_to(&t, plan)).transpose()
}

pub(crate) fn write_to(target: &Path, plan: &Value) -> Result<String, CmdError> {
    api::write_plan(target, plan)?;
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
pub(crate) async fn import_legacy(
    dialogs: State<'_, Picker>,
    start_year: i32,
) -> Result<Option<api::ImportOut>, CmdError> {
    picked(
        || dialogs.pick_file(&LEGACY_DIALOG),
        |file| legacy_from(file, start_year),
    )
}

pub(crate) fn legacy_from(file: FilePath, start_year: i32) -> Result<api::ImportOut, CmdError> {
    let path = path_string(file)?;
    let text = std::fs::read_to_string(&path)
        .map_err(|e| engine::msg!(file_error, path = path.display().to_string(), detail = e.to_string()))?;
    // The old program ran in the project folder; data paths like ./data/MSCI.csv are relative to it.
    let base = legacy_base(&path, &text);
    let name = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    api::import_legacy(&text, start_year, &base, &name).map_err(CmdError::from)
}

pub(crate) fn series_choice(file: FilePath) -> Result<String, CmdError> {
    Ok(path_string(file)?.to_string_lossy().into_owned())
}

#[tauri::command]
pub(crate) async fn pick_series(dialogs: State<'_, Picker>) -> Result<Option<String>, CmdError> {
    picked(|| dialogs.pick_file(&SERIES_DIALOG), series_choice)
}
