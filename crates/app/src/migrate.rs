//! #44: One-time takeover of the app data of the previous identifier.
//!
//! The new bundle identifier yields new data folders. If a new folder is empty or missing and the old one exists,
//! the first start copies the old content over: settings with the file last opened and the
//! confirmations, the time series and (in the data folder of the web view) the saved results. The old folder
//! stays unchanged and is never deleted. #468: only the product identifier `ch.vivaplan-app.desktop` takes over;
//! acceptance and development builds start empty.

use std::io;
use std::path::{Path, PathBuf};

/// legacy: RetirementPlanner – previous bundle identifier, only for taking over the app data.
pub const LEGACY_IDENTIFIER: &str = "ch.speckhofer.pensionsplaner";

/// #468: the only identifier that takes over old app data (product build); acceptance and development
/// builds carry other identifiers and start empty.
pub const PRODUCT_IDENTIFIER: &str = "ch.vivaplan-app.desktop";

/// #468: pairs to take over for the app with `identifier`; empty for every identifier except the product one.
pub fn pairs_for(identifier: &str, dirs: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
    if identifier == PRODUCT_IDENTIFIER {
        legacy_pairs(dirs)
    } else {
        vec![]
    }
}

/// Pairs (old folder, new folder). `dirs` are the new folders whose last part is the new identifier
/// (data folder, local data folder and on macOS the folder of the web view in `~/Library/WebKit`).
/// Duplicate folders appear only once.
pub fn legacy_pairs(dirs: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
    let mut out: Vec<(PathBuf, PathBuf)> = vec![];
    for new in dirs {
        let Some(parent) = new.parent() else { continue };
        let old = parent.join(LEGACY_IDENTIFIER);
        if old != *new && !out.iter().any(|(_, n)| n == new) {
            out.push((old, new.clone()));
        }
    }
    out
}

/// Folder of the web view on macOS (WebKit stores IndexedDB there, among other things).
pub fn webkit_dir(home: &Path, identifier: &str) -> PathBuf {
    home.join("Library").join("WebKit").join(identifier)
}

/// Copies `old` to `new` if `old` is a folder and `new` is missing or empty. Result: whether it copied.
pub fn take_over(old: &Path, new: &Path) -> io::Result<bool> {
    if !old.is_dir() || !is_empty_or_missing(new)? {
        return Ok(false);
    }
    copy_dir(old, new)?;
    Ok(true)
}

fn is_empty_or_missing(dir: &Path) -> io::Result<bool> {
    match std::fs::read_dir(dir) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
    }
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Takes over all pairs; errors are reported but do not prevent the start. Result: folders taken over.
pub fn take_over_all(pairs: &[(PathBuf, PathBuf)]) -> Vec<PathBuf> {
    pairs
        .iter()
        .filter_map(|(old, new)| match take_over(old, new) {
            Ok(true) => Some(new.clone()),
            Ok(false) => None,
            Err(e) => {
                eprintln!("App-Daten aus {} nicht übernommen: {e}", old.display()); // i18n: allow (log)
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
