//! Settings of the app (`einstellungen.json`), data library folder and the search for updates (#309).

use super::*;

/// Folder of the data library (in the app's data directory, e.g. on macOS
/// `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`).
pub(crate) fn library_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    ensure_library_dir(&data)
}

/// Creates the subfolder «Zeitreihen» in the data directory (if needed) and returns it. #206: folder and settings file
/// as on the command line (`engine::appdata`).
pub(crate) fn ensure_library_dir(data_dir: &Path) -> Result<PathBuf, String> {
    let dir = engine::appdata::library_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

/// File with the user interface settings in the data directory (settings only, no plan data).
pub(crate) const SETTINGS_FILE: &str = engine::appdata::SETTINGS_FILE;

pub(crate) use engine::appdata::read_settings;

/// Sets a setting and writes the file.
pub(crate) fn write_setting(data_dir: &Path, key: &str, value: Value) -> Result<(), String> {
    update_settings(data_dir, |all| {
        all.insert(key.to_string(), value);
    })
}

/// #482: one change of the settings at a time. Tauri runs `settings_set` commands at the same time (the user
/// interface sends several at once, e.g. when saving the settings dialog); without the lock one write loses the
/// settings of another, or reads the file just emptied by `fs::write` and keeps only its own key.
static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

/// Reads the settings, changes them with `change` and writes the file; the other settings stay as they are.
pub(crate) fn update_settings(
    data_dir: &Path,
    change: impl FnOnce(&mut serde_json::Map<String, Value>),
) -> Result<(), String> {
    let _one_at_a_time = SETTINGS_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut all = read_settings(data_dir);
    change(&mut all);
    std::fs::create_dir_all(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let file = data_dir.join(SETTINGS_FILE);
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
}

#[tauri::command]
pub(crate) async fn settings_get<R: Runtime>(app: AppHandle<R>) -> Result<Value, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(Value::Object(read_settings(&data)))
}

/// #309/AK3: searches for a new version in the background, only with the consent of the user (`update`).
#[tauri::command]
pub(crate) async fn update_check<R: Runtime>(app: AppHandle<R>) -> Option<update::Offer> {
    let data = app.path().app_data_dir().ok()?;
    update::check(&read_settings(&data), app.try_state::<update::Search>().as_deref()).await
}

/// #309/AK3, AK6: installs the version found and starts the app again; on an error the reason for the user.
#[tauri::command]
pub(crate) async fn update_install<R: Runtime>(app: AppHandle<R>) -> Result<(), update::Failure> {
    let data = app.path().app_data_dir().map_err(|e| update::Failure {
        key: "update.failed",
        reason: e.to_string(),
    })?;
    update::install(&read_settings(&data), app.try_state::<update::Search>().as_deref()).await
}

#[tauri::command]
pub(crate) async fn settings_set<R: Runtime>(app: AppHandle<R>, key: String, value: Value) -> Result<(), String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    write_setting(&data, &key, value)
}

#[cfg(test)]
mod tests;
