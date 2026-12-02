//! #206: Data folder of the desktop app, shared by the app and the command line.
//!
//! The folder holds the data library (subfolder «Zeitreihen») and the settings (`einstellungen.json`). The app gets it
//! from Tauri (`app_data_dir`), the command line from [`default_dir`]; both give the same path (test in the app). The
//! settings that change a calculation (limits, affordability) reach the engine as part of the plan: in the app the user
//! interface adds them (`api.js`), on the command line [`apply`]. Both follow the same rules.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::model::Affordability;
use crate::settings::Limits;

/// Identifier of the app (`identifier` in `crates/app/tauri.conf.json`); name of the data folder.
pub const APP_ID: &str = "ch.vivaplan-app.desktop";

/// Subfolder of the data folder with the data library.
pub const LIBRARY_FOLDER: &str = "Zeitreihen";

/// File with the settings in the data folder (settings only, no plan data).
pub const SETTINGS_FILE: &str = "einstellungen.json";

/// Data folder of the app on this computer, as Tauri determines it (`app_data_dir`): macOS
/// `~/Library/Application Support/<id>`, Windows `%APPDATA%\<id>`, Linux `$XDG_DATA_HOME/<id>` or
/// `~/.local/share/<id>`. `None` if the home folder is unknown.
pub fn default_dir() -> Option<PathBuf> {
    data_dir_of(APP_ID)
}

/// Data folder of an app with the identifier `id` (the app tests use their own identifier).
pub fn data_dir_of(id: &str) -> Option<PathBuf> {
    dir_for(std::env::consts::OS, id, |k| std::env::var_os(k))
}

/// Data folder for the operating system `os` (as `std::env::consts::OS`) with the environment `var`.
fn dir_for(os: &str, id: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let set = |k: &str| var(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = match os {
        "macos" => set("HOME").map(|h| h.join("Library").join("Application Support")),
        "windows" => set("APPDATA"),
        // Linux and other Unix systems (XDG): XDG_DATA_HOME only counts if it is an absolute path
        // (`has_root` equals `is_absolute` on Unix and keeps the test portable to Windows).
        _ => set("XDG_DATA_HOME")
            .filter(|p| p.has_root())
            .or_else(|| set("HOME").map(|h| h.join(".local").join("share"))),
    }?;
    Some(base.join(id))
}

/// Folder of the data library in the data folder `dir`.
pub fn library_dir(dir: &Path) -> PathBuf {
    dir.join(LIBRARY_FOLDER)
}

/// Reads the settings; a missing or unreadable file yields empty settings (the defaults apply).
pub fn read_settings(dir: &Path) -> Map<String, Value> {
    std::fs::read_to_string(dir.join(SETTINGS_FILE))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default()
}

/// Applicable limits: saved values (key `limits`), otherwise the defaults; as `limits()` in `app.js`.
pub fn limits(settings: &Map<String, Value>) -> Limits {
    overlay(Limits::default(), settings.get("limits"), &[])
}

/// Applicable affordability: saved values (key `affordability`), otherwise the defaults; as `affordability()` in
/// `app.js`. The wealth contribution is not a setting and keeps its default.
pub fn affordability(settings: &Map<String, Value>) -> Affordability {
    overlay(
        Affordability::default(),
        settings.get("affordability"),
        &["wealthContribution"],
    )
}

/// The defaults with every saved field of the same name that is a number, or a switch where the default is one (#266),
/// except `fixed`.
fn overlay<T: Serialize + DeserializeOwned>(default: T, saved: Option<&Value>, fixed: &[&str]) -> T {
    let Ok(Value::Object(mut out)) = serde_json::to_value(&default) else {
        return default;
    };
    if let Some(Value::Object(saved)) = saved {
        for (k, v) in saved {
            let same_kind = match out.get(k) {
                Some(Value::Bool(_)) => v.is_boolean(),
                Some(_) => v.as_f64().is_some_and(f64::is_finite),
                None => false,
            };
            if same_kind && !fixed.contains(&k.as_str()) {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    serde_json::from_value(Value::Object(out)).unwrap_or(default)
}

/// Adds the settings to a plan as the user interface does with every call (`Engine.call` in `api.js`): the limits
/// always, the affordability only if the plan has none.
pub fn apply(plan: &mut Value, settings: &Map<String, Value>) {
    let Some(o) = plan.as_object_mut() else {
        return;
    };
    o.insert(
        "limits".into(),
        serde_json::to_value(limits(settings)).unwrap_or_default(),
    );
    let re = o.entry("realestate").or_insert_with(|| Value::Object(Map::new()));
    if !re.is_object() {
        *re = Value::Object(Map::new());
    }
    if let Some(re) = re.as_object_mut() {
        if re.get("affordability").is_none_or(Value::is_null) {
            let a = serde_json::to_value(affordability(settings)).unwrap_or_default();
            re.insert("affordability".into(), a);
        }
    }
}

#[cfg(test)]
mod tests;
