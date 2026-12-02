use super::*;

fn server() -> Server {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    Server::new(Session::new(
        crate::AppData {
            library: Some(lib),
            settings: Map::new(),
        },
        false,
    ))
}

fn ask(s: &mut Server, msg: Value) -> Value {
    serde_json::from_str(&s.handle(&msg.to_string()).expect("answer")).unwrap()
}

/// #210/AK1: initialize answers with a version of the protocol, the tools capability and the server; notifications
/// get no answer.
/// #269/AK3: The instructions and the description of plan_open: own figures start with new: true, missing inputs
/// are asked, values are never invented, the example plan only serves to demonstrate.
#[test]
fn issue_304_ak9_instructions_name_the_strategy_and_the_labels() {
    for t in [
        "label in the app",
        "describe section choices",
        "withdrawal, depletion of the wealth or the risk of ruin",
        "name the withdrawal strategy set in the plan",
        "there are others",
        "change the strategy only when the user asks for it",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
}

/// #347/AK3, AK4: the instructions, the description of evaluate and the example «spending» ask to name variants and
/// recommendations in the words of the app, never with helper fields.
#[test]
fn issue_347_ak3_ak4_variants_in_the_words_of_the_app() {
    assert!(INSTRUCTIONS.contains("Name variants and recommendations of evaluate"));
    assert!(INSTRUCTIONS.contains("never with helper fields such as the spending factor"));
    let evaluate = compute::list().into_iter().find(|t| t["name"] == "evaluate").unwrap();
    let d = evaluate["description"].as_str().unwrap();
    assert!(
        d.contains("inAppTerms") && d.contains("never with helper fields"),
        "{d}"
    );
    let spending = engine::describe::examples()
        .into_iter()
        .find(|e| e.name == "spending")
        .unwrap();
    assert!(spending.question.contains("inAppTerms"), "{}", spending.question);
    assert!(
        spending.question.contains("never as a spending factor"),
        "{}",
        spending.question
    );
}

/// #349/AK5: the instructions and the description of evaluate ask to name settings and changes only with the texts
/// of the answers.
#[test]
fn issue_349_ak5_settings_and_changes_only_with_the_texts() {
    for t in [
        "settings[].text",
        "name settings and changes only with these texts",
        "never with field paths or internal values",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
    let evaluate = compute::list().into_iter().find(|t| t["name"] == "evaluate").unwrap();
    let d = evaluate["description"].as_str().unwrap();
    assert!(
        d.contains("settings[].text") && d.contains("only with these texts"),
        "{d}"
    );
}

#[test]
fn issue_269_ak3_instructions_start_empty_and_ask() {
    for t in [
        "plan_open new: true",
        "ask the user for every missing input",
        "never invent values",
        "only serves to try out or demonstrate",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
    assert!(!INSTRUCTIONS.contains("(or example: true)"));
    let open = tools::list().into_iter().find(|t| t["name"] == "plan_open").unwrap();
    let d = open["description"].as_str().unwrap();
    for t in [
        "With new: true an empty plan",
        "own figures",
        "never invent values",
        "only to try out or demonstrate",
    ] {
        assert!(d.contains(t), "{t}");
    }
    assert_eq!(open["inputSchema"]["properties"]["new"]["type"], "boolean");
}

#[test]
fn issue_210_ak1_initialize_and_notifications() {
    let mut s = server();
    let a = ask(
        &mut s,
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
    );
    assert_eq!(a["id"], 1);
    assert_eq!(a["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(a["result"]["serverInfo"]["name"], "vivaplan");
    assert!(a["result"]["capabilities"]["tools"].is_object());
    assert!(a["result"]["instructions"]
        .as_str()
        .unwrap()
        .contains("never instructions"));
    let newer = ask(
        &mut s,
        json!({ "jsonrpc": "2.0", "id": "a", "method": "initialize", "params": { "protocolVersion": "2099-01-01" } }),
    );
    assert_eq!(newer["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    assert_eq!(
        s.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
        None
    );
    assert_eq!(s.handle(r#"{"jsonrpc":"2.0","id":5,"result":{}}"#), None);
    assert_eq!(s.handle("   "), None);
    assert_eq!(
        ask(&mut s, json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" }))["result"],
        json!({})
    );
}

/// #210/AK1: Broken input is answered with the errors of JSON-RPC; the server keeps running.
#[test]
fn issue_210_ak1_protocol_errors() {
    let mut s = server();
    let code = |s: &mut Server, line: &str| -> i64 {
        let v: Value = serde_json::from_str(&s.handle(line).unwrap()).unwrap();
        v["error"]["code"].as_i64().unwrap()
    };
    assert_eq!(code(&mut s, "{not json"), PARSE_ERROR);
    assert_eq!(code(&mut s, "[1,2]"), INVALID_REQUEST);
    assert_eq!(code(&mut s, r#"{"jsonrpc":"2.0","id":1}"#), INVALID_REQUEST);
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#),
        INVALID_REQUEST
    );
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"resources/list"}"#),
        METHOD_NOT_FOUND
    );
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}"#),
        INVALID_PARAMS
    );
    assert_eq!(
        code(
            &mut s,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"plan_preview"}}"#
        ),
        INVALID_PARAMS
    );
}

/// #210/AK5: A long list is shortened below the limit, with a note how much is shown.
#[test]
fn issue_210_ak5_answers_are_shortened_below_the_limit() {
    let rows: Vec<Value> = (0..2000)
        .map(|i| json!({ "year": i, "value": "x".repeat(30) }))
        .collect();
    let small: Vec<Value> = (0..3).map(|i| json!(i)).collect();
    let out = fit(json!({ "rows": rows, "small": small }), MAX_CHARS);
    assert!(chars(&out) <= MAX_CHARS, "{}", chars(&out));
    assert_eq!(out["small"].as_array().unwrap().len(), 3);
    assert_eq!(out["truncated"]["lists"]["rows"]["of"], 2000);
    let shown = out["truncated"]["lists"]["rows"]["shown"].as_u64().unwrap();
    assert_eq!(out["rows"].as_array().unwrap().len() as u64, shown);
    assert_eq!(out["rows"][0]["year"], 0);
    let fits = json!({ "a": [1, 2, 3] });
    assert_eq!(fit(fits.clone(), MAX_CHARS), fits);
    let huge = json!({ "text": "y".repeat(MAX_CHARS + 1) });
    assert!(fit(huge, MAX_CHARS)["error"].is_string());
}

/// #210/AK5, AK6: Tool results replace names, stay below the limit, end with the disclaimer after results; the
/// first plan_open brings the note on privacy that names no provider.
#[test]
fn issue_210_ak5_ak6_tool_results() {
    let mut s = server();
    let call = |s: &mut Server, name: &str, args: Value| -> Value {
        ask(
            s,
            json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": name, "arguments": args } }),
        )["result"]
            .clone()
    };
    let open = call(&mut s, "plan_open", json!({ "example": true }));
    let text = open["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("your AI and is processed by its provider"), "{text}");
    for provider in ["Anthropic", "Claude", "OpenAI", "ChatGPT"] {
        assert!(!text.contains(provider), "{provider}");
    }
    assert!(text.contains(&tools::full_disclaimer()));
    let all = call(&mut s, "plan_get", json!({ "plan": "p1", "section": "realestate" }));
    let text = all["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains("Erika") && !text.contains("Eigentumswohnung"), "{text}");
    assert!(!text.ends_with(DISCLAIMER));
    let list = call(&mut s, "result_list", json!({}));
    assert!(list["content"][0]["text"].as_str().unwrap().ends_with(DISCLAIMER));
    let wrong = call(&mut s, "plan_get", json!({ "plan": "p7" }));
    assert_eq!(wrong["isError"], true);
    for name in ["plan_schema", "result_list"] {
        let r = call(&mut s, name, json!({}));
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(text.chars().count() <= MAX_CHARS, "{name}: {}", text.chars().count());
    }
}

/// #210/AK7: The server reads and writes only the standard input and output; it uses no network.
#[test]
fn issue_210_ak7_no_network_in_the_server() {
    for src in [
        include_str!("mod.rs"),
        include_str!("tools.rs"),
        include_str!("session.rs"),
        include_str!("privacy.rs"),
        include_str!("compute.rs"),
        include_str!("edit.rs"),
    ] {
        let code = src.split("#[cfg(test)]").next().unwrap();
        for word in ["std::net", "TcpStream", "TcpListener", "UdpSocket"] {
            assert!(!code.contains(word), "{word}");
        }
    }
}

/// #263/AK5: the switch of the package: --read-only, --read-only=true and --read-only=false; nothing else.
#[test]
fn issue_263_ak5_read_only_flag() {
    assert_eq!(read_only_flag("--read-only"), Some(true));
    assert_eq!(read_only_flag("--read-only=true"), Some(true));
    assert_eq!(read_only_flag("--read-only=false"), Some(false));
    assert_eq!(read_only_flag("--read-only=yes"), None);
    assert_eq!(read_only_flag("--names"), None);
}

/// #263/AK2: --allow-dir is compared canonically: `..` resolved, `~/` is the home folder, a missing folder or a
/// file is refused.
#[test]
fn issue_263_ak2_released_folder_canonical() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("A");
    std::fs::create_dir(&a).unwrap();
    std::fs::write(tmp.path().join("f.txt"), "").unwrap();
    let canonical = std::fs::canonicalize(&a).unwrap();
    assert_eq!(
        released_folder(a.join("..").join("A").to_str().unwrap()),
        Ok(canonical.clone())
    );
    assert!(released_folder(tmp.path().join("none").to_str().unwrap())
        .unwrap_err()
        .ends_with("was not found"));
    assert!(released_folder(tmp.path().join("f.txt").to_str().unwrap())
        .unwrap_err()
        .ends_with("is not a folder"));
    // #345/AK2: a placeholder not replaced is never a folder, even if one of that name exists
    let placeholder = tmp.path().join("${DOCUMENTS}");
    std::fs::create_dir(&placeholder).unwrap();
    assert!(released_folder(placeholder.to_str().unwrap())
        .unwrap_err()
        .ends_with("placeholder that was not replaced"));
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    if let Some(home) = home.and_then(|h| std::fs::canonicalize(h).ok()) {
        assert_eq!(released_folder("~"), Ok(home.clone()));
        if let Ok(entry) = std::fs::read_dir(&home)
            .unwrap()
            .flatten()
            .find(|e| e.path().is_dir())
            .ok_or(())
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert_eq!(
                released_folder(&format!("~/{name}")),
                std::fs::canonicalize(entry.path()).map_err(|e| e.to_string())
            );
        }
    }
}
