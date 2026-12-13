//! #441: A reader that closes the output early (`vivaplan schema | head -1`) ends the command line quietly.

// #116: memory limit per test process (engine::test_alloc).
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The command line with a home folder without the data folder of the app (#206).
fn bin() -> Command {
    let home = root().join("target/vivaplan-cli-no-home");
    let mut c = Command::new(env!("CARGO_BIN_EXE_vivaplan"));
    c.env("HOME", &home)
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .env_remove("XDG_DATA_HOME")
        .current_dir(root());
    c
}

/// #441/AK1, AK4: `schema` (far more than a pipe buffer); the reader reads one line and closes: no panic, no message
/// on stderr, exit code 0.
#[test]
fn issue_441_ak1_ak4_closed_output_ends_quietly_with_exit_code_0() {
    let full = bin().arg("schema").output().unwrap();
    assert!(full.status.success());
    assert!(
        full.stdout.len() > 65_536,
        "the output must exceed the pipe buffer: {} bytes",
        full.stdout.len()
    );
    let mut child = bin()
        .arg("schema")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    assert!(!line.is_empty());
    drop(out);
    let mut err = String::new();
    child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    let status = child.wait().unwrap();
    assert!(err.is_empty(), "no message on stderr: {err}");
    assert_eq!(status.code(), Some(0), "{status}");
}

/// #441/AK2: another write error on the standard output (device full) still reports and fails.
#[cfg(target_os = "linux")]
#[test]
fn issue_441_ak2_device_full_reports_an_error() {
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
    let o = bin().arg("schema").stdout(full).output().unwrap();
    assert!(!o.status.success(), "{}", o.status);
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("failed printing to stdout"), "{err}");
}

/// #441/AK3: `vivaplan mcp` over stdio is unchanged: when the client closes, the server ends without an error and
/// without a message.
#[test]
fn issue_441_ak3_mcp_ends_when_the_client_closes() {
    let mut child = bin()
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(
        input,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"test","version":"1"}}}}}}"#
    )
    .unwrap();
    input.flush().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    assert!(line.contains(r#""id":1"#), "{line}");
    drop(input);
    drop(out);
    let mut err = String::new();
    child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
    let status = child.wait().unwrap();
    assert!(status.success(), "{status}");
    assert!(!err.contains("panicked"), "{err}");
}
