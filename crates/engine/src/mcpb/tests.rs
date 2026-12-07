use super::*;

#[test]
fn issue_384_ak2_outdated_only_below_the_smallest_accepted_number() {
    assert!(outdated(Some(MCPB_API_MIN - 1)));
    assert!(!outdated(Some(MCPB_API_MIN)));
    assert!(!outdated(Some(MCPB_API)));
    assert!(!outdated(Some(MCPB_API + 1)));
    assert!(!outdated(None));
}

#[test]
fn issue_384_ak2_reads_the_number_of_the_record() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(recorded_api(dir.path()), None);
    std::fs::write(dir.path().join(RECORD_FILE), r#"{ "mcpbApi": 3, "version": "1.0.0" }"#).unwrap();
    assert_eq!(recorded_api(dir.path()), Some(3));
    std::fs::write(dir.path().join(RECORD_FILE), r#"{ "version": "1.0.0" }"#).unwrap();
    assert_eq!(recorded_api(dir.path()), None);
    std::fs::write(dir.path().join(RECORD_FILE), "not json").unwrap();
    assert_eq!(recorded_api(dir.path()), None);
}

// #412/AK1: older by the precedence of SemVer, with pre-releases.
#[test]
fn issue_412_ak1_older_by_semver_precedence() {
    let older = |r: &str, c: &str| older(Some(r), c);
    assert!(older("1.0.0-beta.5", "1.0.0-rc.1"));
    assert!(older("1.0.0-rc.1", "1.0.0"));
    assert!(
        older("1.0.0-beta.5", "1.0.0-beta.10"),
        "numeric identifiers compare as numbers"
    );
    assert!(older("1.0.0-beta", "1.0.0-beta.1"), "a shorter pre-release ranks lower");
    assert!(
        older("1.0.0-1", "1.0.0-alpha"),
        "numeric identifiers rank below alphanumeric ones"
    );
    assert!(older("0.9.9", "1.0.0-beta.1"));
    assert!(older("1.2.3", "1.10.0"));
}

// #412/AK1: equal, newer, missing and invalid versions are not older; build metadata has no rank.
#[test]
fn issue_412_ak1_not_older_when_equal_newer_or_invalid() {
    let older = |r: &str, c: &str| older(Some(r), c);
    assert!(!older("1.0.0-rc.1", "1.0.0-rc.1"), "equal");
    assert!(!older("1.0.0-rc.1+7", "1.0.0-rc.1"), "build metadata has no rank");
    assert!(!older("1.0.0-rc.1", "1.0.0-rc.1+9"), "build metadata has no rank");
    assert!(!older("1.0.0", "1.0.0-rc.1"), "newer");
    assert!(!older("2.0.0", "1.0.0"), "newer");
    for bad in [
        "",
        "${user_config.version}",
        "abc",
        "1.0",
        "1.0.0.0",
        "1.0.0-",
        "1.0.0-beta..1",
        "1.x.0",
    ] {
        assert!(!older(bad, "1.0.0"), "invalid {bad:?}");
    }
    assert!(!super::older(None, "1.0.0"), "no version");
    assert!(
        !super::older(Some("1.0.0-beta.5"), "invalid"),
        "invalid version of the app"
    );
}

#[test]
fn issue_412_ak1_reads_the_version_of_the_record() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(recorded_version(dir.path()), None);
    std::fs::write(
        dir.path().join(RECORD_FILE),
        r#"{ "mcpbApi": 1, "version": "1.0.0-beta.5" }"#,
    )
    .unwrap();
    assert_eq!(recorded_version(dir.path()).as_deref(), Some("1.0.0-beta.5"));
    std::fs::write(dir.path().join(RECORD_FILE), r#"{ "mcpbApi": 1, "version": null }"#).unwrap();
    assert_eq!(recorded_version(dir.path()), None);
    std::fs::write(dir.path().join(RECORD_FILE), "not json").unwrap();
    assert_eq!(recorded_version(dir.path()), None);
}

/// #422/AK3: A numeric part has digits only (no sign); an identifier of a pre-release may contain `-`.
#[test]
fn issue_422_ak3_number_and_identifier_of_a_version() {
    assert_eq!(number("12"), Some(12));
    assert_eq!(number("+1"), None);
    assert_eq!(number(""), None);
    assert_eq!(ident("rc-1"), Some(Ident::Text("rc-1".into())));
    assert_eq!(ident("7"), Some(Ident::Num(7)));
    assert_eq!(ident("a+b"), None);
}
