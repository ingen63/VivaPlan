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

/// #412/AK1: version of the package last started (`version` in [`RECORD_FILE`] of the data folder `dir`); `None`
/// without a record, without a version or with an unreadable record.
pub fn recorded_version(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(RECORD_FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("version")?.as_str().map(String::from)
}

/// #412/AK1: whether the package with the version `recorded` is older than `current` (the version of the app and of the
/// package in its bundle), by the precedence of SemVer 2.0 with pre-releases (1.0.0-beta.5 < 1.0.0-rc.1 < 1.0.0);
/// build metadata (`+7`) has no rank. No version or an invalid one (empty, `${…}`, `abc`): not older.
pub fn older(recorded: Option<&str>, current: &str) -> bool {
    match (recorded.and_then(Version::parse), Version::parse(current)) {
        (Some(r), Some(c)) => r < c,
        _ => false,
    }
}

/// A version after SemVer 2.0, compared by precedence only.
#[derive(Debug, PartialEq, Eq)]
struct Version {
    core: [u64; 3],
    pre: Vec<Ident>,
}

/// An identifier of a pre-release: numeric ones rank below alphanumeric ones.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    Num(u64),
    Text(String),
}

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.split_once('+').map_or(text, |(v, _)| v);
        let (core, pre) = text.split_once('-').map_or((text, None), |(c, p)| (c, Some(p)));
        let mut parts = core.split('.').map(number);
        let core = [parts.next()??, parts.next()??, parts.next()??];
        if parts.next().is_some() {
            return None;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(p) => p.split('.').map(ident).collect::<Option<Vec<_>>>()?,
        };
        Some(Self { core, pre })
    }
}

/// A numeric part of the version: digits only.
fn number(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

/// An identifier of a pre-release: digits are a number, else letters, digits and `-`.
fn ident(part: &str) -> Option<Ident> {
    if let Some(n) = number(part) {
        return Some(Ident::Num(n));
    }
    let valid = !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    valid.then(|| Ident::Text(part.to_string()))
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering::Equal;
        // a version without pre-release ranks above every pre-release of the same core
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Equal,
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

#[cfg(test)]
mod tests;
