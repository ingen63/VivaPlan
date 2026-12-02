//! Desktop app: window with the user interface from `crates/app/ui`, commands for the engine and for files.
//! Files are chosen only through dialogs and read or written locally.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod compute;
mod files;
mod i18n;
mod info;
mod links;
mod mcpb;
mod menu;
mod migrate;
mod plans;
mod recent;
mod settings;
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

// #397: commands and helpers by area; the tests and the setup below use them by name.
use compute::*;
use files::*;
use info::*;
use menu::*;
use plans::*;
use settings::*;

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
            save_csv,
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
