//! #237: External addresses the app may open in the default browser of the system. The fixed list stands in one
//! place, `ui/links.json` (id → address), compiled into the app; the user interface reads the same file. The command
//! `open_link` takes only an id of this list, never an address, so the user interface cannot open anything else.
//! A new address is one more line in `ui/links.json`. #240: the introductory videos, one per length and language
//! (`video-<2min|10min>-<de|en|fr|it>`); the user interface picks the id of the language set.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The fixed list of addresses (id → address).
const LINKS: &str = include_str!("../ui/links.json");

/// The parsed list; `ui/links.json` is checked by the tests.
pub fn all() -> &'static BTreeMap<String, String> {
    static L: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    L.get_or_init(|| serde_json::from_str(LINKS).expect("links.json is valid JSON"))
}

/// Address of the entry `id`; an id not in the list (or any address passed instead) is rejected.
pub fn url(id: &str) -> Result<&'static str, String> {
    all()
        .get(id)
        .map(String::as_str)
        .ok_or_else(|| format!("unknown link: {id}"))
}

/// Opens the entry `id` with `open` (the default browser in the app, a stand-in in the tests).
pub fn open_with(id: &str, open: impl FnOnce(&str) -> Result<(), String>) -> Result<(), String> {
    open(url(id)?)
}

#[cfg(test)]
mod tests;
