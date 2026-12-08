//! #383: contract between the one-click package for Claude Desktop (`.mcpb`) and `vivaplan mcp`. The arguments of every
//! recorded contract number (`tools/mcpb-contract/<n>.json`) from the smallest accepted one must be read without error
//! and work the same: plan folder, «read only», beta token.

// #116: memory limit per test process (engine::test_alloc).
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

const OUTDATED_PACKAGE: &str = "VivaPlan extension for Claude Desktop outdated";
const OUTDATED_APP: &str = "VivaPlan app outdated";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Data folder of the app below the home folder `home` (as in tests/mcp.rs).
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

/// The recorded contracts, ordered by number.
fn contracts() -> Vec<Value> {
    let mut all: Vec<Value> = std::fs::read_dir(root().join("tools/mcpb-contract"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap())
        .collect();
    all.sort_by_key(|c| c["mcpb_api"].as_u64().unwrap());
    assert!(!all.is_empty());
    all
}

/// The arguments of a contract for `vivaplan mcp` as Claude Desktop passes them: placeholders replaced, a switch as
/// true or false, the version of the package for `{version}`.
fn contract_args(contract: &Value, values: &Value) -> Vec<String> {
    contract["args"]
        .as_array()
        .unwrap()
        .iter()
        .skip(1) // "mcp"
        .map(|a| {
            let mut a = a.as_str().unwrap().replace("{version}", "9.9.9");
            for (key, v) in values.as_object().unwrap() {
                let v = match v {
                    Value::Bool(b) => b.to_string(),
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                a = a.replace(&format!("${{user_config.{key}}}"), &v);
            }
            a
        })
        .collect()
}

/// Starts `vivaplan mcp args` with home folder `home`, signs on and sends the tool calls; the answers in order
/// (initialize first), and the tool list.
fn talk(home: &Path, args: &[String], calls: &[(&str, Value)]) -> (Value, Vec<String>, Vec<(String, bool)>) {
    let mut lines = vec![
        json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-06-18",
            "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
    ];
    for (i, (name, a)) in calls.iter().enumerate() {
        lines.push(json!({ "jsonrpc": "2.0", "id": i + 2, "method": "tools/call",
            "params": { "name": name, "arguments": a } }));
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_vivaplan"))
        .arg("mcp")
        .args(args)
        .env(engine::beta::TEST_KEY_VAR, "1")
        .env("HOME", home)
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .env("USERPROFILE", home)
        .env_remove("XDG_DATA_HOME")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for l in &lines {
        writeln!(input, "{l}").unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    let answers: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let by_id = |id: usize| {
        answers
            .iter()
            .find(|a| a["id"] == id)
            .unwrap_or_else(|| panic!("no answer {id}: {args:?}"))
    };
    let tools = by_id(1)["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    let results = (0..calls.len())
        .map(|i| {
            let r = &by_id(i + 2)["result"];
            (
                r["content"][0]["text"].as_str().unwrap().to_string(),
                r["isError"] == true,
            )
        })
        .collect();
    (by_id(0)["result"].clone(), tools, results)
}

fn test_token() -> String {
    engine::beta::issue(&engine::beta::TEST_SEED, "T001", "AB", "2099-12-31").unwrap()
}

/// What the arguments of one contract do; `false` if the server refuses the number as outdated.
fn check_contract(contract: &Value) -> bool {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let (plans, other) = (home.join("plans"), home.join("other"));
    for d in [&plans, &other, &app_data_in(home)] {
        std::fs::create_dir_all(d).unwrap();
    }
    let values = |read_only: bool, token: String| {
        json!({ "plan_folder": plans.to_str().unwrap(), "read_only": read_only, "beta_token": token,
            "app_folder": "" })
    };
    let saved = plans.join("check.vplan");
    let outside = other.join("outside.vplan");
    let args = contract_args(contract, &values(false, test_token()));
    let (_, tools, r) = talk(
        home,
        &args,
        &[
            ("plan_open", json!({ "example": true })),
            ("plan_save", json!({ "plan": "p1", "path": saved.to_str().unwrap() })),
            ("plan_save", json!({ "plan": "p1", "path": outside.to_str().unwrap() })),
        ],
    );
    if r[0].1 && r[0].0.contains(OUTDATED_PACKAGE) {
        return false;
    }
    assert!(tools.contains(&"plan_save".to_string()), "{args:?}");
    assert!(!r[0].1 && !r[1].1, "{args:?}: {r:?}");
    assert!(saved.is_file(), "plan folder applies: {args:?}");
    assert!(r[2].1 && !outside.exists(), "outside the plan folder: {args:?}: {r:?}");
    let data = app_data_in(home);
    // #425: the token activates only in a build with the feature `beta-token`; without it the field is ignored.
    assert_eq!(
        data.join(engine::beta::ACTIVATION_FILE).is_file(),
        engine::beta::required(),
        "token activates: {args:?}"
    );
    let record: Value = serde_json::from_str(&std::fs::read_to_string(data.join("mcpb.json")).unwrap()).unwrap();
    assert_eq!(record["mcpbApi"], contract["mcpb_api"]);
    assert_eq!(record["version"], "9.9.9");
    let (_, tools, _) = talk(home, &contract_args(contract, &values(true, String::new())), &[]);
    assert!(!tools.contains(&"plan_save".to_string()), "read only: {args:?}");
    true
}

/// #383/AK9: the arguments of every recorded contract number from the smallest accepted one are read without error
/// and do the same (plan folder, «read only», token). If an argument is renamed or removed this fails: either accept
/// the old argument further (the rule) or raise the smallest accepted number on purpose (docs/ENTWICKLUNG.md).
// slow: starts the program over stdio several times
#[test]
fn issue_383_ak9_every_accepted_contract_works() {
    let all = contracts();
    let accepted: Vec<bool> = all.iter().map(check_contract).collect();
    let first = accepted
        .iter()
        .position(|a| *a)
        .expect("the newest contract must be accepted");
    assert!(
        accepted[first..].iter().all(|a| *a),
        "only numbers below the smallest accepted one may be refused: {accepted:?}"
    );
}

/// #383/AK3: an outdated package or an outdated app: sign-on and tool list go on, every tool call names what to
/// update; the contract is checked before the activation and recorded (AK6).
// slow: starts the program over stdio
#[test]
fn issue_383_ak3_outdated_package_or_app() {
    let newest = contracts().last().unwrap()["mcpb_api"].as_u64().unwrap();
    for (api, want) in [(0, OUTDATED_PACKAGE), (newest + 1, OUTDATED_APP)] {
        let tmp = tempfile::tempdir().unwrap();
        let data = app_data_in(tmp.path());
        std::fs::create_dir_all(&data).unwrap();
        let args = [format!("--mcpb-api={api}"), "--mcpb-version=1.0.0".into()];
        let (info, tools, r) = talk(
            tmp.path(),
            &args,
            &[("describe", json!({})), ("plan_open", json!({ "example": true }))],
        );
        assert_eq!(info["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(!tools.is_empty());
        for (text, error) in &r {
            assert!(*error && text.starts_with(want), "{api}: {text}");
        }
        let record: Value = serde_json::from_str(&std::fs::read_to_string(data.join("mcpb.json")).unwrap()).unwrap();
        assert_eq!(record["mcpbApi"], api);
        assert_eq!(record["version"], "1.0.0");
    }
}

/// #383/AK6: without a contract number (package before #383, start by hand) nothing is written; an unreadable number
/// ends the start.
#[test]
fn issue_383_ak6_nothing_written_without_number() {
    let tmp = tempfile::tempdir().unwrap();
    let data = app_data_in(tmp.path());
    std::fs::create_dir_all(&data).unwrap();
    talk(tmp.path(), &["--read-only=false".into()], &[]);
    assert!(!data.join("mcpb.json").exists());
    let out = Command::new(env!("CARGO_BIN_EXE_vivaplan"))
        .args(["mcp", "--mcpb-api=one"])
        .env("HOME", tmp.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--mcpb-api=one"));
}
