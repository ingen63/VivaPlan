//! About the app and its connections: version, beta activation (#358), AI connection (#213, #383), links (#238).

use super::*;

/// Version and time of the build for the «About» window; #213: path of the command line for «Mit KI verbinden»;
/// #263: the plan folder it suggests.
#[tauri::command]
pub(crate) fn app_info<R: Runtime>(app: AppHandle<R>) -> Value {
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
pub(crate) fn plan_dir(recent: &[String], documents: Option<PathBuf>) -> Option<PathBuf> {
    recent
        .iter()
        .filter_map(|p| Path::new(p).parent())
        .find(|d| !d.as_os_str().is_empty() && d.is_dir())
        .map(Path::to_path_buf)
        .or(documents)
}

/// #270: Key the beta tokens are checked with (`engine::beta::key`; the tests use the test key).
pub(crate) struct BetaKey(pub(crate) Option<engine::beta::VerifyingKey>);

/// #270: Whether the app needs an activation and the activation in the data folder of the app (AK1, AK5, AK10).
#[tauri::command]
pub(crate) fn beta_status<R: Runtime>(app: AppHandle<R>, key: State<'_, BetaKey>) -> engine::beta::Status {
    let dir = app.path().app_data_dir().ok();
    engine::beta::Status::of(dir.as_deref(), key.0.as_ref())
}

/// #270: Redeems a beta token and saves the activation in the data folder of the app (shared with `vivaplan mcp`).
#[tauri::command]
pub(crate) fn beta_activate<R: Runtime>(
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
pub(crate) async fn pick_plan_folder(
    dialogs: State<'_, Picker>,
    start: Option<String>,
) -> Result<Option<String>, CmdError> {
    let folder = dialogs.pick_folder("dialog.planFolder", start.as_deref().map(Path::new));
    Ok(folder.map(path_string).transpose()?.map(|p| p.display().to_string()))
}

/// #213: the command line `vivaplan` next to the program `exe` of the app (all packages put it there, #206), if it
/// exists. None for a path that does not last: an AppImage (mounted only while it runs) and an app that macOS
/// started from a random folder (App Translocation, app not moved out of the download folder).
pub(crate) fn cli_next_to(exe: &Path, appimage: bool) -> Option<PathBuf> {
    let cli = exe
        .parent()?
        .join(if cfg!(windows) { "vivaplan.exe" } else { "vivaplan" });
    let lasting = !appimage && !cli.components().any(|c| c.as_os_str() == "AppTranslocation");
    (lasting && cli.is_file()).then_some(cli)
}

/// #237: opens an entry of the fixed list of addresses (`ui/links.json`) in the default browser of the system; the
/// user interface passes only the id. Without the plugin's JavaScript interface, so no permission is needed.
#[tauri::command]
pub(crate) fn open_link(id: String) -> Result<(), String> {
    links::open_with(&id, |url| {
        tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
    })
}

/// #384: path of the one-click package for Claude Desktop in the bundle (only the macOS bundle has one).
pub(crate) fn mcpb_package<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.path().resolve(mcpb::RESOURCE, BaseDirectory::Resource).ok()
}

/// #384/AK2, #412: whether the package in Claude Desktop is outdated or older than the app and whether to offer it.
#[tauri::command]
pub(crate) fn mcpb_status<R: Runtime>(app: AppHandle<R>) -> mcpb::Status {
    let data = app.path().app_data_dir().ok();
    let version = app.package_info().version.to_string();
    mcpb::status(data.as_deref(), mcpb_package(&app).as_deref(), &version)
}

/// #384/AK3: opens the package of the bundle with the default program (Claude Desktop shows its installation dialog);
/// #412/AK3: then the version of the app counts as offered.
#[tauri::command]
pub(crate) fn mcpb_install<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    let data = app.path().app_data_dir().ok();
    let version = app.package_info().version.to_string();
    mcpb::install_with(mcpb_package(&app).as_deref(), data.as_deref(), &version, |p| {
        tauri_plugin_opener::open_path(p, None::<&str>).map_err(|e| e.to_string())
    })
}
