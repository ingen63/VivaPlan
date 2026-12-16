//! #456: A program error (panic) in one request ends only that request: the request gets an error of the protocol,
//! the open plans are as before it and the session goes on.

use std::panic::{catch_unwind, AssertUnwindSafe};

use serde_json::Value;

use super::session::Session;
use super::{error, lock, Server};

/// JSON-RPC code of an internal error.
pub(crate) const INTERNAL_ERROR: i64 = -32603;

/// At most this many characters of the tool name the AI sent go into the answer.
const MAX_TOOL_CHARS: usize = 64;

impl Server {
    /// Answers one line (see [`Server::respond`]); after a program error the open plans are restored and the request
    /// is answered with an error.
    pub(crate) fn handle(&mut self, line: &str) -> Option<String> {
        let before = lock(&self.session).snapshot();
        match catch_unwind(AssertUnwindSafe(|| self.respond(line))) {
            Ok(answer) => answer,
            Err(_) => {
                let mut session = lock(&self.session);
                session.restore(before);
                failed(&session, line)
            }
        }
    }
}

/// The answer to the request in `line` after a program error; `None` for a notification or an unreadable line.
fn failed(session: &Session, line: &str) -> Option<String> {
    let msg: Value = serde_json::from_str(line.trim()).ok()?;
    let id = msg.get("id")?.clone();
    let tool = msg["params"]["name"]
        .as_str()
        .or(msg["method"].as_str())
        .unwrap_or_default();
    Some(failed_tool(session, id, tool))
}

/// The error for the request `id` after a program error in `tool`: in the language of the app, with the tool and a
/// way out, never with the text of the panic (it may hold values of the plan).
pub(crate) fn failed_tool(session: &Session, id: Value, tool: &str) -> String {
    let tool: String = tool.chars().take(MAX_TOOL_CHARS).collect();
    let text = engine::choices::label(session.data.language(), "ai.internal_error")
        .unwrap_or_default()
        .replace("{tool}", &tool);
    error(id, INTERNAL_ERROR, &text)
}

#[cfg(test)]
mod tests;
