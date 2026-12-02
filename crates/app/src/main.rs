//! Desktop app: window with the user interface from `crates/app/ui`, commands for the engine and for files.
//! Files are chosen only through dialogs and read or written locally.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod links;
mod mcpb;
mod migrate;
mod recent;
mod update;

// #116: memory limit per test process (engine::test_alloc).
#[cfg(test)]
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use engine::api;
use engine::validate::Issue;
use serde::Serialize;
use serde_json::Value;
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuEvent, MenuItemBuilder, Submenu, SubmenuBuilder};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager, RunEvent, Runtime, State, WindowEvent};
use tauri_plugin_dialog::{DialogExt, FilePath};

fn home() -> PathBuf {
    home_from(std::env::var_os("HOME"), std::env::var_os("USERPROFILE"))
}

/// Home directory from `HOME`, otherwise `USERPROFILE` (Windows); else empty.
fn home_from(home: Option<OsString>, user_profile: Option<OsString>) -> PathBuf {
    home.or(user_profile).map(PathBuf::from).unwrap_or_default()
}

/// Directory of the project file (for relative paths to time series).
fn base_dir(plan_path: Option<&str>) -> PathBuf {
    plan_path
        .and_then(|p| Path::new(p).parent().map(Path::to_path_buf))
        .unwrap_or_else(home)
}

/// #171: Error of a command for the user interface: a message of the engine (`{code, params, text}`, the user
/// interface translates it by the code) or a text of the operating system or of Tauri.
#[derive(Debug, PartialEq, Serialize)]
#[serde(untagged)]
enum CmdError {
    Message(engine::message::Message),
    Text(String),
}

#[cfg(test)]
impl CmdError {
    fn text(&self) -> &str {
        match self {
            CmdError::Message(m) => m.text(),
            CmdError::Text(s) => s,
        }
    }
}

impl From<String> for CmdError {
    fn from(s: String) -> Self {
        CmdError::Text(s)
    }
}

impl From<engine::Error> for CmdError {
    fn from(e: engine::Error) -> Self {
        CmdError::Message(e.message())
    }
}

impl From<engine::message::Message> for CmdError {
    fn from(m: engine::message::Message) -> Self {
        CmdError::Message(m)
    }
}

/// Folder of the data library (in the app's data directory, e.g. on macOS
/// `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`).
fn library_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    ensure_library_dir(&data)
}

/// Creates the subfolder «Zeitreihen» in the data directory (if needed) and returns it. #206: folder and settings file
/// as on the command line (`engine::appdata`).
fn ensure_library_dir(data_dir: &Path) -> Result<PathBuf, String> {
    let dir = engine::appdata::library_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

/// File with the user interface settings in the data directory (settings only, no plan data).
const SETTINGS_FILE: &str = engine::appdata::SETTINGS_FILE;

use engine::appdata::read_settings;

/// Sets a setting and writes the file.
fn write_setting(data_dir: &Path, key: &str, value: Value) -> Result<(), String> {
    update_settings(data_dir, |all| {
        all.insert(key.to_string(), value);
    })
}

/// Reads the settings, changes them with `change` and writes the file; the other settings stay as they are.
fn update_settings(data_dir: &Path, change: impl FnOnce(&mut serde_json::Map<String, Value>)) -> Result<(), String> {
    let mut all = read_settings(data_dir);
    change(&mut all);
    std::fs::create_dir_all(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let file = data_dir.join(SETTINGS_FILE);
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
}

#[tauri::command]
async fn settings_get<R: Runtime>(app: AppHandle<R>) -> Result<Value, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(Value::Object(read_settings(&data)))
}

/// #309/AK3: searches for a new version in the background, only with the consent of the user (`update`).
#[tauri::command]
async fn update_check<R: Runtime>(app: AppHandle<R>) -> Option<update::Offer> {
    let data = app.path().app_data_dir().ok()?;
    update::check(&read_settings(&data), app.try_state::<update::Search>().as_deref()).await
}

/// #309/AK3, AK6: installs the version found and starts the app again; on an error the reason for the user.
#[tauri::command]
async fn update_install<R: Runtime>(app: AppHandle<R>) -> Result<(), update::Failure> {
    let data = app.path().app_data_dir().map_err(|e| update::Failure {
        key: "update.failed",
        reason: e.to_string(),
    })?;
    update::install(&read_settings(&data), app.try_state::<update::Search>().as_deref()).await
}

#[tauri::command]
async fn settings_set<R: Runtime>(app: AppHandle<R>, key: String, value: Value) -> Result<(), String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    write_setting(&data, &key, value)
}

/// Older setting holding the path of the plan last opened or saved; since #227 the list `recentPlans` replaces it.
#[cfg(test)]
const LAST_PLAN_KEY: &str = recent::LEGACY_KEY;
/// Name of the bundled neutral example plan (resource in the app bundle).
const EXAMPLE_RESOURCE: &str = "new.vplan";

/// Plan at startup: path (empty for the example plan), content and a notice for the user interface.
/// `first`: very first start (#70); the user interface then shows the welcome dialog.
#[derive(Serialize, Debug, PartialEq)]
struct Startup {
    path: Option<String>,
    plan: Value,
    notice: Option<Notice>,
    first: bool,
}

/// #170: notice as key of the text table with the file name; the user interface shows it in its language.
#[derive(Serialize, Debug, PartialEq)]
struct Notice {
    key: &'static str,
    file: String,
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Determines the plan at startup. A file passed at startup (double-click, command line) takes precedence, otherwise
/// the first entry of the recent plans applies (#227). Without a remembered file the example plan applies (without notice); likewise if the
/// file is missing or unreadable (with notice). The remembered path itself stays unchanged.
/// #70: If there is no settings file yet and no file was passed, this is the very first start.
fn startup_from(data_dir: &Path, given: Option<PathBuf>, example: impl FnOnce() -> Value) -> Startup {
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
fn bundled_example<R: Runtime>(app: &AppHandle<R>) -> Value {
    app.path()
        .resolve(EXAMPLE_RESOURCE, BaseDirectory::Resource)
        .ok()
        .and_then(|p| api::read_plan(&p).ok())
        .unwrap_or_else(api::example_plan)
}

#[tauri::command]
async fn startup_plan<R: Runtime>(app: AppHandle<R>, pending: State<'_, PendingOpen>) -> Result<Startup, String> {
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
struct PendingOpen(Mutex<Option<PathBuf>>);

impl PendingOpen {
    fn set(&self, p: PathBuf) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(p);
    }

    fn take(&self) -> Option<PathBuf> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }
}

/// Extensions of plan files; `rplan` is the old extension (legacy: RetirementPlanner), it stays readable.
const PLAN_EXTENSIONS: [&str; 2] = ["vplan", "rplan"];

fn is_plan_file(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PLAN_EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// First plan file among the startup arguments (Windows and Linux pass the file this way).
fn plan_arg(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    args.into_iter().skip(1).map(PathBuf::from).find(|p| is_plan_file(p))
}

/// Open a file from the operating system (macOS: double-click while the app is running or starting). If the user
/// interface is already running, it opens the file via the event «open-file»; at startup it fetches it with `startup_plan`.
#[cfg(any(test, target_os = "macos", target_os = "ios"))]
fn open_from_system<R: Runtime>(app: &AppHandle<R>, path: PathBuf) {
    app.state::<PendingOpen>().set(path.clone());
    let _ = app.emit("open-file", path.to_string_lossy());
}

/// Opens a file reported by the system (event «open-file»), without a dialog.
#[tauri::command]
async fn open_path<R: Runtime>(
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
const PRODUCT: &str = "VivaPlan";

/// Window title: «VivaPlan - ‹file name›», without a file just «VivaPlan».
fn window_title(path: Option<&str>) -> String {
    match path.filter(|p| !p.is_empty()) {
        Some(p) => format!("{PRODUCT} - {}", file_name(p)),
        None => PRODUCT.to_string(),
    }
}

/// Sets the window title after the file was opened or saved.
#[tauri::command]
fn set_window_title<R: Runtime>(window: tauri::WebviewWindow<R>, path: Option<String>) -> Result<String, String> {
    let title = window_title(path.as_deref());
    window.set_title(&title).map_err(|e| e.to_string())?;
    Ok(title)
}

/// Remembers the path of the plan for the next start and puts it first in «Zuletzt geöffnet» (#227); an error here
/// does not disturb opening or saving.
fn remember_plan<R: Runtime>(app: &AppHandle<R>, path: &str) {
    if let Ok(data) = app.path().app_data_dir() {
        remember_in(&data, path);
        refresh_menu(app);
    }
}

fn remember_in(data_dir: &Path, path: &str) {
    change_recent(data_dir, |list| recent::push(list, path));
}

/// Changes the list of recent plans in the settings.
fn change_recent(data_dir: &Path, change: impl FnOnce(Vec<String>) -> Vec<String>) {
    let _ = update_settings(data_dir, |all| {
        let list = change(recent::list(all));
        recent::store(all, &list);
    });
}

/// Recent plans from the settings (empty if the data folder is unknown).
fn recent_plans<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    app.path()
        .app_data_dir()
        .map(|d| recent::list(&read_settings(&d)))
        .unwrap_or_default()
}

/// #227: result of «Zuletzt geöffnet → ‹Planung›»: the opened plan, or the file name if the file no longer exists
/// (the entry is then removed from the list).
#[derive(Serialize)]
struct RecentOpened {
    opened: Option<Opened>,
    missing: Option<String>,
}

/// #227/AK3, AK4: opens entry `index` of «Zuletzt geöffnet» like «Öffnen …» (the user interface has already asked
/// about unsaved changes).
#[tauri::command]
async fn open_recent<R: Runtime>(app: AppHandle<R>, index: usize) -> Result<RecentOpened, CmdError> {
    let data = app.path().app_data_dir().map_err(|e| CmdError::Text(e.to_string()))?;
    let r = open_recent_in(&data, index)?;
    refresh_menu(&app);
    Ok(r)
}

fn open_recent_in(data_dir: &Path, index: usize) -> Result<RecentOpened, CmdError> {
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

/// State for quitting: unsaved changes (reported by the user interface) and the permission to quit.
#[derive(Default)]
struct Quit {
    dirty: AtomicBool,
    confirmed: AtomicBool,
}

impl Quit {
    /// Quitting needs a confirmation as long as changes are unsaved and quitting has not been permitted.
    fn must_ask(&self) -> bool {
        self.dirty.load(Ordering::SeqCst) && !self.confirmed.load(Ordering::SeqCst)
    }
}

#[tauri::command]
fn set_dirty(quit: State<'_, Quit>, dirty: bool) {
    quit.dirty.store(dirty, Ordering::SeqCst);
}

/// Quits the app without further confirmation (the user interface has saved or discarded).
#[tauri::command]
fn quit_app<R: Runtime>(app: AppHandle<R>, quit: State<'_, Quit>) {
    quit.confirmed.store(true, Ordering::SeqCst);
    app.exit(0);
}

/// #141: smoke test of the shipped app (`--smoke`): the user interface starts, calculates the example plan and reports the
/// result with `smoke_done`. The app then exits with code 0 (ok) or 1 (error); without a report after
/// [`SMOKE_TIMEOUT`] with code 2.
#[derive(Default)]
struct Smoke(bool);

const SMOKE_FLAG: &str = "--smoke";
const SMOKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

fn smoke_requested(args: impl IntoIterator<Item = OsString>) -> bool {
    args.into_iter().skip(1).any(|a| a == SMOKE_FLAG)
}

/// Reports the result of the smoke test on the console and, if `VIVAPLAN_SMOKE_OUT` is set, in that file
/// (on Windows the app has no console).
fn smoke_report(line: &str) {
    println!("{line}");
    if let Some(out) = std::env::var_os("VIVAPLAN_SMOKE_OUT") {
        let _ = std::fs::write(out, format!("{line}\n"));
    }
}

/// Output and exit code of the smoke test.
fn smoke_outcome(ok: bool, message: &str) -> (String, i32) {
    (
        format!("VivaPlan-Rauchtest: {} – {message}", if ok { "ok" } else { "FEHLER" }), // i18n: allow (smoke test, only in the log)
        if ok { 0 } else { 1 },
    )
}

#[tauri::command]
fn smoke_done<R: Runtime>(app: AppHandle<R>, quit: State<'_, Quit>, ok: bool, message: String) {
    // Only in the smoke test (`main` sets the state); otherwise without effect.
    if !app.try_state::<Smoke>().is_some_and(|s| s.0) {
        return;
    }
    let (line, code) = smoke_outcome(ok, &message);
    smoke_report(&line);
    quit.confirmed.store(true, Ordering::SeqCst);
    app.exit(code);
}

/// Sends «quit-requested» to the user interface if there are unsaved changes; `true` means: stop quitting.
fn ask_before_exit<R: Runtime>(app: &AppHandle<R>) -> bool {
    let ask = app.state::<Quit>().must_ask();
    if ask {
        let _ = app.emit("quit-requested", ());
    }
    ask
}

/// Quitting through the system (e.g. Dock or logout): with unsaved changes stop and ask.
fn on_run_event<R: Runtime>(app: &AppHandle<R>, event: RunEvent) {
    match event {
        RunEvent::ExitRequested { api, .. } if ask_before_exit(app) => api.prevent_exit(),
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        RunEvent::Opened { urls } => {
            if let Some(p) = urls
                .iter()
                .filter_map(|u| u.to_file_path().ok())
                .find(|p| is_plan_file(p))
            {
                open_from_system(app, p);
            }
        }
        _ => {}
    }
}

/// Close button of the window: with unsaved changes keep the window open and ask.
fn on_window_event<R: Runtime>(window: &tauri::Window<R>, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        if ask_before_exit(window.app_handle()) {
            api.prevent_close();
        }
    }
}

/// Menu item «Beenden» (⌘Q): asks if there are unsaved changes, otherwise quits immediately.
fn quit_from_menu<R: Runtime>(app: &AppHandle<R>) {
    if !ask_before_exit(app) {
        app.exit(0);
    }
}

/// Description of a file dialog: title and file filters (name and extensions). Title and filter name are keys of the
/// text table (#170).
struct Dialog {
    title: &'static str,
    filter: &'static str,
    extensions: &'static [&'static str],
}

const SHILLER_DIALOG: Dialog = Dialog {
    title: "dialog.shiller",
    filter: "dialog.shillerFilter",
    extensions: &["xls", "xlsx", "ods"],
};
const SNB_DIALOG: Dialog = Dialog {
    title: "dialog.snb",
    filter: "dialog.snbFilter",
    extensions: &["csv"],
};
const OPEN_DIALOG: Dialog = Dialog {
    title: "dialog.open",
    filter: "dialog.planFilter",
    extensions: &["vplan", "rplan", "json"], // legacy: RetirementPlanner (rplan)
};
const SAVE_DIALOG: Dialog = Dialog {
    title: "dialog.save",
    filter: "dialog.planFilter",
    extensions: &["vplan"],
};
const LEGACY_DIALOG: Dialog = Dialog {
    title: "dialog.legacy",
    filter: "dialog.legacyFilter",
    extensions: &["json"],
};
const SERIES_DIALOG: Dialog = Dialog {
    title: "dialog.series",
    filter: "dialog.seriesFilter",
    extensions: &["csv"],
};

/// File picker of the operating system. Behind a trait so that tests can return fixed paths;
/// `None` means: dialog cancelled.
trait Dialogs: Send + Sync {
    fn pick_file(&self, dialog: &Dialog) -> Option<FilePath>;
    fn pick_files(&self, dialog: &Dialog) -> Option<Vec<FilePath>>;
    fn save_file(&self, dialog: &Dialog, file_name: &str) -> Option<FilePath>;
    /// #263/AK4: a folder, the dialog opened at `start`.
    fn pick_folder(&self, title: &str, start: Option<&Path>) -> Option<FilePath>;
}

/// The shared managed file picker service (see `install_dialogs`).
type Picker = Arc<dyn Dialogs>;

/// Real dialogs via `tauri-plugin-dialog` (blocking, open windows of the operating system).
struct NativeDialogs<R: Runtime>(AppHandle<R>);

impl<R: Runtime> NativeDialogs<R> {
    fn builder(&self, dialog: &Dialog) -> tauri_plugin_dialog::FileDialogBuilder<R> {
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
fn install_dialogs<R: Runtime>(app: &tauri::App<R>) {
    let picker: Picker = Arc::new(NativeDialogs(app.handle().clone()));
    app.manage(picker);
}

fn path_string(p: FilePath) -> Result<PathBuf, String> {
    p.into_path().map_err(|e| e.to_string())
}

/// Suggested file name (without extension) from the project name, otherwise `default`.
fn plan_name<'a>(plan: &'a Value, default: &'a str) -> &'a str {
    plan.pointer("/project/name")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default)
}

/// Adds the extension «vplan» if the chosen path has none; «.rplan» becomes «.vplan» so that an old file
/// is never overwritten.
fn with_default_extension(mut p: PathBuf) -> PathBuf {
    if p.extension().is_none() || legacy_stem(&p.to_string_lossy()).is_some() {
        p.set_extension("vplan");
    }
    p
}

/// legacy: RetirementPlanner – name (without extension) of an old .rplan file, otherwise `None`.
fn legacy_stem(path: &str) -> Option<String> {
    let p = Path::new(path);
    p.extension()
        .and_then(|e| e.to_str())
        .filter(|e| e.eq_ignore_ascii_case("rplan"))?;
    p.file_stem().map(|s| s.to_string_lossy().into_owned())
}

/// Base folder for data paths of an old config.json: the folder of the file or its parent folder,
/// depending on where the referenced file is.
fn legacy_base(path: &Path, text: &str) -> PathBuf {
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
struct Opened {
    path: String,
    plan: Value,
}

/// Version and time of the build for the «About» window; #213: path of the command line for «Mit KI verbinden»;
/// #263: the plan folder it suggests.
#[tauri::command]
fn app_info<R: Runtime>(app: AppHandle<R>) -> Value {
    let cli = std::env::current_exe()
        .ok()
        .and_then(|exe| cli_next_to(&exe, std::env::var_os("APPIMAGE").is_some()));
    let plans = plan_dir(&recent_plans(&app), app.path().document_dir().ok());
    serde_json::json!({
        "version": app.package_info().version.to_string(),
        "buildEpoch": env!("PP_BUILD_EPOCH").parse::<u64>().unwrap_or(0),
        "cliPath": cli.map(|p| p.display().to_string()),
        "planDir": plans.map(|p| p.display().to_string()),
    })
}

/// #263/AK4: the plan folder suggested in «Mit KI verbinden»: the folder of the plan opened last (the first of the
/// recent plans whose folder still exists), otherwise the documents folder.
fn plan_dir(recent: &[String], documents: Option<PathBuf>) -> Option<PathBuf> {
    recent
        .iter()
        .filter_map(|p| Path::new(p).parent())
        .find(|d| !d.as_os_str().is_empty() && d.is_dir())
        .map(Path::to_path_buf)
        .or(documents)
}

/// #270: Key the beta tokens are checked with (`engine::beta::key`; the tests use the test key).
struct BetaKey(Option<engine::beta::VerifyingKey>);

/// #270: Whether the app needs an activation and the activation in the data folder of the app (AK1, AK5, AK10).
#[tauri::command]
fn beta_status<R: Runtime>(app: AppHandle<R>, key: State<'_, BetaKey>) -> engine::beta::Status {
    let dir = app.path().app_data_dir().ok();
    engine::beta::Status::of(dir.as_deref(), key.0.as_ref())
}

/// #270: Redeems a beta token and saves the activation in the data folder of the app (shared with `vivaplan mcp`).
#[tauri::command]
fn beta_activate<R: Runtime>(
    app: AppHandle<R>,
    key: State<'_, BetaKey>,
    token: String,
) -> Result<engine::beta::Status, CmdError> {
    let dir = app.path().app_data_dir().map_err(|e| CmdError::Text(e.to_string()))?;
    let (claims, activation) =
        engine::beta::activate(&dir, &token, key.0.as_ref(), &engine::beta::today()).map_err(CmdError::Message)?;
    Ok(engine::beta::Status::activated(&claims, &activation))
}

/// #263/AK4: «Ordner wählen …» in «Mit KI verbinden»: the chosen plan folder, `None` if cancelled.
#[tauri::command]
async fn pick_plan_folder(dialogs: State<'_, Picker>, start: Option<String>) -> Result<Option<String>, CmdError> {
    let folder = dialogs.pick_folder("dialog.planFolder", start.as_deref().map(Path::new));
    Ok(folder.map(path_string).transpose()?.map(|p| p.display().to_string()))
}

/// #213: the command line `vivaplan` next to the program `exe` of the app (all packages put it there, #206), if it
/// exists. None for a path that does not last: an AppImage (mounted only while it runs) and an app that macOS
/// started from a random folder (App Translocation, app not moved out of the download folder).
fn cli_next_to(exe: &Path, appimage: bool) -> Option<PathBuf> {
    let cli = exe
        .parent()?
        .join(if cfg!(windows) { "vivaplan.exe" } else { "vivaplan" });
    let lasting = !appimage && !cli.components().any(|c| c.as_os_str() == "AppTranslocation");
    (lasting && cli.is_file()).then_some(cli)
}

/// #237: opens an entry of the fixed list of addresses (`ui/links.json`) in the default browser of the system; the
/// user interface passes only the id. Without the plugin's JavaScript interface, so no permission is needed.
#[tauri::command]
fn open_link(id: String) -> Result<(), String> {
    links::open_with(&id, |url| {
        tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
    })
}

/// #384: path of the one-click package for Claude Desktop in the bundle (only the macOS bundle has one).
fn mcpb_package<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.path().resolve(mcpb::RESOURCE, BaseDirectory::Resource).ok()
}

/// #384/AK2: whether the package in Claude Desktop is outdated and whether the bundle has one to offer.
#[tauri::command]
fn mcpb_status<R: Runtime>(app: AppHandle<R>) -> mcpb::Status {
    let data = app.path().app_data_dir().ok();
    mcpb::status(data.as_deref(), mcpb_package(&app).as_deref())
}

/// #384/AK3: opens the package of the bundle with the default program (Claude Desktop shows its installation dialog).
#[tauri::command]
fn mcpb_install<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    mcpb::install_with(mcpb_package(&app).as_deref(), |p| {
        tauri_plugin_opener::open_path(p, None::<&str>).map_err(|e| e.to_string())
    })
}

/// Computing time per run, for the duration estimate of scenarios and optimization.
#[tauri::command]
async fn bench_plan<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
) -> Result<api::BenchOut, CmdError> {
    let lib = library_dir(&app).ok();
    api::bench(&plan, &base_dir(path.as_deref()), lib.as_deref()).map_err(CmdError::from)
}

/// State of a calculation (simulation or optimization); without an id the one started last.
#[tauri::command]
fn progress_get(job_id: Option<u64>) -> engine::progress::Progress {
    match job_id {
        Some(id) => engine::progress::snapshot_of(id),
        None => engine::progress::snapshot(),
    }
}

/// Cancels a calculation (with an id only that one, otherwise all running ones).
#[tauri::command]
fn cancel_job(job_id: Option<u64>) {
    match job_id {
        Some(id) => {
            engine::progress::cancel_job(id);
        }
        None => engine::progress::cancel(),
    }
}

/// Parameters of the strategies with default ranges and the values of the plan.
#[tauri::command]
fn opt_params(plan: Value) -> Vec<engine::optimize::CatalogStrategy> {
    api::opt_params(&plan)
}

#[tauri::command]
fn example_plan() -> Value {
    api::example_plan()
}

/// #269/AK1: empty plan for «Neu», starting in `start` (YYYY-MM, the current month of the user interface).
#[tauri::command]
fn blank_plan(start: Option<String>) -> Result<Value, CmdError> {
    Ok(engine::dispatch::call(
        "blank_plan",
        &serde_json::json!({ "start": start }),
        Path::new(""),
        Path::new(""),
    )?)
}

/// #138: templates of the property gains tax.
#[tauri::command]
fn gain_templates() -> Value {
    api::gain_templates()
}

/// #396: defaults of the settings and of the results of the optimization.
#[tauri::command]
fn defaults() -> engine::settings::Defaults {
    api::defaults()
}

/// #63: cantons and municipalities of the tax data file.
#[tauri::command]
fn tax_locations() -> engine::taxdata::LocationsOut {
    api::tax_locations()
}

#[tauri::command]
fn validate(plan: Value) -> Vec<Issue> {
    api::validate(&plan)
}

/// Brings an older plan up to date when loading (#52, #51).
#[tauri::command]
fn upgrade_plan(plan: Value) -> api::UpgradeOut {
    api::upgrade_plan(&plan)
}

/// #274: Deductions from the last tax bill.
#[tauri::command]
fn tax_bill(plan: Value, bill: Value) -> engine::taxbill::TaxBillOut {
    engine::taxbill::tax_bill(&plan, &bill)
}

#[tauri::command]
async fn preview<R: Runtime>(app: AppHandle<R>, plan: Value, path: Option<String>) -> api::PreviewOut {
    let lib = library_dir(&app).ok();
    api::preview(&plan, &base_dir(path.as_deref()), lib.as_deref())
}

/// #335: amount per month with the estimated taxes per row of the spending.
#[tauri::command]
async fn spending_taxes<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
) -> Vec<engine::spendtax::SpendingTax> {
    let lib = library_dir(&app).ok();
    api::spending_taxes(&plan, &base_dir(path.as_deref()), lib.as_deref())
}

#[tauri::command]
async fn run_simulation<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
    job_id: Option<u64>,
) -> api::RunOut {
    let lib = library_dir(&app).ok();
    api::run_as(job_id, &plan, &base_dir(path.as_deref()), lib.as_deref())
}

#[tauri::command]
async fn rerun_paths<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    picks: Vec<(u32, usize)>,
    path: Option<String>,
) -> api::RerunOut {
    let lib = library_dir(&app).ok();
    api::rerun_paths(&plan, &picks, &base_dir(path.as_deref()), lib.as_deref())
}

/// #209: Yearly values of a run (nominal and real).
#[tauri::command]
fn yearly(run: Value) -> Result<engine::digest::Yearly, CmdError> {
    Ok(api::yearly(&run)?)
}

/// #209: Digest of a result: key figures and verdict.
#[tauri::command]
fn digest(result: Value) -> Result<Option<engine::digest::Digest>, CmdError> {
    Ok(api::digest(&result)?)
}

/// #209: Comparison of saved results.
#[tauri::command]
fn compare_results(items: Value) -> Result<engine::digest::Comparison, CmdError> {
    Ok(api::compare(&items)?)
}

#[tauri::command]
async fn optimize<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    mut request: Value,
    path: Option<String>,
    job_id: Option<u64>,
) -> Result<engine::optimize::Report, CmdError> {
    let lib = library_dir(&app).ok();
    if let (Some(id), Some(obj)) = (job_id, request.as_object_mut()) {
        obj.insert("jobId".into(), id.into());
    }
    api::optimize(&plan, &request, &base_dir(path.as_deref()), lib.as_deref()).map_err(CmdError::from)
}

#[tauri::command]
fn series_info<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    plan_path: Option<String>,
    inflation_from: Option<f64>,
) -> Result<engine::library::SeriesInfo, CmdError> {
    let lib = library_dir(&app).ok();
    // #279: first year of the inflation in the parametric model from the settings
    let from = engine::settings::Limits {
        inflation_from: inflation_from.unwrap_or(engine::settings::DEFAULT_INFLATION_FROM),
        ..Default::default()
    }
    .inflation_from_year();
    api::series_info(&path, &base_dir(plan_path.as_deref()), lib.as_deref(), from).map_err(CmdError::from)
}

#[tauri::command]
async fn library_list<R: Runtime>(app: AppHandle<R>) -> Result<api::LibraryOut, CmdError> {
    list_in(&library_dir(&app)?)
}

/// Content of the data library in folder `dir` (creates the shipped time series if needed).
fn list_in(dir: &Path) -> Result<api::LibraryOut, CmdError> {
    api::library_list(dir).map_err(CmdError::from)
}

/// Runs `then` only if something was chosen in the dialog (`pick` then returns `Some`).
fn picked<T, U>(
    pick: impl FnOnce() -> Option<T>,
    then: impl FnOnce(T) -> Result<U, CmdError>,
) -> Result<Option<U>, CmdError> {
    pick().map(then).transpose()
}

#[tauri::command]
async fn import_shiller<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
) -> Result<Option<engine::library::ImportReport>, CmdError> {
    picked(
        || dialogs.pick_file(&SHILLER_DIALOG),
        |file| shiller_from(&library_dir(&app)?, file),
    )
}

fn shiller_from(library: &Path, file: FilePath) -> Result<engine::library::ImportReport, CmdError> {
    api::import_shiller(library, &path_string(file)?).map_err(CmdError::from)
}

#[tauri::command]
async fn import_snb<R: Runtime>(
    app: AppHandle<R>,
    dialogs: State<'_, Picker>,
) -> Result<Option<engine::library::ImportReport>, CmdError> {
    picked(
        || dialogs.pick_files(&SNB_DIALOG),
        |files| snb_from(&library_dir(&app)?, files),
    )
}

fn snb_from(library: &Path, files: Vec<FilePath>) -> Result<engine::library::ImportReport, CmdError> {
    let files = files.into_iter().map(path_string).collect::<Result<Vec<_>, _>>()?;
    api::import_snb(library, &files).map_err(CmdError::from)
}

#[tauri::command]
async fn open_plan<R: Runtime>(app: AppHandle<R>, dialogs: State<'_, Picker>) -> Result<Option<Opened>, CmdError> {
    let opened = picked(|| dialogs.pick_file(&OPEN_DIALOG), opened_from)?;
    if let Some(o) = &opened {
        remember_plan(&app, &o.path);
    }
    Ok(opened)
}

fn opened_from(file: FilePath) -> Result<Opened, CmdError> {
    let path = path_string(file)?;
    let plan = api::read_plan(&path)?;
    Ok(Opened {
        path: path.to_string_lossy().into_owned(),
        plan,
    })
}

#[tauri::command]
async fn save_plan<R: Runtime>(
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

/// Saves under the given path, otherwise under the one chosen in the dialog (`pick`, with a suggested name).
/// #44: If the given path is an old .rplan file, the dialog asks like «Speichern unter» and suggests the same
/// name (with .vplan); the .rplan file stays unchanged.
fn save_with(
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

fn write_to(target: &Path, plan: &Value) -> Result<String, CmdError> {
    api::write_plan(target, plan)?;
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
async fn import_legacy(dialogs: State<'_, Picker>, start_year: i32) -> Result<Option<api::ImportOut>, CmdError> {
    picked(
        || dialogs.pick_file(&LEGACY_DIALOG),
        |file| legacy_from(file, start_year),
    )
}

fn legacy_from(file: FilePath, start_year: i32) -> Result<api::ImportOut, CmdError> {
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

fn series_choice(file: FilePath) -> Result<String, CmdError> {
    Ok(path_string(file)?.to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_series(dialogs: State<'_, Picker>) -> Result<Option<String>, CmdError> {
    picked(|| dialogs.pick_file(&SERIES_DIALOG), series_choice)
}

/// A menu entry: id, key of the text table and keyboard shortcut (empty = none).
type Entry = (&'static str, &'static str, &'static str);

/// Separator in the menu tables.
const SEP: Entry = ("", "", "");

const FILE_MENU: [Entry; 8] = [
    ("new", "menu.file.new", "CmdOrCtrl+N"),
    ("open", "menu.file.open", "CmdOrCtrl+O"),
    SEP,
    ("save", "menu.file.save", "CmdOrCtrl+S"),
    ("saveas", "menu.file.saveAs", "CmdOrCtrl+Shift+S"),
    SEP,
    ("import", "menu.file.import", "CmdOrCtrl+I"),
    ("run", "menu.file.run", "CmdOrCtrl+Enter"),
];

/// #227: «Zuletzt geöffnet» follows the first entries of «Datei» («Neue Planung», «Öffnen…»).
const RECENT_AFTER: usize = 2;

/// #25: application-wide settings (limits for AHV payout, pension fund payout, maximum amount pillar 3a).
/// #59: on macOS in the application menu, on Windows and Linux at the end of «Datei».
const SETTINGS: Entry = ("settings", "menu.settings", "CmdOrCtrl+,");

/// Entries of the menu «Datei» per system (without «Beenden», which follows as a system entry).
fn file_entries() -> Vec<Entry> {
    let tail: &[Entry] = if cfg!(target_os = "macos") {
        &[]
    } else {
        &[SEP, SETTINGS]
    };
    FILE_MENU.iter().chain(tail).copied().collect()
}

const EDIT_MENU: [Entry; 3] = [
    ("undo", "menu.edit.undo", "CmdOrCtrl+Z"),
    ("redo", "menu.edit.redo", "CmdOrCtrl+Shift+Z"),
    SEP,
];

/// Id of the menu item «Beenden»; the app handles it itself (confirmation with unsaved changes).
const QUIT_ID: &str = "quit";

/// Own rows of the application menu (macOS): «Über» and «Einstellungen…» with separators; the rest are
/// system entries.
#[cfg(target_os = "macos")]
const APP_MENU: [Entry; 4] = [("about", "menu.about", ""), SEP, SETTINGS, SEP];

const FILE_TITLE: &str = "menu.file";
const QUIT_TEXT: &str = "menu.quit";
const EDIT_TITLE: &str = "menu.edit";
const VIEW_TITLE: &str = "menu.view";
const HELP_TITLE: &str = "menu.help";

/// #70/#71: «Willkommen …» opens the welcome dialog, «Erste Schritte» shows the checklist.
/// #237: «VivaPlan unterstützen…» opens the donation link in the browser, before «Über VivaPlan».
/// #240: «Einführungsvideos …» opens the dialog with the introductory videos, after «Erste Schritte».
/// #213: «Mit KI verbinden …» opens the setup instructions for AI programs, after the videos.
const HELP_MENU: [Entry; 11] = [
    ("helpctx", "menu.help.topic", "F1"),
    ("manual", "menu.help.manual", "CmdOrCtrl+Shift+/"),
    ("help", "menu.help.shortcuts", "CmdOrCtrl+/"),
    SEP,
    ("welcome", "menu.help.welcome", ""),
    ("steps", "menu.help.steps", ""),
    ("videos", "menu.help.videos", ""),
    ("connectai", "menu.help.connectAi", ""),
    SEP,
    ("support", "menu.help.support", ""),
    ("about", "menu.about", ""),
];

/// Builds a submenu from a table; `title` is already translated, the entries are translated into `lang`.
fn submenu<'a, R: Runtime>(
    app: &'a AppHandle<R>,
    lang: &str,
    title: &str,
    entries: &[Entry],
) -> tauri::Result<SubmenuBuilder<'a, R, AppHandle<R>>> {
    add_entries(SubmenuBuilder::new(app, title), app, lang, entries)
}

/// Adds the entries of a table to a submenu.
fn add_entries<'a, R: Runtime>(
    mut b: SubmenuBuilder<'a, R, AppHandle<R>>,
    app: &'a AppHandle<R>,
    lang: &str,
    entries: &[Entry],
) -> tauri::Result<SubmenuBuilder<'a, R, AppHandle<R>>> {
    for (id, key, accel) in entries {
        if id.is_empty() {
            b = b.separator();
            continue;
        }
        let mut item = MenuItemBuilder::with_id(*id, i18n::tr(lang, key));
        if !accel.is_empty() {
            item = item.accelerator(*accel);
        }
        b = b.item(&item.build(app)?);
    }
    Ok(b)
}

/// Prefix of the ids of the entries in «Datei → Zuletzt geöffnet»; the user interface opens them (`recent-<index>`).
const RECENT_ID: &str = "recent-";
/// Id of «Liste löschen» in «Zuletzt geöffnet»; the app handles it itself.
const RECENT_CLEAR_ID: &str = "recent-clear";
/// Id of the disabled entry «Keine Einträge».
const RECENT_EMPTY_ID: &str = "recent-none";

/// #227/AK1, AK5: entries of «Datei → Zuletzt geöffnet»: the plans (most recent first), then a separator (empty
/// id) and «Liste löschen»; without plans only the disabled entry «Keine Einträge». (id, text, enabled)
fn recent_entries(lang: &str, list: &[String]) -> Vec<(String, String, bool)> {
    if list.is_empty() {
        return vec![(RECENT_EMPTY_ID.into(), i18n::tr(lang, "menu.file.recentEmpty"), false)];
    }
    recent::labels(list)
        .into_iter()
        .enumerate()
        .map(|(i, text)| (format!("{RECENT_ID}{i}"), text, true))
        .chain([
            (String::new(), String::new(), false),
            (RECENT_CLEAR_ID.into(), i18n::tr(lang, "menu.file.recentClear"), true),
        ])
        .collect()
}

/// Submenu «Zuletzt geöffnet».
fn recent_menu<R: Runtime>(app: &AppHandle<R>, lang: &str, list: &[String]) -> tauri::Result<Submenu<R>> {
    let mut b = SubmenuBuilder::new(app, i18n::tr(lang, "menu.file.recent"));
    for (id, text, enabled) in recent_entries(lang, list) {
        b = if id.is_empty() {
            b.separator()
        } else {
            b.item(&MenuItemBuilder::with_id(id, text).enabled(enabled).build(app)?)
        };
    }
    b.build()
}

/// Prefix of the ids of the entries in «Ansicht → Sprache»; the user interface handles them (`language-<choice>`).
const LANGUAGE_ID: &str = "language-";

/// #170/AK9: entries of «Ansicht → Sprache»: «wie System» and the available languages, each named in its own
/// language; the active choice is checked. (id, text, checked)
fn language_entries(lang: &str, choice: &str) -> Vec<(String, String, bool)> {
    std::iter::once((i18n::SYSTEM.to_string(), i18n::tr(lang, "language.system")))
        .chain(i18n::languages())
        .map(|(code, text)| (format!("{LANGUAGE_ID}{code}"), text, code == choice))
        .collect()
}

/// Submenu «Sprache» with check marks.
fn language_menu<R: Runtime>(app: &AppHandle<R>, lang: &str, choice: &str) -> tauri::Result<Submenu<R>> {
    let mut b = SubmenuBuilder::new(app, i18n::tr(lang, "menu.view.language"));
    for (i, (id, text, checked)) in language_entries(lang, choice).into_iter().enumerate() {
        if i == 1 {
            b = b.separator();
        }
        b = b.item(&CheckMenuItemBuilder::with_id(id, text).checked(checked).build(app)?);
    }
    b.build()
}

/// Menu with the usual keyboard shortcuts, in the language `lang`; `choice` is checked in «Ansicht → Sprache»,
/// `recent` fills «Datei → Zuletzt geöffnet» (#227). Own entries report to the user interface as event «menu» with
/// their id; cut, copy and paste are handled by the system.
fn menu<R: Runtime>(app: &AppHandle<R>, lang: &str, choice: &str, recent: &[String]) -> tauri::Result<Menu<R>> {
    let tr = |key: &str| i18n::tr(lang, key);
    let quit = MenuItemBuilder::with_id(QUIT_ID, tr(QUIT_TEXT))
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;
    let entries = file_entries();
    let (head, tail) = entries.split_at(RECENT_AFTER);
    let file = submenu(app, lang, &tr(FILE_TITLE), head)?.item(&recent_menu(app, lang, recent)?);
    let file = add_entries(file, app, lang, tail)?;
    #[cfg(not(target_os = "macos"))]
    let file = file.separator().item(&quit).build()?;
    #[cfg(target_os = "macos")]
    let file = file.build()?;
    let edit = submenu(app, lang, &tr(EDIT_TITLE), &EDIT_MENU)?
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    let view = SubmenuBuilder::new(app, tr(VIEW_TITLE))
        .item(&language_menu(app, lang, choice)?)
        .build()?;
    let help = submenu(app, lang, &tr(HELP_TITLE), &HELP_MENU)?.build()?;
    #[cfg(target_os = "macos")]
    {
        let app_menu = submenu(app, lang, PRODUCT, &APP_MENU)?
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .item(&quit)
            .build()?;
        Menu::with_items(app, &[&app_menu, &file, &edit, &view, &help])
    }
    #[cfg(not(target_os = "macos"))]
    Menu::with_items(app, &[&file, &edit, &view, &help])
}

/// #170/AK2: language of the operating system, but only at the very first start (no settings file yet, see #70).
/// Later the user interface takes the languages of the web view for the choice «wie System».
#[tauri::command]
async fn first_start_language<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(first_start_language_in(&data, i18n::system_language))
}

fn first_start_language_in(data_dir: &Path, system: impl FnOnce() -> String) -> Option<String> {
    (!data_dir.join(SETTINGS_FILE).exists()).then(system)
}

/// Marker: the native menu is installed (real application, not the tests with the mock runtime).
struct MenuInstalled;

/// #170/AK3, AK9: the user interface reports language and choice after every change (settings or menu
/// «Ansicht → Sprache»); file dialogs and menus follow at once.
#[tauri::command]
async fn set_menu_language<R: Runtime>(
    app: AppHandle<R>,
    ui: State<'_, i18n::UiLanguage>,
    language: String,
    choice: String,
) -> Result<(), String> {
    ui.set(&language, &choice);
    refresh_menu(&app);
    Ok(())
}

/// Builds the menu again (language, choice, recent plans), like after a change of language (#170) or of the recent
/// plans (#227); only in the real application with an installed menu.
fn refresh_menu<R: Runtime>(app: &AppHandle<R>) {
    if app.try_state::<MenuInstalled>().is_none() {
        return;
    }
    let ui = app.state::<i18n::UiLanguage>();
    let (handle, lang, choice, recent) = (app.clone(), ui.language(), ui.choice(), recent_plans(app));
    let _ = app.run_on_main_thread(move || {
        if let Ok(m) = menu(&handle, &lang, &choice, &recent) {
            let _ = handle.set_menu(m);
        }
    });
}

/// Language of the menus at the start, before the user interface reports its own: the saved choice, otherwise the
/// language of the operating system.
fn startup_language(data_dir: &Path) -> i18n::UiLanguage {
    let settings = read_settings(data_dir);
    i18n::startup(
        settings.get(i18n::SETTING).and_then(Value::as_str),
        i18n::system_language,
    )
}

/// Builds the application (plugins, menu, commands); separate from `main` so that it is testable with the mock runtime.
fn configure<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(Quit::default())
        .manage(PendingOpen::default())
        .manage(i18n::UiLanguage::new(
            i18n::FALLBACK.to_string(),
            i18n::SYSTEM.to_string(),
        ))
        .on_window_event(on_window_event)
        .invoke_handler(tauri::generate_handler![
            app_info,
            bench_plan,
            opt_params,
            progress_get,
            cancel_job,
            example_plan,
            blank_plan,
            gain_templates,
            defaults,
            tax_locations,
            upgrade_plan,
            tax_bill,
            validate,
            preview,
            spending_taxes,
            run_simulation,
            rerun_paths,
            yearly,
            digest,
            compare_results,
            optimize,
            series_info,
            library_list,
            settings_get,
            settings_set,
            update_check,
            update_install,
            first_start_language,
            set_menu_language,
            startup_plan,
            set_dirty,
            quit_app,
            smoke_done,
            import_shiller,
            import_snb,
            open_plan,
            open_path,
            open_recent,
            set_window_title,
            save_plan,
            import_legacy,
            pick_series,
            pick_plan_folder,
            open_link,
            mcpb_status,
            mcpb_install,
            beta_status,
            beta_activate
        ])
}

/// Reports a menu click as event «menu» with the id of the entry to the user interface.
fn forward_menu_event<R: Runtime>(app: &AppHandle<R>, ev: MenuEvent) {
    if ev.id().0 == QUIT_ID {
        return quit_from_menu(app);
    }
    if ev.id().0 == RECENT_CLEAR_ID {
        return clear_recent(app);
    }
    let _ = app.emit("menu", ev.id().0.as_str());
}

/// #227/AK5: «Liste löschen» empties «Zuletzt geöffnet».
fn clear_recent<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(data) = app.path().app_data_dir() {
        change_recent(&data, |_| Vec::new());
    }
    refresh_menu(app);
}

/// Sets the menu and menu events; needs the main thread of the operating system and is therefore only active in
/// the real application (not in the tests with the mock runtime).
fn install_menu<R: Runtime>(app: &mut tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    let ui = app.state::<i18n::UiLanguage>();
    if let Ok(data) = app.path().app_data_dir() {
        let start = startup_language(&data);
        ui.set(&start.language(), &start.choice());
    }
    let m = menu(app.handle(), &ui.language(), &ui.choice(), &recent_plans(app.handle()))?;
    app.set_menu(m)?;
    app.manage(MenuInstalled);
    app.on_menu_event(forward_menu_event);
    Ok(())
}

/// New data folders of the app whose last part is the identifier (for taking over the old app data).
fn data_dirs<R: Runtime>(app: &AppHandle<R>) -> Vec<PathBuf> {
    let p = app.path();
    let mut dirs: Vec<PathBuf> = [p.app_data_dir(), p.app_local_data_dir()]
        .into_iter()
        .flatten()
        .collect();
    if cfg!(target_os = "macos") {
        if let Ok(home) = p.home_dir() {
            dirs.push(migrate::webkit_dir(&home, &app.config().identifier));
        }
    }
    dirs
}

/// Creates the windows described in the configuration file (there with `create: false`, so that the app data is
/// taken over before the web view accesses it for the first time).
fn create_windows<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    let smoke = app.try_state::<Smoke>().is_some_and(|s| s.0);
    for w in app.config().app.windows.clone() {
        let mut b = tauri::WebviewWindowBuilder::from_config(app.handle(), &w)?;
        if smoke {
            // #141: the user interface detects the smoke test by this variable (set before all scripts of the page).
            b = b.initialization_script("window.__VIVAPLAN_SMOKE__ = true;");
        }
        b.build()?;
    }
    Ok(())
}

/// Setup at the start of the real application: take over old app data (#44), windows, file dialogs and menu.
fn setup_app<R: Runtime>(app: &mut tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    migrate::take_over_all(&migrate::legacy_pairs(&data_dirs(app.handle())));
    create_windows(app)?;
    install_dialogs(app);
    // #309: the updater only in the real app; it reaches the network only with consent (`update`)
    update::install_search(app.handle());
    install_menu(app)
}

fn main() {
    let given = plan_arg(std::env::args_os());
    let smoke = smoke_requested(std::env::args_os());
    let app = configure(tauri::Builder::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Smoke(smoke))
        .manage(BetaKey(engine::beta::key()))
        .setup(setup_app)
        .build(tauri::generate_context!())
        .expect("VivaPlan konnte nicht gestartet werden"); // i18n: allow (start error, only in the log)
    if let Some(p) = given {
        app.state::<PendingOpen>().set(p);
    }
    if smoke {
        // #141: time limit in case the user interface never reports (e.g. the web view does not start)
        std::thread::spawn(|| {
            std::thread::sleep(SMOKE_TIMEOUT);
            smoke_report(&format!(
                "VivaPlan-Rauchtest: FEHLER – keine Meldung der Oberfläche nach {} s", // i18n: allow (smoke test, only in the log)
                SMOKE_TIMEOUT.as_secs()
            ));
            std::process::exit(2);
        });
    }
    app.run(on_run_event);
}

#[cfg(test)]
mod tests;
