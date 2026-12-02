//! Options of `vivaplan mcp`: one-click package, beta, read-only, plan folders (#263, #270, #383).

use super::*;

/// #270, #383: the arguments of the one-click package that carry their value after `=`.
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

/// #270: `None` if the server may work: no activation needed (Cargo feature `beta-token` off), an activation in the
/// data folder of the app (`--data-dir`, otherwise as the app), or a token of `--beta-token=<token>` (field «Beta
/// token» of the one-click package) that is redeemed now and saved as the activation of the app. Otherwise the text for
/// every tool call (AK9).
pub(crate) fn beta_lock(args: &[String]) -> Option<String> {
    use engine::beta;
    let dir = crate::opt(args, &["--data-dir"])
        .map(PathBuf::from)
        .or_else(engine::appdata::default_dir);
    let key = beta::key();
    if beta::Status::of(dir.as_deref(), key.as_ref()).active {
        return None;
    }
    let refused = |reason: engine::message::Message| {
        engine::msg!(beta_install_token_refused, reason = reason)
            .text()
            .to_string()
    };
    match (install_token(args), dir) {
        (None, _) => Some(engine::msg!(beta_not_activated).text().to_string()),
        (Some(_), None) => Some(refused(engine::msg!(
            raw_error,
            detail = "data folder of the app unknown"
        ))),
        (Some(token), Some(dir)) => beta::activate(&dir, token, key.as_ref(), &beta::today())
            .err()
            .map(refused),
    }
}

/// #270: The token of `--beta-token=<token>`; none if the field was left empty or the program of the AI did not replace
/// the placeholder `${user_config.beta_token}`.
pub(crate) fn install_token(args: &[String]) -> Option<&str> {
    args.iter()
        .filter_map(|a| a.strip_prefix("--beta-token="))
        .map(str::trim)
        .find(|t| !t.is_empty() && !t.starts_with("${"))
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
