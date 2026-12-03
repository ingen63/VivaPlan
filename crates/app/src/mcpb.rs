//! #384: the one-click package for Claude Desktop (`.mcpb`) in the app bundle. The app points out a package in Claude
//! Desktop that is too old (contract number recorded by `vivaplan mcp`, [`engine::mcpb`]) and opens the package of
//! its own bundle with the default program, which is Claude Desktop with its installation dialog. Nothing is loaded.

use serde::Serialize;
use std::path::Path;

/// Name of the package in the resources of the bundle (`Contents/Resources` on macOS; only the macOS bundle has it).
pub const RESOURCE: &str = "VivaPlan.mcpb";

/// #412: setting with the version of the app for which the package was opened (written after a successful opening).
pub const OFFERED_KEY: &str = "mcpbOfferedVersion";

/// #412/AK5: setting «offer the package after updates» (missing: on).
pub const AUTO_KEY: &str = "mcpbAutoOffer";

/// What the user interface needs: whether to show the hint (#384), whether the bundle has a package to offer, whether
/// the package last started is older than the app (#412) and whether to offer it at the start.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Status {
    pub outdated: bool,
    pub bundled: bool,
    pub older: bool,
    pub offer: bool,
    pub version: String,
}

/// #384/AK2, #412/AK1–AK6: status from the data folder `data` of the app, the package `package` of the bundle (if
/// any) and the version of the app. Offered only once per version of the app, only with the setting on, only with a
/// package in the bundle and never together with the hint at an outdated contract.
pub fn status(data: Option<&Path>, package: Option<&Path>, version: &str) -> Status {
    let api = data.and_then(engine::mcpb::recorded_api);
    let recorded = data.and_then(engine::mcpb::recorded_version);
    let settings = data.map(engine::appdata::read_settings).unwrap_or_default();
    let outdated = engine::mcpb::outdated(api);
    let bundled = package.is_some_and(Path::is_file);
    let older = engine::mcpb::older(recorded.as_deref(), version);
    let auto = settings.get(AUTO_KEY).and_then(serde_json::Value::as_bool) != Some(false);
    let offered = settings.get(OFFERED_KEY).and_then(serde_json::Value::as_str) == Some(version);
    Status {
        outdated,
        bundled,
        older,
        offer: older && bundled && auto && !offered && !outdated,
        version: version.to_string(),
    }
}

/// #384/AK3: opens the package of the bundle with `open` (the default program in the app, a stand-in in the tests); an
/// error without a package. #412/AK3, AK4: after a successful opening the version of the app counts as offered (in
/// the settings of the data folder `data`); after an error nothing is remembered.
pub fn install_with(
    package: Option<&Path>,
    data: Option<&Path>,
    version: &str,
    open: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let Some(p) = package.filter(|p| p.is_file()) else {
        return Err("no package for Claude Desktop in this app".into());
    };
    open(p)?;
    if let Some(dir) = data {
        // not remembered (file not writable): the app offers the package once more at the next start
        let _ = crate::settings::write_setting(dir, OFFERED_KEY, version.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
