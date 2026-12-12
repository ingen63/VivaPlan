//! Options of `vivaplan mcp`: one-click package, read-only, plan folders (#263, #383).

use super::*;

/// #383: the arguments of the one-click package that carry their value after `=`. #426: packages of contract 1 still
/// pass `--beta-token=…` (field «Beta token» of the closed beta, #270); it is accepted and passed over.
pub(crate) fn is_package_flag(arg: &str) -> bool {
    ["--beta-token=", "--mcpb-api=", "--mcpb-version="]
        .iter()
        .any(|p| arg.starts_with(p))
}

/// #383/AK3, AK6: records the package in the data folder of the app; `Some(text)` for every tool call if this server
/// does not accept its contract number. Checked before the activation: an outdated package is named first.
pub(crate) fn package_lock(args: &[String], package: Option<&contract::Package>) -> Option<String> {
    let package = package?;
    let dir = crate::opt(args, &["--data-dir"])
        .map(PathBuf::from)
        .or_else(engine::appdata::default_dir);
    if let Err(e) = contract::record(dir.as_deref(), package) {
        eprintln!("Contract of the package not recorded: {e}");
    }
    contract::refusal(package.api).map(String::from)
}

/// #263/AK5: `--read-only`, or `--read-only=true|false` as the one-click package passes its switch (the package
/// format cannot leave an argument out); `None` for another argument.
pub(crate) fn read_only_flag(arg: &str) -> Option<bool> {
    match arg {
        "--read-only" | "--read-only=true" => Some(true),
        "--read-only=false" => Some(false),
        _ => None,
    }
}

/// The home folder of the user (`HOME`, on Windows `USERPROFILE`).
pub(crate) fn home_folder() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

/// #263, #302/AK3: `~/` at the start of a path (or `~` alone) stands for the home folder, as the AI and configuration
/// files write it; without a home folder the path stays as it is.
pub(crate) fn with_home(path: &str, home: Option<&Path>) -> PathBuf {
    match (path.strip_prefix("~/").or((path == "~").then_some("")), home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

/// #263: a folder of `--allow-dir`, canonical (`..` and symbolic links resolved); `~/` stands for the home folder,
/// because a configuration file passes it to the server unexpanded. #345/AK2: a placeholder `${…}` the program of the
/// AI did not replace is never a folder, even if one of that name exists.
pub(crate) fn released_folder(dir: &str) -> Result<PathBuf, String> {
    if dir.contains("${") {
        return Err(format!(
            "Plan folder not usable: {dir} is a placeholder that was not replaced"
        ));
    }
    let path = with_home(dir, home_folder().as_deref());
    match std::fs::canonicalize(&path) {
        Ok(d) if d.is_dir() => Ok(d),
        Ok(_) => Err(format!("Plan folder not usable: {dir} is not a folder")),
        Err(_) => Err(format!("Plan folder not usable: {dir} was not found")),
    }
}
