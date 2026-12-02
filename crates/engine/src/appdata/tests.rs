use super::*;
use serde_json::json;

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    let pairs: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    move |k| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| OsString::from(v))
}

// #206/AK2: Data folder per operating system, as Tauri determines it.
#[test]
fn issue_206_ak2_data_folder_per_operating_system() {
    let id = APP_ID;
    assert_eq!(
        dir_for("macos", id, env(&[("HOME", "/Users/anna")])),
        Some(PathBuf::from(
            "/Users/anna/Library/Application Support/ch.vivaplan-app.desktop"
        ))
    );
    assert_eq!(
        dir_for("windows", id, env(&[("APPDATA", r"C:\Users\anna\AppData\Roaming")])),
        Some(PathBuf::from(r"C:\Users\anna\AppData\Roaming").join(id))
    );
    assert_eq!(
        dir_for("linux", id, env(&[("HOME", "/home/anna")])),
        Some(PathBuf::from("/home/anna/.local/share/ch.vivaplan-app.desktop"))
    );
    assert_eq!(
        dir_for("linux", id, env(&[("HOME", "/home/anna"), ("XDG_DATA_HOME", "/data")])),
        Some(PathBuf::from("/data/ch.vivaplan-app.desktop"))
    );
    // A relative XDG_DATA_HOME does not count (XDG specification).
    assert_eq!(
        dir_for("linux", id, env(&[("HOME", "/home/anna"), ("XDG_DATA_HOME", "data")])),
        Some(PathBuf::from("/home/anna/.local/share/ch.vivaplan-app.desktop"))
    );
    assert_eq!(dir_for("macos", id, env(&[("HOME", "")])), None);
    assert_eq!(dir_for("windows", id, env(&[])), None);
    assert_eq!(library_dir(Path::new("/d")), PathBuf::from("/d/Zeitreihen"));
}

// #206/AK3: Limits and affordability from the settings, as in app.js.
#[test]
fn issue_206_ak3_settings_overlay_the_defaults() {
    let s = |v: Value| v.as_object().unwrap().clone();
    assert_eq!(limits(&Map::new()), Limits::default());
    let l = limits(&s(
        json!({"limits": {"pkMin": 60, "ahvMax": "x", "unknown": 1, "pillar3aMax": 7000.5}}),
    ));
    assert_eq!((l.pk_min, l.ahv_max, l.pillar3a_max), (60.0, 70.0, 7000.5));
    assert_eq!(limits(&s(json!({"limits": [1]}))), Limits::default());
    let a = affordability(&s(
        json!({"affordability": {"sustainability": 0.4, "wealthContribution": 0.5}}),
    ));
    assert_eq!(
        (a.sustainability, a.wealth_contribution, a.imputed_rate),
        (0.4, 0.03, 0.05)
    );
}

/// #279/AK6: The command line and `vivaplan mcp` take the first year of the inflation from the settings of the
/// app; without settings 1950.
#[test]
fn issue_279_ak6_inflation_from_of_the_settings() {
    let s = |v: Value| v.as_object().unwrap().clone();
    assert_eq!(limits(&Map::new()).inflation_from, 1950.0);
    assert_eq!(
        limits(&s(json!({"limits": {"inflationFrom": 1970}}))).inflation_from,
        1970.0
    );
    let mut plan = json!({"limits": {"inflationFrom": 1900}});
    apply(&mut plan, &s(json!({"limits": {"inflationFrom": 1960}})));
    assert_eq!(plan["limits"]["inflationFrom"], json!(1960.0));
    let mut plan = json!({});
    apply(&mut plan, &Map::new());
    assert_eq!(plan["limits"]["inflationFrom"], json!(1950.0));
}

// #266/AK1: new values with defaults; saved values (switch and numbers) are taken over.
#[test]
fn issue_266_ak1_affordability_defaults_and_saved_values() {
    let s = |v: Value| v.as_object().unwrap().clone();
    let a = affordability(&s(json!({"affordability": {"sustainability": 0.4}})));
    assert_eq!(
        (a.wealth_drawdown, a.wealth_drawdown_rate, a.max_loan_to_value_retired),
        (false, 0.03, 0.65)
    );
    let a = affordability(&s(
        json!({"affordability": {"wealthDrawdown": true, "wealthDrawdownRate": 0.05,
            "maxLoanToValueRetired": 0.6}}),
    ));
    assert_eq!(
        (a.wealth_drawdown, a.wealth_drawdown_rate, a.max_loan_to_value_retired),
        (true, 0.05, 0.6)
    );
    // Wrong kinds are ignored.
    let a = affordability(&s(
        json!({"affordability": {"wealthDrawdown": 1, "wealthDrawdownRate": true}}),
    ));
    assert_eq!((a.wealth_drawdown, a.wealth_drawdown_rate), (false, 0.03));
    // Older plans without the new fields still open.
    let old: crate::model::Affordability =
        serde_json::from_value(json!({"sustainability": 0.25, "imputedRate": 0.0625,
            "fixCosts": 0.01, "wealthContribution": 0.03, "maxLoanToValue": 0.8}))
        .unwrap();
    assert_eq!((old.wealth_drawdown, old.max_loan_to_value_retired), (false, 0.65));
}

// #206/AK3: The plan gets the limits always and the affordability only if it has none.
#[test]
fn issue_206_ak3_apply_adds_limits_and_missing_affordability() {
    let settings = json!({"limits": {"pkMin": 60}, "affordability": {"sustainability": 0.4}});
    let settings = settings.as_object().unwrap();
    let mut plan = json!({"limits": {"pkMin": 50}});
    apply(&mut plan, settings);
    assert_eq!(plan["limits"]["pkMin"], 60.0);
    assert_eq!(plan["realestate"]["affordability"]["sustainability"], 0.4);
    let mut plan = json!({"realestate": {"properties": [], "affordability": {"sustainability": 0.2}}});
    apply(&mut plan, settings);
    assert_eq!(plan["realestate"]["affordability"]["sustainability"], 0.2);
    assert!(plan["realestate"]["properties"].is_array());
    let mut plan = json!({"realestate": null});
    apply(&mut plan, settings);
    assert_eq!(plan["realestate"]["affordability"]["sustainability"], 0.4);
    let mut not_a_plan = json!([1]);
    apply(&mut not_a_plan, settings);
    assert_eq!(not_a_plan, json!([1]));
}

// #206/AK2: Settings file missing, unreadable or not an object: empty settings.
#[test]
fn issue_206_ak2_read_settings() {
    let d = tempfile::tempdir().unwrap();
    assert!(read_settings(d.path()).is_empty());
    std::fs::write(d.path().join(SETTINGS_FILE), "no json").unwrap();
    assert!(read_settings(d.path()).is_empty());
    std::fs::write(d.path().join(SETTINGS_FILE), "[1]").unwrap();
    assert!(read_settings(d.path()).is_empty());
    std::fs::write(d.path().join(SETTINGS_FILE), r#"{"theme":"dark"}"#).unwrap();
    assert_eq!(read_settings(d.path())["theme"], "dark");
}
