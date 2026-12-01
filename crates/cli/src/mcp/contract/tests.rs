use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// #383/AK3: the number and the version of the package from the arguments; without a number no package.
#[test]
fn issue_383_ak3_package_from_the_arguments() {
    assert_eq!(package(&args(&["--read-only=false"])), Ok(None));
    assert_eq!(
        package(&args(&["--mcpb-api=1", "--mcpb-version=1.0.0-beta.5"])),
        Ok(Some(Package {
            api: 1,
            version: Some("1.0.0-beta.5".into())
        }))
    );
    let unreplaced = package(&args(&["--mcpb-api= 2 ", "--mcpb-version=${version}"]));
    assert_eq!(unreplaced, Ok(Some(Package { api: 2, version: None })));
    let err = package(&args(&["--mcpb-api=x"])).unwrap_err();
    assert!(err.contains("--mcpb-api=x"), "{err}");
}

/// #383/AK3: every number from the smallest accepted one to the own one is accepted; outside a text naming what to
/// update.
#[test]
fn issue_383_ak3_refusal_outside_the_accepted_numbers() {
    for api in MCPB_API_MIN..=MCPB_API {
        assert_eq!(refusal(api), None, "{api}");
    }
    assert_eq!(refusal(MCPB_API_MIN - 1), Some(PACKAGE_OUTDATED));
    assert_eq!(refusal(MCPB_API + 1), Some(APP_OUTDATED));
    assert!(PACKAGE_OUTDATED.starts_with("VivaPlan extension for Claude Desktop outdated"));
    assert!(APP_OUTDATED.starts_with("VivaPlan app outdated"));
}

/// #383/AK6: the package is recorded in the data folder; without a data folder nothing is written.
#[test]
fn issue_383_ak6_record_in_the_data_folder() {
    let dir = tempfile::tempdir().unwrap();
    let p = Package {
        api: 1,
        version: Some("1.2.3".into()),
    };
    record(Some(dir.path()), &p).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join(RECORD_FILE)).unwrap()).unwrap();
    assert_eq!(written["mcpbApi"], 1);
    assert_eq!(written["version"], "1.2.3");
    assert_eq!(written["serverMcpbApi"], MCPB_API);
    assert_eq!(written["serverMcpbApiMin"], MCPB_API_MIN);
    let missing = dir.path().join("missing");
    record(Some(&missing), &p).unwrap();
    assert!(!missing.exists());
    record(None, &p).unwrap();
}
