use super::*;
use serde_json::{json, Map};

/// #454/AK1: Tests run with an English locale (`.cargo/config.toml`, `[env]` with force), also where the environment
/// is German; without a language in the settings the app's texts are English.
#[test]
fn issue_454_ak1_tests_run_with_an_english_locale() {
    for k in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        assert_eq!(std::env::var(k).as_deref(), Ok("en_US.UTF-8"), "{k}");
    }
    let data = |settings| AppData {
        library: None,
        settings,
    };
    assert_eq!(data(Map::new()).language(), "en");
    let mut german = Map::new();
    german.insert("language".into(), json!("de"));
    assert_eq!(data(german).language(), "de");
}
