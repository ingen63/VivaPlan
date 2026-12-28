use super::*;

fn ask(request: &str) -> Value {
    serde_json::from_slice(&answer(request.as_bytes())).unwrap()
}

/// #496/AK1: The envelope of the module: result under `ok`, errors as a message with code under `error`.
#[test]
fn issue_496_ak1_result_and_errors_in_the_envelope() {
    let v = ask(r#"{ "cmd": "blank_plan", "args": { "start": "2031-07" } }"#);
    assert_eq!(v["ok"]["milestones"][0]["date"], "2031-07");
    assert!(v.get("error").is_none());
    for (request, code) in [
        ("{", "raw_error"),
        ("{}", "command_desktop_only"),
        (r#"{ "cmd": "open_plan" }"#, "command_desktop_only"),
    ] {
        let v = ask(request);
        assert_eq!(v["error"]["code"], code, "{request}: {v}");
        assert!(v["error"]["text"].is_string() && v.get("ok").is_none(), "{v}");
    }
}

/// #496/AK3: The module has no data folder and shows the bundled series.
#[test]
fn issue_496_ak3_library_without_folder() {
    let v = ask(r#"{ "cmd": "library_list" }"#);
    assert_eq!(v["ok"]["dir"], "");
    assert_eq!(
        v["ok"]["entries"].as_array().unwrap().len(),
        engine::library::BUILTIN.len()
    );
}
