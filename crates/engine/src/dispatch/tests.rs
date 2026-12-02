use super::*;

fn lib() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// #162/AK1: The answer is the serialized result of the command, not empty. The contract test (#142) compares
/// desktop app and development server; if both returned `null`, it would not notice there.
#[test]
fn issue_162_ak1_answer_is_the_serialized_result() {
    let plan: Value = serde_json::from_str(include_str!("../../assets/example.vplan")).unwrap();
    let args = json!({ "plan": plan });
    let issues = call("validate", &args, &lib(), Path::new("/")).unwrap();
    assert_eq!(issues, serde_json::to_value(crate::api::validate(&plan)).unwrap());
    assert!(issues.is_array());
    let params = call("opt_params", &args, &lib(), Path::new("/")).unwrap();
    assert!(params.as_array().is_some_and(|p| !p.is_empty()), "{params}");
}

/// #142/AK3: The list `COMMANDS` matches exactly the branches of `call` and the compute commands of the table.
#[test]
fn issue_142_ak3_commands_match_the_branches_and_the_table() {
    let src = include_str!("../dispatch.rs");
    let body = &src[src.find("Ok(match cmd {").unwrap()..src.find("_ => return Err").unwrap()];
    let mut arms: Vec<&str> = body
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split_once("\" =>").map(|(c, _)| c))
        .collect();
    arms.sort_unstable();
    let mut listed = COMMANDS.to_vec();
    listed.sort_unstable();
    assert_eq!(arms, listed);

    let table: Value = serde_json::from_str(include_str!("../../../app/ipc-commands.json")).unwrap();
    let mut compute: Vec<&str> = table["compute"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["cmd"].as_str().unwrap())
        .collect();
    compute.sort_unstable();
    compute.dedup();
    assert_eq!(compute, listed, "Tabelle crates/app/ipc-commands.json");
    for c in table["desktopOnly"].as_array().unwrap() {
        let c = c.as_str().unwrap();
        assert!(!COMMANDS.contains(&c), "{c}");
        assert!(call(c, &json!({}), &lib(), Path::new("/"))
            .unwrap_err()
            .contains("only available in the desktop app"));
    }
}

/// #142: Every command is reachable (no message «nur in der Desktop-App»); missing arguments are errors.
#[test]
fn every_command_is_answered() {
    for c in COMMANDS {
        if let Err(e) = call(c, &json!({ "plan": {}, "path": "x/p.vplan" }), &lib(), Path::new("/")) {
            assert!(!e.contains("only available in the desktop app"), "{c}: {e}");
        }
    }
    assert_eq!(
        call("series_info", &json!({}), &lib(), Path::new("/")).unwrap_err(),
        "Path missing"
    );
    assert!(call("rerun_paths", &json!({ "picks": "x" }), &lib(), Path::new("/")).is_err());
    assert_eq!(
        call("cancel_job", &json!({ "jobId": 7 }), &lib(), Path::new("/")).unwrap(),
        Value::Null
    );
    assert_eq!(
        call("app_info", &json!({}), &lib(), Path::new("/")).unwrap()["buildEpoch"],
        Value::Null
    );
}

/// #213/AK2: the dev server reports `cliPath` as an explicit null; the key must exist because the contract test
/// compares the field names of app and dispatch (indexing a missing key would also yield null).
#[test]
fn issue_213_ak2_app_info_has_cli_path_key_with_null() {
    let info = call("app_info", &json!({}), &lib(), Path::new("/")).unwrap();
    assert_eq!(info.as_object().unwrap().get("cliPath"), Some(&Value::Null));
}

/// #263/AK4: the dev server has no plan folder; `planDir` must exist as an explicit null (the desktop app fills it).
#[test]
fn issue_263_ak4_dev_server_reports_plan_dir_as_null() {
    let info = call("app_info", &json!({}), &lib(), Path::new("/")).unwrap();
    assert_eq!(info.as_object().unwrap().get("planDir"), Some(&Value::Null));
}

/// #279/AK5, AK6: `series_info` takes the first year of the inflation (`inflationFrom`, from the settings), without
/// it 1950; the suggestion names the years of the inflation.
#[test]
fn issue_279_ak5_series_info_takes_the_first_year() {
    let years = |args: Value| {
        let j = call("series_info", &args, &lib(), Path::new("/")).unwrap()["parametric"]["joint"].clone();
        (j["inflationFirst"].as_i64(), j["inflationLast"].as_i64())
    };
    let path = "library:Welt (JST).csv";
    assert_eq!(years(json!({ "path": path })), (Some(1950), Some(2020)));
    assert_eq!(
        years(json!({ "path": path, "inflationFrom": 1970 })),
        (Some(1970), Some(2020))
    );
    assert_eq!(
        years(json!({ "path": path, "inflationFrom": 1800 })),
        (Some(1900), Some(2020))
    );
    assert_eq!(years(json!({ "path": path, "inflationFrom": 2015 })), (None, None));
}

/// #142: `series_info` reads a relative path in the folder of the project file (`planPath`), without a project file in
/// the fallback folder; the plan's `path` does not count here.
// slow: copies and reads a whole return series
#[test]
fn series_info_is_relative_to_the_plan_file() {
    let _tmp_d = tempfile::Builder::new().prefix("vivaplan-").tempdir().unwrap();
    let d = _tmp_d.path().to_path_buf();
    std::fs::create_dir_all(d.join("plan")).unwrap();
    std::fs::copy(lib().join("Shiller CHF.csv"), d.join("plan/s.csv")).unwrap();
    let plan_path = d.join("plan/p.vplan").to_string_lossy().into_owned();
    let ok = call(
        "series_info",
        &json!({ "path": "s.csv", "planPath": plan_path }),
        &lib(),
        Path::new("/"),
    );
    assert!(ok.is_ok(), "{ok:?}");
    let fb = call(
        "series_info",
        &json!({ "path": "s.csv", "planPath": null }),
        &lib(),
        &d.join("plan"),
    );
    assert!(fb.is_ok(), "{fb:?}");
    // Without a project file the fallback folder applies; the file does not exist there
    assert!(call(
        "series_info",
        &json!({ "path": "s.csv", "planPath": null }),
        &lib(),
        Path::new("/")
    )
    .is_err());
    let _ = std::fs::remove_dir_all(&d);
}

/// #142: Id and folder from the arguments.
#[test]
fn arguments_are_read_like_the_user_interface_sends_them() {
    assert_eq!(job_id(&json!({ "jobId": 42 })), Some(42));
    assert_eq!(job_id(&json!({ "job_id": 42 })), None);
    assert_eq!(
        dir_of(&json!({ "path": "/a/b.vplan" }), "path", Path::new("/x")),
        PathBuf::from("/a")
    );
    assert_eq!(
        dir_of(&json!({ "path": null }), "path", Path::new("/x")),
        PathBuf::from("/x")
    );
}

/// #269/AK1: `blank_plan` starts in `start`; without it in the current month; an invalid month is an error.
#[test]
fn issue_269_ak1_blank_plan_start_month() {
    let call = |args: Value| call("blank_plan", &args, &lib(), Path::new("/"));
    let p = call(json!({ "start": "2031-07" })).unwrap();
    assert_eq!(p, api::blank_plan("2031-07".parse().unwrap()));
    let now = call(json!({})).unwrap();
    assert_eq!(now["milestones"][0]["date"], api::current_month().iso());
    assert!(call(json!({ "start": "2031-13" })).unwrap_err().contains("2031-13"));
}
