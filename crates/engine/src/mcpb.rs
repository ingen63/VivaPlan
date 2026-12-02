//! #383/#384: contract between the one-click package for Claude Desktop (`.mcpb`) and the app.
//!
//! The package passes its contract number to `vivaplan mcp`, which records it in the data folder of the app
//! ([`RECORD_FILE`]). The app reads it at the start and points out a package older than [`MCPB_API_MIN`]. Rules for
//! raising the numbers: `docs/ENTWICKLUNG.md`, section «Vertrag zwischen KI-Paket und App».

use std::path::Path;

/// Contract number of this version: what it understands of the packages (arguments, fields of the installation).
pub const MCPB_API: u32 = 1;

/// Smallest contract number this version still accepts; raised only when it no longer accepts what older packages send.
pub const MCPB_API_MIN: u32 = 1;

/// File in the data folder of the app with the number and the version of the package last started.
pub const RECORD_FILE: &str = "mcpb.json";

/// Contract number of the package last started (`mcpbApi` in [`RECORD_FILE`] of the data folder `dir`); `None` without
/// a record or with an unreadable one.
pub fn recorded_api(dir: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(dir.join(RECORD_FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("mcpbApi")?.as_u64()?.try_into().ok()
}

/// #384/AK2: whether the package with the contract number `api` is too old for this version; no number, no hint.
pub fn outdated(api: Option<u32>) -> bool {
    api.is_some_and(|a| a < MCPB_API_MIN)
}

#[cfg(test)]
mod tests;
