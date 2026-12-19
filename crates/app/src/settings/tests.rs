use super::*;
use serde_json::json;

/// Settings as the app has them after some use: two recent plans, disclaimer, search for updates, language.
fn used_settings() -> Value {
    json!({
        "recentPlans": ["/Planungen/A.vplan", "/Planungen/B.vplan"],
        "disclaimerAccepted": 2,
        "updateCheck": false,
        "language": "de",
    })
}

/// #482/AK4: the user interface writes several settings at once (e.g. «Einstellungen → Speichern»: limits,
/// affordability, askSaveBeforeRun, theme) and Tauri runs these commands at the same time. No write may lose a
/// setting of another one, and the settings written before stay.
#[test]
fn issue_482_ak4_writes_at_the_same_time_keep_all_settings() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().to_path_buf();
    std::fs::write(data.join(SETTINGS_FILE), used_settings().to_string()).unwrap();
    for round in 0..20 {
        let keys: Vec<String> = (0..8).map(|i| format!("key{round}_{i}")).collect();
        std::thread::scope(|s| {
            for k in &keys {
                let data = &data;
                s.spawn(move || write_setting(data, k, json!(true)).unwrap());
            }
        });
        let all = read_settings(&data);
        for (k, v) in used_settings().as_object().unwrap() {
            assert_eq!(all.get(k), Some(v), "round {round}: {k} lost");
        }
        for k in &keys {
            assert_eq!(all.get(k), Some(&json!(true)), "round {round}: {k} lost");
        }
    }
}
