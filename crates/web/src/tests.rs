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

/// #497/AK1: The parts of the module merge into the answer of `answer`; an error comes as an answer after a byte 0.
#[test]
fn issue_497_ak1_parts_merge_into_the_answer() {
    let mut plan = engine::api::example_plan();
    plan["returns"]["source"] = json!("parametric");
    let request = json!({ "cmd": "rerun_paths", "args": { "plan": plan, "picks": [[0, 1], [50, 0], [99, 2]] } });
    let request = request.to_string().into_bytes();
    let parts: Vec<Vec<u8>> = (0..2).map(|i| part(&request, i, 2)).collect();
    assert!(parts.iter().all(|p| p[0] == 1));
    let bodies: Vec<&[u8]> = parts.iter().map(|p| &p[1..]).collect();
    let whole = answer(&request);
    assert!(whole.starts_with(br#"{"ok":{"details":[["#));
    assert!(merge(&request, &bodies) == whole);

    let error = |bytes: &[u8]| serde_json::from_slice::<Value>(bytes).unwrap()["error"]["code"].clone();
    assert_eq!(error(&merge(&request, &bodies[..1])), "raw_error");
    for (request, index) in [(&request[..], 2), (b"{", 0), (br#"{ "cmd": "preview" }"#, 0)] {
        let bytes = part(request, index, 2);
        assert_eq!((bytes[0], error(&bytes[1..])), (0, json!("raw_error")));
    }
}
