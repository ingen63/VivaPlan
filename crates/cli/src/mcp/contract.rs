//! #383: contract between the one-click package for Claude Desktop (`.mcpb`) and `vivaplan mcp`.
//!
//! The package contains only a starter that runs the `vivaplan` of the installed app. It passes its contract number
//! (`--mcpb-api=<n>`) and its version (`--mcpb-version=<v>`). The server accepts every number from [`MCPB_API_MIN`] up
//! to its own [`MCPB_API`]; with another number sign-on and tool list go on, but every tool call is answered with a
//! message that names what to update (like the missing activation, #270/AK9). Rules for raising the numbers:
//! `docs/ENTWICKLUNG.md`, section «Vertrag zwischen KI-Paket und App».

use std::path::Path;

/// Contract number of this server: what it understands of the packages (arguments, fields of the installation).
pub(crate) const MCPB_API: u32 = 1;

/// Smallest contract number this server still accepts; raised only when it no longer accepts what older packages send.
pub(crate) const MCPB_API_MIN: u32 = 1;

/// File in the data folder of the app with the number and the version of the package last started (#384 reads it).
pub(crate) const RECORD_FILE: &str = "mcpb.json";

/// Text of every tool call when the package is older than the smallest accepted number (AK3).
pub(crate) const PACKAGE_OUTDATED: &str = "VivaPlan extension for Claude Desktop outdated: install the current \
package from VivaPlan under Help → Connect to AI … (Claude Desktop), then restart Claude Desktop.";

/// Text of every tool call when the package is newer than this server (AK3).
pub(crate) const APP_OUTDATED: &str = "VivaPlan app outdated: please update the app (current version: \
https://github.com/ingen63/VivaPlan/releases), then restart Claude Desktop.";

/// What the package told about itself.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Package {
    pub(crate) api: u32,
    pub(crate) version: Option<String>,
}

/// The package of `--mcpb-api=<n>` and `--mcpb-version=<v>`; `None` without a number (a package before #383 or a start
/// by hand). An unreadable number is an error of the start.
pub(crate) fn package(args: &[String]) -> Result<Option<Package>, String> {
    let value = |name: &str| args.iter().find_map(|a| a.strip_prefix(name)).map(str::trim);
    let Some(api) = value("--mcpb-api=") else {
        return Ok(None);
    };
    let api = api
        .parse::<u32>()
        .map_err(|_| format!("Invalid contract number --mcpb-api={api}: expected a whole number"))?;
    let version = value("--mcpb-version=")
        .filter(|v| !v.is_empty() && !v.starts_with("${"))
        .map(String::from);
    Ok(Some(Package { api, version }))
}

/// `None` if this server accepts the number, otherwise the text for every tool call.
pub(crate) fn refusal(api: u32) -> Option<&'static str> {
    if api < MCPB_API_MIN {
        Some(PACKAGE_OUTDATED)
    } else if api > MCPB_API {
        Some(APP_OUTDATED)
    } else {
        None
    }
}

/// AK6: writes the number and the version of the package into the data folder of the app (`mcpb.json`), so that the
/// app can point out an outdated package (#384). Nothing without a data folder.
pub(crate) fn record(dir: Option<&Path>, package: &Package) -> std::io::Result<()> {
    let Some(dir) = dir.filter(|d| d.is_dir()) else {
        return Ok(());
    };
    let content = serde_json::json!({
        "mcpbApi": package.api,
        "version": package.version,
        "serverMcpbApi": MCPB_API,
        "serverMcpbApiMin": MCPB_API_MIN,
    });
    std::fs::write(dir.join(RECORD_FILE), format!("{content:#}\n"))
}

#[cfg(test)]
mod tests;
