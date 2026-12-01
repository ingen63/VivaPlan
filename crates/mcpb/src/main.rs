//! #383: starter of the one-click package for Claude Desktop (`.mcpb`, entry point `server/vivaplan-mcpb`).
//!
//! The package contains no engine of its own: the starter finds the installed VivaPlan app and replaces itself with
//! its command line (`exec`), so that the AI always computes with the version of the app, also after an update. Order
//! of the search: the field «VivaPlan app folder» (`--app-dir=<folder>`), `/Applications/VivaPlan.app`,
//! `~/Applications/VivaPlan.app`. All other arguments go unchanged to `vivaplan` (contract: `tools/mcpb-contract/`).
//!
//! Without an app the starter answers as MCP server itself: sign-on and tool list work, every tool call gets a message
//! saying how to install the app or where to give its folder. It downloads nothing and opens no network connection.

mod serve;

use std::path::{Path, PathBuf};

/// Address of the download page named when the app is missing (fixed, like the links of the app, #238).
pub(crate) const RELEASES: &str = "https://github.com/ingen63/VivaPlan/releases";

/// Argument of the starter with the field «VivaPlan app folder»; not passed on to `vivaplan`.
const APP_DIR: &str = "--app-dir=";

/// For the checks only (`tools/mcpb.py check`, tests): app bundles searched instead of the usual places, separated by
/// `:`; empty = none, so that an installed app is not found.
pub(crate) const SEARCH_VAR: &str = "VIVAPLAN_MCPB_SEARCH";

/// Text of every tool call when no app is found (AK4).
pub(crate) fn not_found() -> String {
    format!(
        "VivaPlan app not found. Either install it: {RELEASES}, or enter the folder of the app in the settings of the \
         extension (Claude Desktop: Settings → Extensions → VivaPlan → «VivaPlan app folder»), then restart Claude \
         Desktop."
    )
}

/// Text of every tool call when the given folder holds no app (AK5).
pub(crate) fn wrong_folder(dir: &str) -> String {
    format!(
        "No VivaPlan app in the given folder: {dir}. Correct the field «VivaPlan app folder» in the settings of the \
         extension (Claude Desktop: Settings → Extensions → VivaPlan) or leave it empty, then restart Claude Desktop."
    )
}

/// The folder of the field «VivaPlan app folder» and the arguments for `vivaplan`. An empty field or a placeholder the
/// program of the AI did not replace (`${user_config.app_folder}`) counts as not given.
pub(crate) fn split_args(args: &[String]) -> (Option<String>, Vec<String>) {
    let given = args
        .iter()
        .filter_map(|a| a.strip_prefix(APP_DIR))
        .map(str::trim)
        .find(|d| !d.is_empty() && !d.starts_with("${"))
        .map(String::from);
    let rest = args.iter().filter(|a| !a.starts_with(APP_DIR)).cloned().collect();
    (given, rest)
}

/// The usual places of the app: `/Applications/VivaPlan.app`, `<home>/Applications/VivaPlan.app`; with
/// [`SEARCH_VAR`] its list instead.
pub(crate) fn search_places(var: Option<String>, home: Option<PathBuf>) -> Vec<PathBuf> {
    match var {
        Some(list) => list.split(':').filter(|p| !p.is_empty()).map(PathBuf::from).collect(),
        None => std::iter::once(PathBuf::from("/Applications/VivaPlan.app"))
            .chain(home.map(|h| h.join("Applications").join("VivaPlan.app")))
            .collect(),
    }
}

/// The program `vivaplan` of a given folder: the app bundle itself, a folder holding `VivaPlan.app`, or a folder with
/// `vivaplan` (as `tools/mcpb.py check` uses it).
fn in_folder(dir: &Path) -> Option<PathBuf> {
    [
        dir.join("Contents/MacOS/vivaplan"),
        dir.join("VivaPlan.app/Contents/MacOS/vivaplan"),
        dir.join("vivaplan"),
    ]
    .into_iter()
    .find(|p| executable(p))
}

/// The program to start, or the text for every tool call: the given folder first (without falling back on the
/// search), otherwise the first place of the search with an app.
pub(crate) fn locate(given: Option<&str>, places: &[PathBuf]) -> Result<PathBuf, String> {
    match given {
        Some(dir) => in_folder(Path::new(dir)).ok_or_else(|| wrong_folder(dir)),
        None => places
            .iter()
            .map(|app| app.join("Contents/MacOS/vivaplan"))
            .find(|p| executable(p))
            .ok_or_else(not_found),
    }
}

#[cfg(unix)]
fn executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn executable(p: &Path) -> bool {
    p.is_file()
}

/// Replaces the starter with `program args`; returns only if that fails.
#[cfg(unix)]
fn start(program: &Path, args: &[String]) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    std::process::Command::new(program).args(args).exec()
}

/// Other systems (#321): runs `program args` with the same input and output and ends with its exit code.
#[cfg(not(unix))]
fn start(program: &Path, args: &[String]) -> std::io::Error {
    match std::process::Command::new(program).args(args).status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => e,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (given, rest) = split_args(&args);
    let places = search_places(
        std::env::var(SEARCH_VAR).ok(),
        std::env::var_os("HOME").map(PathBuf::from),
    );
    let text = match locate(given.as_deref(), &places) {
        Ok(program) => {
            eprintln!("vivaplan-mcpb: starting {}", program.display());
            let e = start(&program, &rest);
            format!("VivaPlan app could not be started ({}): {e}", program.display())
        }
        Err(text) => text,
    };
    eprintln!("vivaplan-mcpb: {text}");
    let tools = serve::package_tools(std::env::current_exe().ok().as_deref());
    serve::serve(std::io::stdin().lock(), &mut std::io::stdout().lock(), &text, &tools);
}

#[cfg(test)]
mod tests;
