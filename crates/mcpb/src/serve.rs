//! #383/AK4, AK5: the starter as MCP server of its own when there is no app to start: JSON-RPC 2.0 over standard input
//! and output, one message per line (like `vivaplan mcp`). Sign-on, `ping` and the tool list work; every tool call is
//! answered with the text that says what to do.

use std::io::{BufRead, Write};
use std::path::Path;

use serde_json::{json, Value};

/// Versions of the protocol, newest first (as `vivaplan mcp`); another request gets the newest.
const PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;

/// The tools of the package (`manifest.json` one folder above the starter, `server/`), so that the AI sees the usual
/// names and gets the text when calling any of them; `describe` alone if the manifest cannot be read.
pub(crate) fn package_tools(starter: Option<&Path>) -> Vec<Value> {
    let listed = starter
        .and_then(|s| s.parent()?.parent().map(|d| d.join("manifest.json")))
        .and_then(|m| std::fs::read_to_string(m).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|m| m["tools"].as_array().cloned())
        .unwrap_or_default();
    let mut tools: Vec<Value> = listed
        .iter()
        .filter_map(|t| Some(tool(t["name"].as_str()?, t["description"].as_str().unwrap_or(""))))
        .collect();
    if tools.is_empty() {
        tools.push(tool("describe", "Explains what VivaPlan computes."));
    }
    tools
}

fn tool(name: &str, description: &str) -> Value {
    json!({ "name": name, "description": description, "inputSchema": { "type": "object" } })
}

/// The answer to one line of input; `None` for a notification or an empty line.
pub(crate) fn handle(line: &str, text: &str, tools: &[Value]) -> Option<String> {
    if line.trim().is_empty() {
        return None;
    }
    let Ok(msg) = serde_json::from_str::<Value>(line) else {
        return Some(error(Value::Null, PARSE_ERROR, "Parse error"));
    };
    let id = msg.get("id").filter(|id| !id.is_null())?.clone();
    let result = match msg["method"].as_str().unwrap_or("") {
        "initialize" => initialize(&msg["params"], text),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools }),
        "tools/call" => json!({ "content": [{ "type": "text", "text": text }], "isError": true }),
        other => return Some(error(id, METHOD_NOT_FOUND, &format!("Method not found: {other}"))),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string())
}

fn initialize(params: &Value, text: &str) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or("");
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|v| **v == asked)
        .unwrap_or(&PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "vivaplan", "title": "VivaPlan", "version": env!("CARGO_PKG_VERSION") },
        "instructions": text,
    })
}

fn error(id: Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

/// Answers the lines of `input` on `output` until the input ends.
pub(crate) fn serve(input: impl BufRead, output: &mut impl Write, text: &str, tools: &[Value]) {
    for line in input.split(b'\n') {
        let Ok(line) = line else { return };
        if let Some(answer) = handle(&String::from_utf8_lossy(&line), text, tools) {
            if writeln!(output, "{answer}").and_then(|()| output.flush()).is_err() {
                return;
            }
        }
    }
}
