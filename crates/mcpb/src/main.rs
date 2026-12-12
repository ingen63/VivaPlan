//! #383: starter of the one-click package for Claude Desktop (`.mcpb`, entry point `server/vivaplan-mcpb`).
//!
//! The package contains no engine of its own: the starter finds the installed VivaPlan app and replaces itself with
//! its command line (`exec`), so that the AI always computes with the version of the app, also after an update. Order
//! of the search: the field «VivaPlan app folder» (`--app-dir=<folder>`), `/Applications/VivaPlan.app`,
//! `~/Applications/VivaPlan.app`; on Windows (#321) `%LOCALAPPDATA%\VivaPlan`, `%ProgramFiles%\VivaPlan`. All other
//! arguments go unchanged to `vivaplan` (contract: `tools/mcpb-contract/`).
//!
//! Without an app the starter answers as MCP server itself: sign-on and tool list work, every tool call gets a message
//! saying how to install the app or where to give its folder. It downloads nothing and opens no network connection.

mod serve;

use std::path::{Path, PathBuf};

/// Address of the download page named when the app is missing (fixed, like the links of the app, #238).
pub(crate) const RELEASES: &str = "https://github.com/ingen63/VivaPlan/releases";

/// Argument of the starter with the field «VivaPlan app folder»; not passed on to `vivaplan`.
const APP_DIR: &str = "--app-dir=";

/// For the checks only (`tools/mcpb.py check`, tests): apps searched instead of the usual places, separated like `PATH`
/// (`:`, on Windows `;`); empty = none, so that an installed app is not found.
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

/// The program inside an installed app: in the macOS bundle, or (#321) in the Windows installation folder.
const APP_PROGRAM: &str = if cfg!(windows) {
    "vivaplan.exe"
} else {
    "Contents/MacOS/vivaplan"
};

/// The usual places of the app on macOS: `/Applications/VivaPlan.app`, `<home>/Applications/VivaPlan.app`; with
/// [`SEARCH_VAR`] its list instead.
pub(crate) fn search_places(var: Option<String>, home: Option<PathBuf>) -> Vec<PathBuf> {
    match var {
        Some(list) => from_list(&list),
        None => std::iter::once(PathBuf::from("/Applications/VivaPlan.app"))
            .chain(home.map(|h| h.join("Applications").join("VivaPlan.app")))
            .collect(),
    }
}

/// #321: the usual places of the app on Windows: the installation for the user (`%LOCALAPPDATA%\VivaPlan`, NSIS),
/// then for all users (`%ProgramFiles%\VivaPlan`, MSI); with [`SEARCH_VAR`] its list instead.
pub(crate) fn windows_places(var: Option<String>, local: Option<PathBuf>, programs: Option<PathBuf>) -> Vec<PathBuf> {
    match var {
        Some(list) => from_list(&list),
        None => [local, programs]
            .into_iter()
            .flatten()
            .map(|d| d.join("VivaPlan"))
            .collect(),
    }
}

/// The places of [`SEARCH_VAR`], separated like `PATH`.
fn from_list(list: &str) -> Vec<PathBuf> {
    std::env::split_paths(list)
        .filter(|p| !p.as_os_str().is_empty())
        .collect()
}

/// The places of this system.
fn places() -> Vec<PathBuf> {
    let var = std::env::var(SEARCH_VAR).ok();
    let path = |name| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        windows_places(var, path("LOCALAPPDATA"), path("ProgramFiles"))
    } else {
        search_places(var, path("HOME"))
    }
}

/// The program `vivaplan` of a given folder: the app bundle itself, a folder holding `VivaPlan.app`, or a folder with
/// `vivaplan` (as `tools/mcpb.py check` uses it; on Windows `vivaplan.exe`, the installation folder, #321).
fn in_folder(dir: &Path) -> Option<PathBuf> {
    [
        dir.join("Contents/MacOS/vivaplan"),
        dir.join("VivaPlan.app/Contents/MacOS/vivaplan"),
        dir.join(format!("vivaplan{}", std::env::consts::EXE_SUFFIX)),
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
            .map(|app| app.join(APP_PROGRAM))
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
    let text = match locate(given.as_deref(), &places()) {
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
