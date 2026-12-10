//! #427: Protocol revision 2026-07-28 next to the older ones. A request whose `_meta` names the version
//! (`io.modelcontextprotocol/protocolVersion`) is answered without a handshake: `server/discover` instead of
//! `initialize`, `resultType` in every result, `ttlMs` and `cacheScope` in lists and readings, the skill
//! (`skills.rs`) and questions to the user as `input_required` (`ask.rs`). A request without it is answered as before.

use serde_json::{json, Value};

use super::*;

/// The revision of the protocol without handshake.
pub(crate) const MODERN: &str = "2026-07-28";

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

/// Error of the protocol for a version the server does not speak.
pub(crate) const UNSUPPORTED_VERSION: i64 = -32022;

/// Lists and the skill change only with a new version of the program; an hour of freshness.
const TTL_MS: u64 = 3_600_000;

/// How a request is to be answered.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Era {
    /// Up to 2025-11-25, after `initialize`.
    Legacy,
    /// 2026-07-28: `can_ask` says the request declares elicitation in form mode.
    Modern { can_ask: bool },
}

impl Era {
    /// The result of a request: with `resultType` in the new revision.
    pub(crate) fn complete(self, mut result: Value) -> Value {
        if let (Era::Modern { .. }, Some(map)) = (self, result.as_object_mut()) {
            map.insert("resultType".into(), json!("complete"));
        }
        result
    }
}

/// The request names a version of the protocol in `_meta`: the new revision decides how it is answered.
pub(crate) fn names_version(params: &Value) -> bool {
    params.get("_meta").is_some_and(|m| m.get(VERSION_KEY).is_some())
}

/// Every version the server speaks, newest first.
pub(crate) fn supported() -> Vec<&'static str> {
    std::iter::once(MODERN)
        .chain(PROTOCOL_VERSIONS.iter().copied())
        .collect()
}

/// The client can ask the user with a form: `elicitation` declared, empty (form) or with `form`.
fn can_ask(capabilities: &Value) -> bool {
    capabilities
        .get("elicitation")
        .and_then(Value::as_object)
        .is_some_and(|e| e.is_empty() || e.contains_key("form"))
}

/// A list or a reading: complete, with freshness and scope (the answers depend on the settings of this computer).
fn cached(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["ttlMs"] = json!(TTL_MS);
    result["cacheScope"] = json!("private");
    result
}

/// Answer to `server/discover`: versions, capabilities with the skill extension, server and description.
fn discover() -> Value {
    json!({
        "supportedVersions": supported(),
        "capabilities": {
            "tools": { "listChanged": false },
            "resources": {},
            "extensions": { skills::EXTENSION: {} },
        },
        "_meta": { SERVER_INFO_KEY: { "name": "vivaplan", "title": "VivaPlan", "version": env!("CARGO_PKG_VERSION") } },
        "instructions": INSTRUCTIONS,
    })
}

impl Server {
    /// Answers a request of the revision 2026-07-28; `None` while a computation runs (its thread answers).
    pub(crate) fn modern(&mut self, id: Value, method: &str, params: &Value) -> Option<String> {
        let meta = &params["_meta"];
        let asked = &meta[VERSION_KEY];
        if !asked.is_string() {
            return Some(error(
                id,
                INVALID_PARAMS,
                &format!("{VERSION_KEY} in _meta must be a string"),
            ));
        }
        if asked != MODERN {
            let data = json!({ "supported": supported(), "requested": asked });
            return Some(error_with(
                id,
                UNSUPPORTED_VERSION,
                "Unsupported protocol version",
                Some(data),
            ));
        }
        let Some(capabilities) = meta.get(CAPABILITIES_KEY).filter(|c| c.is_object()) else {
            return Some(error(
                id,
                INVALID_PARAMS,
                &format!("_meta lacks {CAPABILITIES_KEY} (an object; {{}} without capabilities)"),
            ));
        };
        let era = Era::Modern {
            can_ask: can_ask(capabilities),
        };
        Some(match method {
            "server/discover" => response(id, cached(discover())),
            "tools/list" => response(id, cached(json!({ "tools": tools::listed(&lock(&self.session)) }))),
            "tools/call" => return self.call_tool(id, params, era),
            other => match skills::answer(other, params) {
                Some(Ok(result)) => response(id, cached(result)),
                Some(Err((code, message, data))) => error_with(id, code, &message, data),
                None => error(id, METHOD_NOT_FOUND, &format!("Method not found: {other}")),
            },
        })
    }
}

#[cfg(test)]
mod tests;
