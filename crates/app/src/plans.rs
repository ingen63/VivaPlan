//! Opening plans: plan at startup, files from the operating system, window title, «Zuletzt geöffnet» (#227).

use super::*;

/// Older setting holding the path of the plan last opened or saved; since #227 the list `recentPlans` replaces it.
#[cfg(test)]
pub(crate) const LAST_PLAN_KEY: &str = recent::LEGACY_KEY;
/// Name of the bundled neutral example plan (resource in the app bundle).
pub(crate) const EXAMPLE_RESOURCE: &str = "new.vplan";

/// Plan at startup: path (empty for the example plan), content and a notice for the user interface.
/// `first`: very first start (#70); the user interface then shows the welcome dialog.
#[derive(Serialize, Debug, PartialEq)]
pub(crate) struct Startup {
    pub(crate) path: Option<String>,
    pub(crate) plan: Value,
    pub(crate) notice: Option<Notice>,
    pub(crate) first: bool,
}

/// #170: notice as key of the text table with the file name; the user interface shows it in its language.
#[derive(Serialize, Debug, PartialEq)]
pub(crate) struct Notice {
    pub(crate) key: &'static str,
    pub(crate) file: String,
}

pub(crate) fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Determines the plan at startup. A file passed at startup (double-click, command line) takes precedence, otherwise
/// the first entry of the recent plans applies (#227). Without a remembered file the example plan applies (without notice); likewise if the
/// file is missing or unreadable (with notice). The remembered path itself stays unchanged.
/// #70: If there is no settings file yet and no file was passed, this is the very first start.
pub(crate) fn startup_from(data_dir: &Path, given: Option<PathBuf>, example: impl FnOnce() -> Value) -> Startup {
    let first = given.is_none() && !data_dir.join(SETTINGS_FILE).exists();
    let settings = read_settings(data_dir);
    let given = given.map(|p| p.to_string_lossy().into_owned());
    let recent = recent::list(&settings);
    let Some(last) = given.as_deref().or(recent.first().map(String::as_str)) else {
        return Startup {
            path: None,
            plan: example(),
            notice: None,
            first,
        };
    };
    let fallback = |key: &'static str| Startup {
        path: None,
        plan: example(),
        notice: Some(Notice {
            key,
            file: file_name(last),
        }),
        first: false,
    };
    if !Path::new(last).is_file() {
        return fallback("startup.notFound");
    }
    match api::read_plan(Path::new(last)) {
        Ok(plan) => Startup {
            path: Some(last.to_string()),
            plan,
            notice: None,
            first: false,
        },
        Err(_) => fallback("startup.unreadable"),
    }
}

/// Bundled example plan from the resources; otherwise the built-in one.
pub(crate) fn bundled_example<R: Runtime>(app: &AppHandle<R>) -> Value {
    app.path()
        .resolve(EXAMPLE_RESOURCE, BaseDirectory::Resource)
        .ok()
        .and_then(|p| api::read_plan(&p).ok())
        .unwrap_or_else(api::example_plan)
}

#[tauri::command]
pub(crate) async fn startup_plan<R: Runtime>(
    app: AppHandle<R>,
    pending: State<'_, PendingOpen>,
) -> Result<Startup, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let given = pending.take();
    let s = startup_from(&data, given, || bundled_example(&app));
    if let Some(p) = &s.path {
        remember_plan(&app, p);
    }
    Ok(s)
}

/// #44: File the app was started with (double-click in the Finder, file association, command line), until the
/// user interface asks for it at startup.
#[derive(Default)]
pub(crate) struct PendingOpen(pub(crate) Mutex<Option<PathBuf>>);

impl PendingOpen {
    pub(crate) fn set(&self, p: PathBuf) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(p);
    }

    pub(crate) fn take(&self) -> Option<PathBuf> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }
}

/// Extensions of plan files; `rplan` is the old extension (legacy: RetirementPlanner), it stays readable.
pub(crate) const PLAN_EXTENSIONS: [&str; 2] = ["vplan", "rplan"];

pub(crate) fn is_plan_file(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PLAN_EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// First plan file among the startup arguments (Windows and Linux pass the file this way).
pub(crate) fn plan_arg(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    args.into_iter().skip(1).map(PathBuf::from).find(|p| is_plan_file(p))
}

/// Open a file from the operating system (macOS: double-click while the app is running or starting). If the user
/// interface is already running, it opens the file via the event «open-file»; at startup it fetches it with `startup_plan`.
#[cfg(any(test, target_os = "macos", target_os = "ios"))]
pub(crate) fn open_from_system<R: Runtime>(app: &AppHandle<R>, path: PathBuf) {
    app.state::<PendingOpen>().set(path.clone());
    let _ = app.emit("open-file", path.to_string_lossy());
}

/// Opens a file reported by the system (event «open-file»), without a dialog.
#[tauri::command]
pub(crate) async fn open_path<R: Runtime>(
    app: AppHandle<R>,
    pending: State<'_, PendingOpen>,
    path: String,
) -> Result<Opened, CmdError> {
    pending.take();
    let o = opened_from(FilePath::Path(PathBuf::from(path)))?;
    remember_plan(&app, &o.path);
    Ok(o)
}

/// Product name in the window title and in the menus.
pub(crate) const PRODUCT: &str = "VivaPlan";

/// Window title: «VivaPlan - ‹file name›», without a file just «VivaPlan».
pub(crate) fn window_title(path: Option<&str>) -> String {
    match path.filter(|p| !p.is_empty()) {
        Some(p) => format!("{PRODUCT} - {}", file_name(p)),
        None => PRODUCT.to_string(),
    }
}

/// #481: Window title with the name the user interface shows for a plan without a file (example plan or new plan, in
/// its language); a path takes precedence.
pub(crate) fn window_title_named(path: Option<&str>, name: Option<&str>) -> String {
    match (path.filter(|p| !p.is_empty()), name.filter(|n| !n.is_empty())) {
        (None, Some(n)) => format!("{PRODUCT} - {n}"),
        _ => window_title(path),
    }
}

/// Sets the window title after the file was opened or saved.
#[tauri::command]
pub(crate) fn set_window_title<R: Runtime>(
    window: tauri::WebviewWindow<R>,
    path: Option<String>,
    name: Option<String>,
) -> Result<String, String> {
    let title = window_title_named(path.as_deref(), name.as_deref());
    window.set_title(&title).map_err(|e| e.to_string())?;
    Ok(title)
}

/// Remembers the path of the plan for the next start and puts it first in «Zuletzt geöffnet» (#227); an error here
/// does not disturb opening or saving.
pub(crate) fn remember_plan<R: Runtime>(app: &AppHandle<R>, path: &str) {
    if let Ok(data) = app.path().app_data_dir() {
        remember_in(&data, path);
        refresh_menu(app);
    }
}

pub(crate) fn remember_in(data_dir: &Path, path: &str) {
    change_recent(data_dir, |list| recent::push(list, path));
}

/// Changes the list of recent plans in the settings.
pub(crate) fn change_recent(data_dir: &Path, change: impl FnOnce(Vec<String>) -> Vec<String>) {
    let _ = update_settings(data_dir, |all| {
        let list = change(recent::list(all));
        recent::store(all, &list);
    });
}

/// Recent plans from the settings (empty if the data folder is unknown).
pub(crate) fn recent_plans<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    app.path()
        .app_data_dir()
        .map(|d| recent::list(&read_settings(&d)))
        .unwrap_or_default()
}

/// #227: result of «Zuletzt geöffnet → ‹Planung›»: the opened plan, or the file name if the file no longer exists
/// (the entry is then removed from the list).
#[derive(Serialize)]
pub(crate) struct RecentOpened {
    pub(crate) opened: Option<Opened>,
    pub(crate) missing: Option<String>,
}

/// #227/AK3, AK4: opens entry `index` of «Zuletzt geöffnet» like «Öffnen …» (the user interface has already asked
/// about unsaved changes).
#[tauri::command]
pub(crate) async fn open_recent<R: Runtime>(app: AppHandle<R>, index: usize) -> Result<RecentOpened, CmdError> {
    let data = app.path().app_data_dir().map_err(|e| CmdError::Text(e.to_string()))?;
    let r = open_recent_in(&data, index)?;
    refresh_menu(&app);
    Ok(r)
}

pub(crate) fn open_recent_in(data_dir: &Path, index: usize) -> Result<RecentOpened, CmdError> {
    let Some(path) = recent::list(&read_settings(data_dir)).get(index).cloned() else {
        return Ok(RecentOpened {
            opened: None,
            missing: None,
        });
    };
    if !Path::new(&path).is_file() {
        change_recent(data_dir, |mut list| {
            list.retain(|p| *p != path);
            list
        });
        return Ok(RecentOpened {
            opened: None,
            missing: Some(file_name(&path)),
        });
    }
    let o = opened_from(FilePath::Path(PathBuf::from(&path)))?;
    remember_in(data_dir, &o.path);
    Ok(RecentOpened {
        opened: Some(o),
        missing: None,
    })
}
