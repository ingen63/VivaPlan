//! #383: the starter as Claude Desktop runs it: as a process with the arguments of the package, messages over the
//! standard input and output.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

/// Runs the starter with `args`, the search `places` and `input`; standard output and error.
fn run(args: &[&str], places: &str, input: &str) -> (String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vivaplan-mcpb"))
        .args(args)
        .env("VIVAPLAN_MCPB_SEARCH", places)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into(),
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

const CALLS: &str =
    "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\"}}\n\
{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n\
{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n\
{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"plan_open\",\"arguments\":{}}}\n";

/// The text of the tool call (id 3) after a sign-on.
fn refusal(stdout: &str) -> String {
    let answers: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(answers.len(), 3, "{stdout}");
    assert_eq!(answers[0]["result"]["serverInfo"]["name"], "vivaplan");
    assert!(!answers[1]["result"]["tools"].as_array().unwrap().is_empty());
    assert_eq!(answers[2]["result"]["isError"], true);
    answers[2]["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

/// A fake `vivaplan` in `<dir>/VivaPlan.app` that prints its arguments and then its input.
#[cfg(unix)]
fn fake_app(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let macos = dir.join("VivaPlan.app/Contents/MacOS");
    std::fs::create_dir_all(&macos).unwrap();
    let program = macos.join("vivaplan");
    std::fs::write(&program, "#!/bin/sh\necho \"args: $*\"\ncat\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// #383/AK1: the starter runs the `vivaplan` of the app with every argument but its own; input and output go through.
#[cfg(unix)]
#[test]
fn issue_383_ak1_starts_the_app_with_the_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    fake_app(tmp.path());
    let bundle = tmp.path().join("VivaPlan.app");
    let args = ["--app-dir=", "mcp", "--allow-dir", "/p q", "--mcpb-api=1"];
    let (out, err) = run(&args, bundle.to_str().unwrap(), "line 1\nline 2\n");
    assert_eq!(out, "args: mcp --allow-dir /p q --mcpb-api=1\nline 1\nline 2\n");
    assert!(
        err.contains("vivaplan-mcpb: starting ") && err.contains("VivaPlan.app/Contents/MacOS/vivaplan"),
        "{err}"
    );
    // AK5: the given folder goes before the search.
    let (out, _) = run(
        &[&format!("--app-dir={}", tmp.path().display()), "mcp"],
        "/nowhere/V.app",
        "",
    );
    assert_eq!(out, "args: mcp\n");
}

/// #383/AK4: without an app the starter answers as server and names both ways in every tool call.
#[test]
fn issue_383_ak4_no_app() {
    let (out, err) = run(&["--app-dir=${user_config.app_folder}", "mcp"], "", CALLS);
    let text = refusal(&out);
    assert!(
        text.starts_with("VivaPlan app not found. Either install it: https://"),
        "{text}"
    );
    assert!(text.contains("«VivaPlan app folder»"), "{text}");
    assert!(err.contains("VivaPlan app not found"), "{err}");
}

/// #383/AK5: a given folder without an app is named; the search does not stand in.
#[test]
fn issue_383_ak5_wrong_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_str().unwrap();
    let (out, _) = run(&[&format!("--app-dir={dir}"), "mcp"], "", CALLS);
    assert!(refusal(&out).starts_with(&format!("No VivaPlan app in the given folder: {dir}")));
}
