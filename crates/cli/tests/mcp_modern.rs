//! #427: The MCP server `vivaplan mcp` as a process in protocol revision 2026-07-28 (no handshake, `_meta` in every
//! request), with the skill `vivaplan` and the question of `plan_save` as `input_required`.

// #116: memory limit per test process (engine::test_alloc).
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{json, Value};

const MODERN: &str = "2026-07-28";
const SKILL: &str = "skill://vivaplan/SKILL.md";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Data folder of the app below the home folder `home` (as in `tests/mcp.rs`).
fn app_data_in(home: &Path) -> PathBuf {
    let base = if cfg!(target_os = "macos") {
        home.join("Library").join("Application Support")
    } else if cfg!(windows) {
        home.join("AppData").join("Roaming")
    } else {
        home.join(".local").join("share")
    };
    base.join("ch.vivaplan-app.desktop")
}

/// #427: activates the data folder of the app with a token of the test key, so that the server also answers in a
/// build with the feature `beta-token` (`--all-features` in the coverage job, #270).
fn activate(home: &Path) {
    let token = engine::beta::issue(&engine::beta::TEST_SEED, "T001", "AB", "2099-12-31").unwrap();
    let key = engine::beta::test_key();
    engine::beta::activate(&app_data_in(home), &token, Some(&key), "2026-11-25").unwrap();
}

struct Server {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
    /// Client capabilities sent in `_meta` of every request.
    capabilities: Value,
}

impl Server {
    fn start(home: &Path, capabilities: Value) -> Server {
        activate(home);
        let mut child = Command::new(env!("CARGO_BIN_EXE_vivaplan"))
            .args(["mcp", "--library"])
            .arg(root().join("crates/engine/data"))
            .env("HOME", home)
            .env("APPDATA", home.join("AppData").join("Roaming"))
            .env("USERPROFILE", home)
            .env_remove("XDG_DATA_HOME")
            .env("LC_ALL", "de_CH.UTF-8")
            .env(engine::beta::TEST_KEY_VAR, "1")
            .current_dir(root())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Server {
            child,
            input,
            output,
            next: 0,
            capabilities,
        }
    }

    fn meta(&self) -> Value {
        json!({
            "io.modelcontextprotocol/protocolVersion": MODERN,
            "io.modelcontextprotocol/clientCapabilities": self.capabilities,
            "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
        })
    }

    fn send(&mut self, msg: &Value) {
        writeln!(self.input, "{msg}").unwrap();
        self.input.flush().unwrap();
    }

    fn read(&mut self) -> Value {
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        assert!(line.ends_with('\n'), "one answer per line: {line:?}");
        serde_json::from_str(&line).unwrap()
    }

    /// Sends a request with `_meta` of the new revision (and the fields of `meta`); its id.
    fn post(&mut self, method: &str, mut params: Value, meta: Value) -> u64 {
        self.next += 1;
        let mut m = self.meta();
        for (k, v) in meta.as_object().unwrap() {
            m[k] = v.clone();
        }
        params["_meta"] = m;
        let id = self.next;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        id
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.post(method, params, json!({}));
        let answer = self.read();
        assert_eq!(answer["id"], id, "{answer}");
        answer
    }

    /// Calls a tool; the result must be complete. Its text and whether it is an error.
    fn tool(&mut self, name: &str, args: Value) -> (String, bool) {
        let a = self.request("tools/call", json!({ "name": name, "arguments": args }));
        assert_eq!(a["result"]["resultType"], "complete", "{a}");
        (
            a["result"]["content"][0]["text"].as_str().unwrap().to_string(),
            a["result"]["isError"] == true,
        )
    }

    fn close(mut self) {
        drop(self.input);
        let status = self.child.wait().unwrap();
        assert!(status.success(), "{status}");
        let mut rest = String::new();
        self.output.read_line(&mut rest).unwrap();
        assert!(rest.is_empty(), "no further output: {rest}");
    }
}

fn data(text: &str) -> Value {
    let json = text.split("\n\nModel calculation").next().unwrap();
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}: {text}"))
}

/// The example plan with `paths` parametric paths and the sweeps `sweeps` in `dir`.
fn plan_file(dir: &Path, paths: u64, sweeps: Value) -> PathBuf {
    let mut plan = engine::api::example_plan();
    plan["returns"]["source"] = json!("parametric");
    plan["returns"]["parametric"]["paths"] = json!(paths);
    plan["scenarios"]["sweeps"] = sweeps;
    let file = dir.join("plan.vplan");
    std::fs::write(&file, serde_json::to_string_pretty(&plan).unwrap()).unwrap();
    file
}

/// #427/AK2: a session of the new revision without handshake: discovery, tool list, reading, computing with progress
/// and cancellation, an experiment; at the end of the input the server ends.
// slow: starts the program and computes over stdio
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_427_ak2_session_without_handshake_over_stdio() {
    let tmp = tempfile::tempdir().unwrap();
    let mut s = Server::start(tmp.path(), json!({}));
    let a = s.request("server/discover", json!({}));
    assert_eq!(a["result"]["supportedVersions"][0], MODERN, "{a}");
    let a = s.request("tools/list", json!({}));
    assert_eq!(a["result"]["resultType"], "complete");
    assert!(
        a["result"]["ttlMs"].as_u64().is_some() && a["result"]["cacheScope"] == "private",
        "{a}"
    );
    assert_eq!(a["result"]["tools"].as_array().unwrap().len(), 15);
    // As before: an empty plan names the missing inputs.
    let (text, error) = s.tool("plan_open", json!({ "new": true }));
    assert!(!error, "{text}");
    assert!(data(&text)["missing"].is_array(), "{text}");
    let file = plan_file(tmp.path(), 300, json!([]));
    let (text, error) = s.tool("plan_open", json!({ "path": file.display().to_string() }));
    assert!(!error, "{text}");
    let plan = data(&text)["plan"].as_str().unwrap().to_string();
    let (text, error) = s.tool("simulation_run", json!({ "plan": plan }));
    assert!(!error && text.contains("Model calculation without guarantee"), "{text}");
    let experiment = json!({
        "budget": { "paths": 200 },
        "metrics": [{ "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } }],
        "vary": [{ "path": "pension.pk.lumpsum", "values": [0, 1] }],
    });
    let (text, error) = s.tool("evaluate", json!({ "plan": plan, "experiment": experiment }));
    assert!(!error, "{text}");
    // A long computation reports its progress with the token of `_meta` and is cancelled without an answer.
    let sweeps = json!([
        { "param": "flows.spendingFactor", "from": 0.5, "to": 1.5, "step": 0.01 },
        { "param": "wealth.stockShare", "from": 0.0, "to": 1.0, "step": 0.05 },
    ]);
    let dir = tmp.path().join("long");
    std::fs::create_dir_all(&dir).unwrap();
    let long = plan_file(&dir, 20_000, sweeps);
    let (text, _) = s.tool("plan_open", json!({ "path": long.display().to_string() }));
    let long_plan = data(&text)["plan"].as_str().unwrap().to_string();
    let id = s.post(
        "tools/call",
        json!({ "name": "simulation_run", "arguments": { "plan": long_plan, "confirm": true } }),
        json!({ "progressToken": "long" }),
    );
    let m = s.read();
    assert_eq!(m["method"], "notifications/progress", "{m}");
    assert_eq!(m["params"]["progressToken"], "long");
    s.send(&json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": id } }));
    let next = s.post(
        "tools/call",
        json!({ "name": "describe", "arguments": { "section": "limits" } }),
        json!({}),
    );
    loop {
        let m = s.read();
        if m["method"] == "notifications/progress" {
            continue;
        }
        assert_eq!(m["id"], next, "no answer to the cancelled call: {m}");
        assert_eq!(m["result"]["resultType"], "complete");
        break;
    }
    s.close();
}

/// Calls plan_save with overwrite; the result (`input_required` with the question, or complete).
fn save(s: &mut Server, plan: &str, extra: Value) -> Value {
    let mut params = json!({ "name": "plan_save", "arguments": { "plan": plan, "overwrite": true } });
    for (k, v) in extra.as_object().unwrap() {
        params[k] = v.clone();
    }
    s.request("tools/call", params)["result"].clone()
}

/// #427/AK2: plan_save asks before replacing a file with `input_required` (form, one yes or no); the call with the
/// answer and the state writes only on accept; an unknown state or other arguments are refused; a client without
/// form elicitation gets the refusal of rule 2.
// slow: starts the program over stdio
#[test]
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_427_ak2_plan_save_asks_with_input_required() {
    let tmp = tempfile::tempdir().unwrap();
    let file = plan_file(tmp.path(), 300, json!([]));
    let original = std::fs::read(&file).unwrap();
    let mut s = Server::start(tmp.path(), json!({ "elicitation": { "form": {} } }));
    let (text, _) = s.tool("plan_open", json!({ "path": file.display().to_string() }));
    let plan = data(&text)["plan"].as_str().unwrap().to_string();
    let (text, error) = s.tool(
        "plan_set",
        json!({ "plan": plan, "changes": [{ "path": "wealth.stockShare", "value": 0.25 }] }),
    );
    assert!(!error, "{text}");
    let asked = save(&mut s, &plan, json!({}));
    assert_eq!(asked["resultType"], "input_required", "{asked}");
    let question = &asked["inputRequests"]["replace"];
    assert_eq!(question["method"], "elicitation/create");
    assert_eq!(question["params"]["mode"], "form");
    assert_eq!(question["params"]["requestedSchema"]["required"], json!(["replace"]));
    assert!(
        question["params"]["message"].as_str().unwrap().contains("plan.vplan"),
        "{question}"
    );
    let state = asked["requestState"].clone();
    // Other arguments and an unknown state are refused; the question stays open.
    let a = s.request(
        "tools/call",
        json!({ "name": "plan_save", "arguments": { "plan": plan }, "requestState": state }),
    );
    assert_eq!(a["error"]["code"], -32602, "{a}");
    let a = s.request(
        "tools/call",
        json!({ "name": "plan_save", "arguments": { "plan": plan, "overwrite": true }, "requestState": "forged" }),
    );
    assert_eq!(a["error"]["code"], -32602, "{a}");
    // Declined: nothing written.
    let declined = save(
        &mut s,
        &plan,
        json!({ "requestState": state, "inputResponses": { "replace": { "action": "decline" } } }),
    );
    assert_eq!(declined["resultType"], "complete", "{declined}");
    assert_eq!(
        data(declined["content"][0]["text"].as_str().unwrap())["saved"],
        Value::Null
    );
    assert_eq!(std::fs::read(&file).unwrap(), original);
    // The same state a second time: already answered.
    let a = s.request(
        "tools/call",
        json!({ "name": "plan_save", "arguments": { "plan": plan, "overwrite": true }, "requestState": state }),
    );
    assert_eq!(a["error"]["code"], -32602, "{a}");
    // Accepted: replaced with a backup.
    let asked = save(&mut s, &plan, json!({}));
    let accept = json!({ "action": "accept", "content": { "replace": true } });
    let done = save(
        &mut s,
        &plan,
        json!({ "requestState": asked["requestState"], "inputResponses": { "replace": accept } }),
    );
    assert_eq!(done["isError"], false, "{done}");
    assert_eq!(
        data(done["content"][0]["text"].as_str().unwrap())["backup"],
        "plan.vplan.bak"
    );
    assert_eq!(std::fs::read(tmp.path().join("plan.vplan.bak")).unwrap(), original);
    // A client without form elicitation: rule 2 refuses to replace.
    s.capabilities = json!({ "elicitation": { "url": {} } });
    let refused = save(&mut s, &plan, json!({}));
    assert_eq!(refused["resultType"], "complete", "{refused}");
    assert_eq!(refused["isError"], true, "{refused}");
    s.close();
}

/// #427/AK3, AK4, AK7: the skill over stdio in the new revision; a client of an older version signs on as before and
/// finds neither skill nor resources.
// slow: starts the program over stdio
#[test]
fn issue_427_ak3_ak4_ak7_skill_over_stdio() {
    let tmp = tempfile::tempdir().unwrap();
    let mut s = Server::start(tmp.path(), json!({}));
    let a = s.request("server/discover", json!({}));
    assert_eq!(
        a["result"]["capabilities"]["extensions"]["io.modelcontextprotocol/skills"],
        json!({}),
        "{a}"
    );
    assert_eq!(a["result"]["capabilities"]["resources"], json!({}), "{a}");
    let list = s.request("skills/list", json!({}));
    let skill = &list["result"]["skills"][0];
    assert_eq!(skill["uri"], SKILL, "{list}");
    assert_eq!(skill["frontmatter"]["name"], "vivaplan");
    let got = s.request("skills/get", json!({ "uri": SKILL }));
    assert_eq!(&got["result"]["skill"], skill);
    let read = s.request("resources/read", json!({ "uri": SKILL }));
    let text = read["result"]["contents"][0]["text"].as_str().unwrap();
    assert_eq!(skill["resources"][0]["size"], text.len());
    assert!(skill["resources"][0]["digest"].as_str().unwrap().starts_with("sha256:"));
    assert!(text.starts_with("---\nname: vivaplan\n"), "{text}");
    s.close();
    // AK7: older version.
    let mut s = Server::start(tmp.path(), json!({}));
    s.next += 1;
    s.send(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }));
    let a = s.read();
    assert_eq!(a["result"]["protocolVersion"], "2025-11-25", "{a}");
    assert_eq!(
        a["result"]["capabilities"],
        json!({ "tools": { "listChanged": false } })
    );
    s.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    for (id, method) in [(2, "skills/list"), (3, "resources/read"), (4, "server/discover")] {
        s.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": { "uri": SKILL } }));
        let a = s.read();
        assert_eq!(a["error"]["code"], -32601, "{method}: {a}");
    }
    s.close();
}
