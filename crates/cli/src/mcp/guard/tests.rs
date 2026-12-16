use super::*;
use crate::mcp::modern::MODERN;
use serde_json::{json, Map};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The output of the server: the answers of the thread of a computation.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Capture {
    fn messages(&self) -> Vec<Value> {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The answer to the request `id`, waiting for the thread of the computation.
    fn answer(&self, id: i64) -> Value {
        let end = Instant::now() + Duration::from_secs(300);
        loop {
            if let Some(a) = self.messages().into_iter().find(|m| m["id"] == id) {
                return a;
            }
            assert!(Instant::now() < end, "no answer to {id}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// A server with the language German (#416) and the example plan open as p1.
fn server() -> (Server, Capture) {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    let mut settings = Map::new();
    settings.insert("language".into(), json!("de"));
    let session = Session::new(
        crate::AppData {
            library: Some(lib),
            settings,
        },
        false,
    );
    let out = Capture::default();
    let mut s = Server::with_output(session, Box::new(out.clone()));
    let open = call(&mut s, 1, "plan_open", json!({ "example": true }));
    assert_eq!(open["result"]["isError"], false, "{open}");
    (s, out)
}

fn fail_in(s: &Server, tool: Option<&'static str>) {
    lock(&s.session).fail_in = tool;
}

fn request(id: i64, tool: &str, args: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": args } })
}

fn send(s: &mut Server, msg: &Value) -> Option<Value> {
    s.handle(&msg.to_string()).map(|a| serde_json::from_str(&a).unwrap())
}

fn call(s: &mut Server, id: i64, tool: &str, args: Value) -> Value {
    send(s, &request(id, tool, args)).expect("answer")
}

fn text(answer: &Value) -> String {
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// The answer is the error of a program error in `tool` (AK1), without the text of the panic (AK4).
fn assert_program_error(answer: &Value, id: i64, tool: &str) {
    assert_eq!(answer["id"], id, "{answer}");
    assert_eq!(answer["error"]["code"], INTERNAL_ERROR, "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    for word in ["Programmfehler", "melden", tool] {
        assert!(message.contains(word), "{word}: {message}");
    }
    for leak in ["Muster Anna", "#456 test", ".rs"] {
        assert!(!message.contains(leak), "{leak}: {message}");
    }
}

/// #456/AK1, AK4: A program error in a tool answers the request with -32603, the tool and a way out, without the text
/// of the panic; the session goes on. In the old and the new form of the answers.
#[test]
fn issue_456_ak1_ak4_program_error_answers_only_the_request() {
    let (mut s, _) = server();
    fail_in(&s, Some("plan_get"));
    let failed = call(&mut s, 2, "plan_get", json!({ "plan": "p1", "path": "wealth" }));
    assert_program_error(&failed, 2, "plan_get");
    let mut modern = request(3, "plan_get", json!({ "plan": "p1", "path": "wealth" }));
    modern["params"]["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    assert_program_error(&send(&mut s, &modern).unwrap(), 3, "plan_get");
    fail_in(&s, None);
    let next = call(&mut s, 4, "plan_get", json!({ "plan": "p1", "path": "wealth" }));
    assert_eq!(next["result"]["isError"], false, "{next}");
}

/// #456/AK1: The text names the tool in the language of the app; English without a language in the settings.
#[test]
fn issue_456_ak1_text_in_the_language_of_the_app() {
    let (s, _) = server();
    let error =
        |s: &Server| -> Value { serde_json::from_str(&failed_tool(&lock(&s.session), json!(5), "describe")).unwrap() };
    let de = error(&s);
    assert!(
        de["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Interner Programmfehler in describe."),
        "{de}"
    );
    lock(&s.session).data.settings.remove("language");
    let en = error(&s);
    assert!(
        en["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Internal program error in describe."),
        "{en}"
    );
    let long = failed_tool(&lock(&s.session), json!(6), &"x".repeat(500));
    assert!(!long.contains(&"x".repeat(MAX_TOOL_CHARS + 1)), "{long}");
}

/// #456/AK1: A notification or an unreadable line gets no answer after a program error.
#[test]
fn issue_456_ak1_no_answer_without_id() {
    let (s, _) = server();
    let session = lock(&s.session);
    assert_eq!(failed(&session, "{\"jsonrpc\":\"2.0\",\"method\":\"x\"}"), None);
    assert_eq!(failed(&session, "not json"), None);
    let by_method: Value = serde_json::from_str(&failed(&session, "{\"id\":9,\"method\":\"ping\"}").unwrap()).unwrap();
    assert!(
        by_method["error"]["message"].as_str().unwrap().contains("ping"),
        "{by_method}"
    );
}

/// #456/AK2: A program error in a computation answers with the same error; no result is kept and the next computation
/// starts.
#[test]
fn issue_456_ak2_program_error_in_a_computation() {
    let (mut s, out) = server();
    fail_in(&s, Some("compute"));
    assert_eq!(
        send(&mut s, &request(7, "simulation_run", json!({ "plan": "p1" }))),
        None
    );
    assert_program_error(&out.answer(7), 7, "simulation_run");
    assert_eq!(lock(&s.session).results.len(), 0);
    fail_in(&s, None);
    assert_eq!(
        send(&mut s, &request(8, "simulation_run", json!({ "plan": "p1" }))),
        None
    );
    let next = out.answer(8);
    assert_eq!(next["result"]["isError"], false, "{next}");
    let list = call(&mut s, 9, "result_list", json!({}));
    assert!(text(&list).contains("\"r1\""), "{list}");
    s.shutdown();
}

/// #456/AK3: A program error in the middle of a change leaves the plan, its changes, its steps and the results as
/// before the request; the session stays usable.
#[test]
fn issue_456_ak3_plan_as_before_the_request() {
    let (mut s, _) = server();
    let original = text(&call(
        &mut s,
        2,
        "plan_get",
        json!({ "plan": "p1", "path": "wealth.stockShare" }),
    ));
    let set = |share: f64| json!({ "plan": "p1", "changes": [{ "path": "wealth.stockShare", "value": share }] });
    let first = call(&mut s, 3, "plan_set", set(0.3));
    assert_eq!(first["result"]["isError"], false, "{first}");
    let state = |s: &mut Server| {
        [
            text(&call(s, 10, "plan_get", json!({ "plan": "p1" }))),
            text(&call(s, 11, "plan_changes", json!({ "plan": "p1" }))),
            text(&call(s, 12, "result_list", json!({}))),
        ]
    };
    let before = state(&mut s);
    fail_in(&s, Some("plan_set"));
    assert_program_error(&call(&mut s, 4, "plan_set", set(0.5)), 4, "plan_set");
    fail_in(&s, None);
    assert_eq!(state(&mut s), before);
    let undo = call(&mut s, 5, "plan_undo", json!({ "plan": "p1" }));
    assert_eq!(undo["result"]["isError"], false, "{undo}");
    let after = text(&call(
        &mut s,
        6,
        "plan_get",
        json!({ "plan": "p1", "path": "wealth.stockShare" }),
    ));
    assert_eq!(after, original);
    let none = call(&mut s, 7, "plan_undo", json!({ "plan": "p1" }));
    assert_eq!(none["result"]["isError"], true, "only one step to undo: {none}");
}

/// #456/AK3: A program error while opening a plan opens none: the next plan is p2 again.
#[test]
fn issue_456_ak3_failed_open_opens_nothing() {
    let (mut s, _) = server();
    fail_in(&s, Some("plan_open"));
    assert_program_error(
        &call(&mut s, 2, "plan_open", json!({ "example": true })),
        2,
        "plan_open",
    );
    fail_in(&s, None);
    let open = call(&mut s, 3, "plan_open", json!({ "example": true }));
    assert!(text(&open).contains("\"p2\""), "{open}");
    assert_eq!(lock(&s.session).plans.len(), 2);
}

/// Values at the limits for every argument (AK5).
fn limits() -> Vec<Value> {
    vec![
        Value::Null,
        json!(""),
        json!("x"),
        json!("p1"),
        json!(-1),
        json!(0),
        json!(i64::MAX),
        json!(1e308),
        json!(true),
        json!([]),
        json!([null]),
        json!({}),
        json!("x".repeat(100_000)),
    ]
}

/// #456/AK5: Every tool (`plan_save` is left out: read only), every argument and values at the limits: no answer is a
/// program error, also not that of a computation.
#[test]
fn issue_456_ak5_limits_cause_no_program_error() {
    let (mut s, out) = server();
    lock(&s.session).read_only = true;
    let tools = send(&mut s, &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
    let mut id = 100;
    let mut answers = Vec::new();
    for tool in tools["result"]["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        let props = tool["inputSchema"]["properties"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let base = if props.contains_key("plan") {
            json!({ "plan": "p1" })
        } else {
            json!({})
        };
        answers.extend(send(&mut s, &request(id, name, Value::Null)));
        for key in props.keys() {
            for v in limits() {
                id += 1;
                let mut args = base.clone();
                args[key] = v;
                // A computation answers from its thread: wait for it, so the next one is not refused as running.
                match send(&mut s, &request(id, name, args)) {
                    Some(a) => answers.push(a),
                    None => answers.push(out.answer(id)),
                }
            }
        }
    }
    s.shutdown();
    answers.extend(out.messages());
    let failed: Vec<&Value> = answers
        .iter()
        .filter(|a| a["error"]["code"] == INTERNAL_ERROR)
        .collect();
    assert!(failed.is_empty(), "{failed:?}");
}
