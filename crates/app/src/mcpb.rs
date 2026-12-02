//! #384: the one-click package for Claude Desktop (`.mcpb`) in the app bundle. The app points out a package in Claude
//! Desktop that is too old (contract number recorded by `vivaplan mcp`, [`engine::mcpb`]) and opens the package of
//! its own bundle with the default program, which is Claude Desktop with its installation dialog. Nothing is loaded.

use serde::Serialize;
use std::path::Path;

/// Name of the package in the resources of the bundle (`Contents/Resources` on macOS; only the macOS bundle has it).
pub const RESOURCE: &str = "VivaPlan.mcpb";

/// What the user interface needs: whether to show the hint, whether the bundle has a package to offer.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Status {
    pub outdated: bool,
    pub bundled: bool,
}

/// AK2: status from the data folder `data` of the app and the package `package` of the bundle (if any).
pub fn status(data: Option<&Path>, package: Option<&Path>) -> Status {
    let api = data.and_then(engine::mcpb::recorded_api);
    Status {
        outdated: engine::mcpb::outdated(api),
        bundled: package.is_some_and(Path::is_file),
    }
}

/// AK3: opens the package of the bundle with `open` (the default program in the app, a stand-in in the tests); an
/// error without a package.
pub fn install_with(package: Option<&Path>, open: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    match package.filter(|p| p.is_file()) {
        Some(p) => open(p),
        None => Err("no package for Claude Desktop in this app".into()),
    }
}

#[cfg(test)]
mod tests;
