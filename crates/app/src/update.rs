//! #309: Search for new versions, only with the consent of the user.
//!
//! This is the only network access of VivaPlan (exception to #213). It is limited three ways:
//! - the setting `updateCheck` must be `true` (the user said «Ja»); without it no search starts (AK4);
//! - only the desktop app has the updater plugin; the engine, the command line and `vivaplan mcp` have none (AK7,
//!   `tools/check-network-free.sh`);
//! - the user interface has no updater permission: it only calls the commands `update_check` and `update_install`
//!   of this module, the content security policy stays without external sources (#157/AK2).
//!
//! The search itself is a [`Search`] in the state of the app: the real app installs the one of the updater plugin
//! ([`install`]), the tests a stand-in that counts the requests.

use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{Map, Value};
use tauri::{AppHandle, Manager, Runtime};

/// Setting with the answer to the question at the first start: `true` (search), `false` (never); missing = not
/// asked yet. The user interface asks once and changes it in the settings (tab «Allgemein»).
pub const CONSENT_KEY: &str = "updateCheck";

/// A new version found by the search: shown with «Jetzt installieren» and «Später».
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Offer {
    pub version: String,
    /// Changes of the version; the release workflow writes them as JSON object per language (`tools/update_manifest.py`).
    pub notes: Option<String>,
    pub date: Option<String>,
}

/// Why an installation failed; `key` is a key of the text table, `reason` the text of the updater.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Failure {
    pub key: &'static str,
    pub reason: String,
}

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// Search for updates and installation of the version found; the only code that reaches the network.
pub struct Search {
    pub check: Box<dyn Fn() -> BoxFuture<Result<Option<Offer>, String>> + Send + Sync>,
    pub install: Box<dyn Fn() -> BoxFuture<Result<(), Failure>> + Send + Sync>,
}

/// AK4: the search runs only with the consent of the user (setting exactly `true`).
pub fn consented(settings: &Map<String, Value>) -> bool {
    settings.get(CONSENT_KEY) == Some(&Value::Bool(true))
}

/// AK3/AK4/AK5: searches for a new version if the user agreed. Without consent nothing happens (no network); an
/// error of the search (no internet, server) lands in the log and counts as «no new version».
pub async fn check(settings: &Map<String, Value>, search: Option<&Search>) -> Option<Offer> {
    if !consented(settings) {
        return None;
    }
    let search = search?;
    match (search.check)().await {
        Ok(offer) => offer,
        Err(e) => {
            eprintln!("Update-Suche fehlgeschlagen: {e}"); // i18n: allow (log)
            None
        }
    }
}

/// Installs the version found before; without consent or without a search an error, never network.
pub async fn install(settings: &Map<String, Value>, search: Option<&Search>) -> Result<(), Failure> {
    let refused = |reason: &str| Failure {
        key: "update.failed",
        reason: reason.to_string(),
    };
    if !consented(settings) {
        return Err(refused("no consent"));
    }
    let search = search.ok_or_else(|| refused("no updater"))?;
    (search.install)().await.inspect_err(|f| {
        eprintln!("Update nicht installiert: {}", f.reason); // i18n: allow (log)
    })
}

/// AK6: an invalid signature has its own text; every other error the general one.
pub fn failure(e: &tauri_plugin_updater::Error) -> Failure {
    use tauri_plugin_updater::Error as E;
    let key = match e {
        E::Minisign(_)
        | E::SignatureUtf8(_)
        | E::Base64(_)
        | E::SignedVersionMismatch { .. }
        | E::MissingSignedVersion => "update.badSignature",
        _ => "update.failed",
    };
    Failure {
        key,
        reason: e.to_string(),
    }
}

/// The version found by the last search of the real app, kept for the installation.
#[derive(Default)]
struct Pending(Mutex<Option<tauri_plugin_updater::Update>>);

/// Public key of the update signatures from `tauri.conf.json` (`plugins.updater.pubkey`); empty until set.
fn pubkey<R: Runtime>(app: &AppHandle<R>) -> String {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Real app: search with the updater plugin (registered in `main`, not in the tests).
pub fn install_search<R: Runtime>(app: &AppHandle<R>) {
    use tauri_plugin_updater::UpdaterExt;
    app.manage(Pending::default());
    let (a, b) = (app.clone(), app.clone());
    app.manage(Search {
        check: Box::new(move || {
            let app = a.clone();
            Box::pin(async move {
                // without a public key no update could be verified: do not even ask the server
                if pubkey(&app).is_empty() {
                    return Err("no public key for update signatures in tauri.conf.json".into());
                }
                let found = app.updater().map_err(|e| e.to_string())?.check().await;
                let update = found.map_err(|e| e.to_string())?;
                let offer = update.as_ref().map(|u| Offer {
                    version: u.version.clone(),
                    notes: u.body.clone(),
                    date: u.date.map(|d| d.date().to_string()),
                });
                *app.state::<Pending>().0.lock().unwrap_or_else(|e| e.into_inner()) = update;
                Ok(offer)
            })
        }),
        install: Box::new(move || {
            let app = b.clone();
            Box::pin(async move {
                let update = app
                    .state::<Pending>()
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take();
                let Some(update) = update else {
                    return Err(Failure {
                        key: "update.failed",
                        reason: "no update found".into(),
                    });
                };
                update
                    .download_and_install(|_, _| {}, || {})
                    .await
                    .map_err(|e| failure(&e))?;
                app.restart()
            })
        }),
    });
}

#[cfg(test)]
mod tests;
