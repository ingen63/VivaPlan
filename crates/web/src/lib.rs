//! #496: The engine as a WebAssembly module for the browser, without wasm-bindgen.
//!
//! The page writes the request `{"cmd": …, "args": …}` (UTF-8) into memory from `alloc` and passes it to `call`. The
//! answer is `[length: u32, little endian][JSON]` with `{"ok": <result>}` or `{"error": <message>}`, where the message
//! has `code`, `params` and `text`; the page gives both blocks back with `release`. Commands as in
//! [`engine::dispatch`], without a data folder: only the bundled series exist.
//!
//! The module imports from `host`: `now_ms` and `epoch_ms` (clock, see [`engine::clock`]) and `log` (text of a panic;
//! after one the instance must not be used any more).

use std::path::Path;

use serde_json::{json, Value};

/// Answers a request (JSON text) with the answer as JSON text.
pub fn answer(request: &[u8]) -> Vec<u8> {
    let out = match compute(request) {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    };
    out.to_string().into_bytes()
}

fn compute(request: &[u8]) -> Result<Value, engine::message::Message> {
    let v: Value = serde_json::from_slice(request).map_err(|e| engine::msg!(raw_error, detail = e.to_string()))?;
    let cmd = v["cmd"].as_str().unwrap_or_default();
    engine::dispatch::call(cmd, &v["args"], Path::new(engine::library::NO_FOLDER), Path::new(""))
}

#[cfg(target_arch = "wasm32")]
mod abi;

#[cfg(test)]
mod tests;
