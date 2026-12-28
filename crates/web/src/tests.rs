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

/// Data library of the native engine for one test.
struct Folder(std::path::PathBuf);
impl Folder {
    fn new() -> Folder {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("vivaplan-web-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Invented monthly returns from 1950 to 2020.
fn invented_csv() -> String {
    let wave = |m: i32, period: f64| (f64::from(m) * std::f64::consts::TAU / period).sin();
    let rows = (0..71 * 12).map(|m| {
        let (stocks, bonds) = (0.006 + 0.03 * wave(m, 41.0), 0.002 + 0.008 * wave(m, 67.0));
        format!("{}-{:02},{stocks:.6},{bonds:.6},0.012\n", 1950 + m / 12, m % 12 + 1)
    });
    format!(
        "# Titel: Erfundene Reihe\nDate,Stocks,Bonds,Inflation\n{}",
        rows.collect::<String>()
    )
}

/// Example plan with the series `reference` in place of the investment strategy.
fn plan_with(reference: &str, source: &str) -> Value {
    let mut plan = engine::api::example_plan();
    let returns = plan["returns"].as_object_mut().unwrap();
    returns.remove("strategy");
    returns.insert("series".into(), json!(reference));
    returns.insert("source".into(), json!(source));
    returns.insert("startDate".into(), json!("1955-01"));
    for model in ["bootstrap", "parametric"] {
        plan["returns"][model]["paths"] = json!(60);
    }
    plan["scenarios"]["sweeps"] = json!([]);
    plan
}

fn without_time(mut v: Value) -> Value {
    v.as_object_mut().unwrap().remove("elapsedMs");
    v
}

/// #503/AK1: A series of the user's own gives the numbers of the native engine with the same file in its data library,
/// undivided and in parts, for every source of the returns.
#[test]
fn issue_503_ak1_own_series_computes_like_the_file_in_the_library() {
    let folder = Folder::new();
    std::fs::write(folder.0.join("Meine Reihe.csv"), invented_csv()).unwrap();
    let native = |cmd: &str, args: &Value| {
        // as text and back like the request and the answer of the module: this may change the last digit of a number
        let through_text = |v: &Value| serde_json::from_str::<Value>(&v.to_string()).unwrap();
        let out = engine::dispatch::call(cmd, &through_text(args), &folder.0, Path::new("/")).unwrap();
        without_time(through_text(&out))
    };
    let reference = "library:Meine Reihe.csv";
    let own = json!({ reference: invented_csv() });
    for source in ["historical", "rolling", "bootstrap", "parametric"] {
        let args = json!({ "plan": plan_with(reference, source), "path": null });
        let request = json!({ "cmd": "run_simulation", "args": args, "series": own }).to_string();
        let expected = native("run_simulation", &args);
        assert!(expected["error"].is_null(), "{source}: {}", expected["error"]);
        assert!(without_time(ask(&request)["ok"].clone()) == expected, "{source}");

        let request = request.as_bytes();
        let parts: Vec<Vec<u8>> = (0..3).map(|i| part(request, i, 3)).collect();
        assert!(parts.iter().all(|p| p[0] == 1), "{source}");
        let bodies: Vec<&[u8]> = parts.iter().map(|p| &p[1..]).collect();
        let merged: Value = serde_json::from_slice(&merge(request, &bodies)).unwrap();
        assert!(without_time(merged["ok"].clone()) == expected, "{source} in parts");
    }
    let args = json!({ "path": reference, "planPath": null });
    let info = ask(&json!({ "cmd": "series_info", "args": args, "series": own }).to_string());
    assert_eq!(info["ok"]["name"], "Meine Reihe");
    assert_eq!(without_time(info["ok"].clone()), native("series_info", &args));
}

/// #503/AK2: Paths of the desktop app find the text of the request; without it the message names the file and nothing is
/// computed. The next request does not know the series of the one before.
#[test]
fn issue_503_ak2_missing_series_is_named_and_never_replaced() {
    for reference in [
        "library:Meine Reihe.csv",
        r"C:\Users\Erika\Reihen\Meine Reihe.csv",
        "/Users/erika/Reihen/Meine Reihe.csv",
    ] {
        let run = |series: Value| {
            let args = json!({ "plan": plan_with(reference, "bootstrap"), "path": null });
            ask(&json!({ "cmd": "run_simulation", "args": args, "series": series }).to_string())["ok"].clone()
        };
        assert!(
            run(json!({ reference: invented_csv() }))["batch"].is_object(),
            "{reference}"
        );
        let missing = run(json!({ reference: null }));
        assert_eq!(missing["error"]["code"], "library_unknown", "{reference}");
        assert_eq!(missing["error"]["params"]["file"], "Meine Reihe.csv");
        assert!(missing["batch"].is_null() && missing["single"].is_null());
        assert!(!run(Value::Null)["error"].is_null());
    }
    // A bundled series stays the bundled one, whatever comes with the request.
    let info = |series: Value| {
        let args = json!({ "path": "library:Shiller CHF.csv", "planPath": null });
        ask(&json!({ "cmd": "series_info", "args": args, "series": series }).to_string())["ok"].clone()
    };
    assert_eq!(
        info(json!({ "library:Shiller CHF.csv": invented_csv() })),
        info(Value::Null)
    );
}

/// #503/AK2: Opening a plan leaves its own series as it is; bundled ones become the investment strategy as before.
#[test]
fn issue_503_ak2_opening_keeps_the_reference() {
    let upgrade = |series: &str| {
        let args = json!({ "plan": plan_with(series, "bootstrap") });
        ask(&json!({ "cmd": "upgrade_plan", "args": args }).to_string())["ok"].clone()
    };
    for reference in ["library:Eigene.csv", r"C:\Reihen\Eigene.csv", "/Users/erika/Eigene.csv"] {
        let out = upgrade(reference);
        assert_eq!(out["plan"]["returns"]["series"], reference);
        assert!(out["plan"]["returns"].get("strategy").is_none());
        assert!(!out["notes"].to_string().contains("note_own_series"));
    }
    let bundled = upgrade("library:Shiller CHF.csv");
    assert!(bundled["plan"]["returns"].get("series").is_none());
    assert_eq!(
        bundled["plan"]["returns"]["strategy"],
        json!({ "stocks": "sp500", "bonds": "usa" })
    );
    // The desktop app replaces it as before.
    let args = json!({ "plan": plan_with("library:Eigene.csv", "bootstrap") });
    let desktop = engine::dispatch::call("upgrade_plan", &args, Path::new("/x"), Path::new("/")).unwrap();
    assert_eq!(desktop["plan"]["returns"]["strategy"]["stocks"], "worldJst");
    assert!(desktop["notes"].to_string().contains("note_own_series"));
}

/// #503/AK3: A faulty file gives the message of the native engine for the same file.
#[test]
fn issue_503_ak3_faulty_files_give_the_native_message() {
    let folder = Folder::new();
    let head = "Date,Stocks,Bonds,Inflation\n";
    for (code, text) in [
        ("series_file_empty", String::new()),
        ("series_column_missing", "Date,Stocks,Inflation\n2000-01,0,0\n".into()),
        ("series_no_data", head.into()),
        ("series_line_problem", format!("{head}2000-01,0,0,0\n2000-03,0,0,0\n")),
        ("series_line_problem", format!("{head}2000-01,0,x,0\n")),
        ("series_line_problem", format!("{head}2000-13,0,0,0\n")),
    ] {
        std::fs::write(folder.0.join("Fehler.v2.csv"), &text).unwrap();
        let args = json!({ "path": "library:Fehler.v2.csv", "planPath": null });
        let native = engine::dispatch::call("series_info", &args, &folder.0, Path::new("/")).unwrap_err();
        let web = ask(
            &json!({ "cmd": "series_info", "args": args, "series": { "library:Fehler.v2.csv": text } }).to_string(),
        );
        assert_eq!(web["error"]["code"], code);
        assert_eq!(web["error"], serde_json::to_value(native).unwrap());
    }
}

/// #503/AK3: The shortest possible series does not crash the module.
#[test]
fn issue_503_ak3_a_single_row_is_read() {
    let args = json!({ "path": "library:Kurz.csv", "planPath": null });
    let series = json!({ "library:Kurz.csv": "Years,Stocks,Bonds,Inflation\n2000,0.1,0,0\n" });
    let v = ask(&json!({ "cmd": "series_info", "args": args, "series": series }).to_string());
    assert_eq!(v["ok"]["entries"], 1, "{v}");
}
