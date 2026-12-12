use super::*;
use serde_json::{json, Value};

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// #383/AK5: the field «VivaPlan app folder» is taken out; empty or an unreplaced placeholder counts as not given.
#[test]
fn issue_383_ak5_app_folder_is_taken_out() {
    let (given, rest) = split_args(&strings(&["--app-dir=/x/y", "mcp", "--read-only=false"]));
    assert_eq!(given.as_deref(), Some("/x/y"));
    assert_eq!(rest, strings(&["mcp", "--read-only=false"]));
    for empty in ["--app-dir=", "--app-dir= ", "--app-dir=${user_config.app_folder}"] {
        let (given, rest) = split_args(&strings(&[empty, "mcp"]));
        assert_eq!(given, None, "{empty}");
        assert_eq!(rest, strings(&["mcp"]));
    }
}

/// #383/AK1: order of the search: /Applications, then ~/Applications; the variable of the checks replaces it.
#[test]
fn issue_383_ak1_search_places() {
    assert_eq!(
        search_places(None, Some(PathBuf::from("/Users/a"))),
        vec![
            PathBuf::from("/Applications/VivaPlan.app"),
            PathBuf::from("/Users/a/Applications/VivaPlan.app")
        ]
    );
    assert_eq!(
        search_places(None, None),
        vec![PathBuf::from("/Applications/VivaPlan.app")]
    );
    assert_eq!(search_places(Some(String::new()), None), Vec::<PathBuf>::new());
    // Separated like `PATH` («:», on Windows «;», #321).
    let list = std::env::join_paths(["/a/V.app", "/b/V.app"]).unwrap();
    assert_eq!(
        search_places(Some(list.into_string().unwrap()), None),
        vec![PathBuf::from("/a/V.app"), PathBuf::from("/b/V.app")]
    );
}

/// #321/AK1: on Windows the installation for the user, then for all users; the variable of the checks replaces it and
/// is separated like `PATH`.
#[test]
fn issue_321_ak1_windows_places() {
    assert_eq!(
        windows_places(None, Some(PathBuf::from("/Local")), Some(PathBuf::from("/Programs"))),
        vec![PathBuf::from("/Local/VivaPlan"), PathBuf::from("/Programs/VivaPlan")]
    );
    assert_eq!(
        windows_places(None, None, Some(PathBuf::from("/Programs"))),
        vec![PathBuf::from("/Programs/VivaPlan")]
    );
    assert_eq!(
        windows_places(Some(String::new()), Some(PathBuf::from("/Local")), None),
        Vec::<PathBuf>::new()
    );
    let list = std::env::join_paths(["/a/VivaPlan", "/b/VivaPlan"]).unwrap();
    assert_eq!(
        windows_places(Some(list.into_string().unwrap()), None, None),
        vec![PathBuf::from("/a/VivaPlan"), PathBuf::from("/b/VivaPlan")]
    );
}

/// A fake app bundle `<dir>/VivaPlan.app` with an executable `vivaplan`; its program.
fn fake_app(dir: &Path) -> PathBuf {
    let macos = dir.join("VivaPlan.app/Contents/MacOS");
    std::fs::create_dir_all(&macos).unwrap();
    let program = macos.join("vivaplan");
    std::fs::write(&program, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    program
}

/// A place of the search with the app in it, and its program: the bundle on macOS, on Windows the installation folder
/// with `vivaplan.exe` (#321).
fn fake_place(dir: &Path) -> (PathBuf, PathBuf) {
    if cfg!(windows) {
        let place = dir.join("VivaPlan");
        std::fs::create_dir_all(&place).unwrap();
        let program = place.join(APP_PROGRAM);
        std::fs::write(&program, "").unwrap();
        (place, program)
    } else {
        (dir.join("VivaPlan.app"), fake_app(dir))
    }
}

/// #383/AK1, AK4, AK5: the given folder first (bundle, folder with the bundle, folder with `vivaplan`), without falling
/// back on the search; then the places in order; otherwise the text that the app is missing.
#[test]
fn issue_383_ak1_ak4_ak5_locate() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b, empty) = (tmp.path().join("a"), tmp.path().join("b"), tmp.path().join("empty"));
    std::fs::create_dir(&empty).unwrap();
    let in_b = fake_app(&b);
    let (place_a, run_a) = fake_place(&a);
    let (place_b, run_b) = fake_place(&b);
    let places = [empty.join("VivaPlan.app"), place_a, place_b.clone()];
    assert_eq!(locate(None, &places), Ok(run_a.clone()));
    assert_eq!(locate(Some(b.to_str().unwrap()), &places), Ok(in_b.clone()));
    let bundle = b.join("VivaPlan.app");
    assert_eq!(locate(Some(bundle.to_str().unwrap()), &places), Ok(in_b.clone()));
    // A folder with the program itself: `Contents/MacOS`, on Windows the installation folder with `vivaplan.exe` (#321).
    let (folder, program) = if cfg!(windows) {
        (place_b, run_b)
    } else {
        (in_b.parent().unwrap().to_path_buf(), in_b.clone())
    };
    assert_eq!(locate(Some(folder.to_str().unwrap()), &[]), Ok(program));
    let wrong = locate(Some(empty.to_str().unwrap()), &places).unwrap_err();
    assert_eq!(wrong, wrong_folder(empty.to_str().unwrap()));
    assert!(wrong.starts_with(&format!("No VivaPlan app in the given folder: {}", empty.display())));
    assert_eq!(locate(None, &places[..1]), Err(not_found()));
    assert!(not_found().contains(RELEASES) && not_found().contains("«VivaPlan app folder»"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&run_a, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(locate(None, &places[..2]), Err(not_found()), "not executable");
    }
}

fn ask(line: Value) -> Value {
    let answer = serve::handle(&line.to_string(), "the text", &[json!({ "name": "describe" })]).unwrap();
    serde_json::from_str(&answer).unwrap()
}

/// #383/AK4: without an app the starter signs on, lists the tools and answers every tool call with the text.
#[test]
fn issue_383_ak4_answers_as_mcp_server() {
    let init = ask(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {} } }));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "vivaplan");
    assert_eq!(init["result"]["instructions"], "the text");
    let other =
        ask(json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "1999" } }));
    assert_eq!(other["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(
        ask(json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }))["result"],
        json!({})
    );
    let list = ask(json!({ "jsonrpc": "2.0", "id": "x", "method": "tools/list" }));
    assert_eq!(list["id"], "x");
    assert_eq!(list["result"]["tools"][0]["name"], "describe");
    let call = ask(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "plan_open" } }));
    assert_eq!(call["result"]["isError"], true);
    assert_eq!(call["result"]["content"][0]["text"], "the text");
    let unknown = ask(json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/list" }));
    assert_eq!(unknown["error"]["code"], -32601);
    assert_eq!(serve::handle("{", "t", &[]).map(|a| a.contains("-32700")), Some(true));
    assert_eq!(
        serve::handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, "t", &[]),
        None
    );
    assert_eq!(serve::handle("  \n", "t", &[]), None);
}

/// #383/AK4: the tools of the package come from its manifest; without one `describe`.
#[test]
fn issue_383_ak4_tools_of_the_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let starter = tmp.path().join("server").join("vivaplan-mcpb");
    std::fs::create_dir(tmp.path().join("server")).unwrap();
    assert_eq!(serve::package_tools(Some(&starter))[0]["name"], "describe");
    assert_eq!(serve::package_tools(None).len(), 1);
    let manifest = json!({ "tools": [{ "name": "plan_open", "description": "Opens." }, { "name": "describe" }, {}] });
    std::fs::write(tmp.path().join("manifest.json"), manifest.to_string()).unwrap();
    let tools = serve::package_tools(Some(&starter));
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["plan_open", "describe"]);
    assert_eq!(tools[0]["description"], "Opens.");
    assert_eq!(tools[0]["inputSchema"]["type"], "object");
}

/// #383/AK4: the server answers line by line until the input ends.
#[test]
fn issue_383_ak4_serve_until_the_end_of_the_input() {
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"method\":\"n\"}\n\
                 {\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\"}";
    let mut out = Vec::new();
    serve::serve(input.as_bytes(), &mut out, "t", &[]);
    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1]["result"]["content"][0]["text"], "t");
}

/// #383/AK1: the starter opens no network connection: no network module of the standard library in its sources (the
/// dependencies are checked by tools/check-network-free.sh).
#[test]
fn issue_383_ak1_no_network_in_the_starter() {
    for file in ["main.rs", "serve.rs"] {
        let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
        for word in ["std::net", "TcpStream", "UdpSocket", "TcpListener"] {
            assert!(!src.contains(word), "{file}: {word}");
        }
    }
}
