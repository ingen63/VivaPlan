use super::*;

fn server() -> Server {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    let mut settings = serde_json::Map::new();
    settings.insert("language".into(), json!("de"));
    Server::new(Session::new(
        crate::AppData {
            library: Some(lib),
            settings,
        },
        false,
    ))
}

/// `_meta` of a request of the revision 2026-07-28 with the capabilities `capabilities`.
fn meta(capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": capabilities,
        "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
    })
}

fn ask(s: &mut Server, method: &str, mut params: Value) -> Value {
    if params.get("_meta").is_none() {
        params["_meta"] = meta(json!({}));
    }
    let msg = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    serde_json::from_str(&s.handle(&msg.to_string()).expect("answer")).unwrap()
}

fn legacy(s: &mut Server, method: &str, params: Value) -> Value {
    let msg = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    serde_json::from_str(&s.handle(&msg.to_string()).expect("answer")).unwrap()
}

/// The result is complete and may be kept for an hour on this computer.
fn assert_cached(a: &Value) {
    let r = &a["result"];
    assert_eq!(r["resultType"], "complete", "{a}");
    assert_eq!(r["ttlMs"], TTL_MS, "{a}");
    assert_eq!(r["cacheScope"], "private", "{a}");
}

/// #427/AK2, AK3: server/discover without handshake: versions (2026-07-28 first), tools, resources and the skill
/// extension, the server in `_meta`, the instructions.
#[test]
fn issue_427_ak2_ak3_discover() {
    let mut s = server();
    let a = ask(&mut s, "server/discover", json!({}));
    assert_cached(&a);
    let r = &a["result"];
    assert_eq!(r["supportedVersions"][0], "2026-07-28");
    assert!(r["supportedVersions"]
        .as_array()
        .unwrap()
        .contains(&json!("2025-11-25")));
    assert_eq!(r["capabilities"]["tools"], json!({ "listChanged": false }));
    assert_eq!(r["capabilities"]["resources"], json!({}));
    assert_eq!(
        r["capabilities"]["extensions"]["io.modelcontextprotocol/skills"],
        json!({})
    );
    assert_eq!(r["_meta"]["io.modelcontextprotocol/serverInfo"]["name"], "vivaplan");
    assert_eq!(r["instructions"], INSTRUCTIONS);
}

/// #427/AK2: tools/list and tools/call answer as before, with `resultType` (and freshness for the list); ping and
/// initialize do not exist in the new revision.
#[test]
fn issue_427_ak2_tools_with_result_type() {
    let mut s = server();
    let a = ask(&mut s, "tools/list", json!({}));
    assert_cached(&a);
    let old = legacy(&mut s, "tools/list", json!({}));
    assert_eq!(a["result"]["tools"], old["result"]["tools"]);
    let a = ask(
        &mut s,
        "tools/call",
        json!({ "name": "describe", "arguments": { "section": "limits" } }),
    );
    assert_eq!(a["result"]["resultType"], "complete", "{a}");
    assert_eq!(a["result"]["isError"], false, "{a}");
    let before = legacy(
        &mut s,
        "tools/call",
        json!({ "name": "describe", "arguments": { "section": "limits" } }),
    );
    assert_eq!(before["result"].get("resultType"), None, "{before}");
    assert_eq!(a["result"]["content"], before["result"]["content"]);
    let a = ask(&mut s, "tools/call", json!({ "name": "nothing" }));
    assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
    let a = ask(&mut s, "tools/call", json!({ "arguments": {} }));
    assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
    for method in ["ping", "initialize", "logging/setLevel"] {
        let a = ask(&mut s, method, json!({}));
        assert_eq!(a["error"]["code"], METHOD_NOT_FOUND, "{method}: {a}");
    }
    // A tool that asks nothing refuses a state of a question.
    let a = ask(&mut s, "tools/call", json!({ "name": "describe", "requestState": "x" }));
    assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
}

/// #427/AK2: another version gets -32022 with the supported ones, a version that is not text and missing client
/// capabilities -32602.
#[test]
fn issue_427_ak2_version_and_meta_checked() {
    let mut s = server();
    let mut m = meta(json!({}));
    m["io.modelcontextprotocol/protocolVersion"] = json!("1900-01-01");
    let a = ask(&mut s, "server/discover", json!({ "_meta": m }));
    assert_eq!(a["error"]["code"], UNSUPPORTED_VERSION, "{a}");
    assert_eq!(a["error"]["data"]["requested"], "1900-01-01");
    assert_eq!(a["error"]["data"]["supported"], json!(supported()));
    let mut m = meta(json!({}));
    m["io.modelcontextprotocol/protocolVersion"] = json!(20260728);
    let a = ask(&mut s, "server/discover", json!({ "_meta": m }));
    assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
    for caps in [Value::Null, json!("all")] {
        let mut m = meta(json!({}));
        m["io.modelcontextprotocol/clientCapabilities"] = caps;
        let a = ask(&mut s, "tools/list", json!({ "_meta": m }));
        assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
    }
    let mut m = meta(json!({}));
    m.as_object_mut()
        .unwrap()
        .remove("io.modelcontextprotocol/clientCapabilities");
    let a = ask(&mut s, "tools/list", json!({ "_meta": m }));
    assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
}

/// #427/AK3, AK4: the skill and its file in the new revision, each complete with freshness.
#[test]
fn issue_427_ak3_ak4_skill_methods() {
    let mut s = server();
    let a = ask(&mut s, "skills/list", json!({}));
    assert_cached(&a);
    assert_eq!(a["result"]["skills"], json!([skills::entry()]));
    let a = ask(&mut s, "skills/get", json!({ "uri": skills::URI }));
    assert_cached(&a);
    assert_eq!(a["result"]["skill"], skills::entry());
    let a = ask(&mut s, "resources/read", json!({ "uri": skills::URI }));
    assert_cached(&a);
    assert_eq!(a["result"]["contents"][0]["text"], skills::TEXT);
    for method in ["resources/list", "resources/templates/list"] {
        assert_cached(&ask(&mut s, method, json!({})));
    }
}

/// #427/AK7: with an older version the server answers as before: initialize field by field the same, no skill, no
/// resources, no discovery.
#[test]
fn issue_427_ak7_older_versions_unchanged() {
    let mut s = server();
    for version in PROTOCOL_VERSIONS {
        let a = legacy(
            &mut s,
            "initialize",
            json!({ "protocolVersion": version, "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } }),
        );
        let expected = json!({
            "protocolVersion": version,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "vivaplan", "title": "VivaPlan", "version": env!("CARGO_PKG_VERSION") },
            "instructions": INSTRUCTIONS,
        });
        assert_eq!(a["result"], expected);
    }
    assert_eq!(legacy(&mut s, "ping", json!({}))["result"], json!({}));
    for method in [
        "server/discover",
        "skills/list",
        "skills/get",
        "resources/list",
        "resources/read",
        "resources/templates/list",
    ] {
        let a = legacy(&mut s, method, json!({ "uri": skills::URI }));
        assert_eq!(a["error"]["code"], METHOD_NOT_FOUND, "{method}: {a}");
    }
}

/// #427/AK8: unknown URIs give -32602 with the URI in `data` over the protocol too.
#[test]
fn issue_427_ak8_unknown_uris_over_the_protocol() {
    let mut s = server();
    for uri in [
        "skill://vivaplan/../plan.vplan",
        "skill://other/SKILL.md",
        "skill://vivaplan/",
        "file:///etc/hosts",
    ] {
        for method in ["resources/read", "skills/get"] {
            let a = ask(&mut s, method, json!({ "uri": uri }));
            assert_eq!(a["error"]["code"], INVALID_PARAMS, "{a}");
            assert_eq!(a["error"]["data"]["uri"], uri);
            assert!(a["error"]["message"].as_str().unwrap().contains(skills::URI), "{a}");
        }
    }
}

/// #427/AK9: the skill can be read in every state of the session: not activated (#270) and read only.
#[test]
fn issue_427_ak9_skill_readable_when_locked_or_read_only() {
    for (locked, read_only) in [(true, false), (false, true), (true, true)] {
        let mut s = server();
        {
            let mut session = lock(&s.session);
            session.locked = locked.then(|| "Not activated".to_string());
            session.read_only = read_only;
        }
        let a = ask(&mut s, "skills/list", json!({}));
        assert_eq!(a["result"]["skills"][0]["uri"], skills::URI, "{a}");
        let a = ask(&mut s, "resources/read", json!({ "uri": skills::URI }));
        assert_eq!(a["result"]["contents"][0]["text"], skills::TEXT, "{a}");
        if locked {
            let a = ask(&mut s, "tools/call", json!({ "name": "describe" }));
            assert_eq!(a["result"]["isError"], true, "{a}");
            assert_eq!(a["result"]["resultType"], "complete", "{a}");
        }
    }
}

/// #427/AK2: a declared form elicitation can ask the user; URL mode alone or no declaration cannot.
#[test]
fn issue_427_ak2_form_elicitation_declared() {
    assert!(can_ask(&json!({ "elicitation": {} })));
    assert!(can_ask(&json!({ "elicitation": { "form": {} } })));
    assert!(can_ask(&json!({ "elicitation": { "form": {}, "url": {} } })));
    assert!(!can_ask(&json!({ "elicitation": { "url": {} } })));
    assert!(!can_ask(&json!({ "elicitation": true })));
    assert!(!can_ask(&json!({})));
    assert_eq!(Era::Legacy.complete(json!({ "a": 1 })), json!({ "a": 1 }));
    assert_eq!(
        Era::Modern { can_ask: false }.complete(json!({ "a": 1 })),
        json!({ "a": 1, "resultType": "complete" })
    );
}
