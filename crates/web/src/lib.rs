//! #496: The engine as a WebAssembly module for the browser, without wasm-bindgen.
//!
//! The page writes the request `{"cmd": …, "args": …}` (UTF-8) into memory from `alloc` and passes it to `call`. The
//! answer is `[length: u32, little endian][JSON]` with `{"ok": <result>}` or `{"error": <message>}`, where the message
//! has `code`, `params` and `text`; the page gives both blocks back with `release`. Commands as in
//! [`engine::dispatch`], without a data folder: there are the bundled series and those of the user that the page adds to
//! the request as `series` (#503). Being part of the request, they are the same in all instances.
//!
//! #497: To use several cores, the page gives the same request to several instances with `part` (part `index` of
//! `count`) and all their answers to one instance with `merge` ([`engine::parts`]).
//!
//! The module imports from `host`: `now_ms` and `epoch_ms` (clock, see [`engine::clock`]), `progress` (runs done and
//! their total during a computation, #498), `preparing` (return paths generated before the runs) and `log` (text of a panic; after one the instance must not be
//! used any more). The page itself is built from `crates/app/ui` and `www` by `make web`.

use std::path::Path;

use engine::library::{with_own, OwnSeries};
use engine::message::Message;
use engine::parts::Part;
use serde_json::{json, Value};

/// Answers a request (JSON text) with the answer as JSON text.
pub fn answer(request: &[u8]) -> Vec<u8> {
    envelope(parse(request).and_then(|v| {
        let (cmd, args) = command(&v);
        with_own(own_series(&v), || {
            engine::dispatch::call(cmd, args, library(), Path::new(""))
        })
        .map(|v| v.to_string())
    }))
}

/// #497: Computes part `index` of `count` of a request: a byte 1 and the part for [`merge`], or a byte 0 and the answer
/// with the error.
pub fn part(request: &[u8], index: usize, count: usize) -> Vec<u8> {
    let part = parse(request).and_then(|v| {
        let (cmd, args) = command(&v);
        let part = Part::new(index, count)
            .ok_or_else(|| engine::msg!(raw_error, detail = format!("no part {index} of {count}")))?;
        with_own(own_series(&v), || {
            engine::parts::compute(cmd, args, library(), Path::new(""), part)
        })
    });
    let (ok, rest) = match part {
        Ok(bytes) => (1, bytes),
        Err(e) => (0, envelope(Err(e))),
    };
    [vec![ok], rest].concat()
}

/// #497: Answers a request from all its parts (in any order, without their first byte), like [`answer`].
pub fn merge(request: &[u8], parts: &[&[u8]]) -> Vec<u8> {
    envelope(parse(request).and_then(|v| {
        let (cmd, args) = command(&v);
        with_own(own_series(&v), || {
            engine::parts::merge(cmd, args, library(), Path::new(""), parts)
        })
    }))
}

fn envelope(result: Result<String, Message>) -> Vec<u8> {
    match result {
        Ok(json) => format!(r#"{{"ok":{json}}}"#),
        Err(e) => json!({ "error": e }).to_string(),
    }
    .into_bytes()
}

fn parse(request: &[u8]) -> Result<Value, Message> {
    serde_json::from_slice(request).map_err(|e| engine::msg!(raw_error, detail = e.to_string()))
}

fn command(request: &Value) -> (&str, &Value) {
    (request["cmd"].as_str().unwrap_or_default(), &request["args"])
}

/// #503: `series` of the request: reference → text of the file, or `null` if the browser does not have it.
fn own_series(request: &Value) -> OwnSeries {
    let texts = request["series"].as_object().into_iter().flatten();
    texts
        .map(|(reference, text)| (reference.clone(), text.as_str().map(str::to_string)))
        .collect()
}

fn library() -> &'static Path {
    Path::new(engine::library::NO_FOLDER)
}

#[cfg(target_arch = "wasm32")]
mod abi;

#[cfg(test)]
mod tests;
