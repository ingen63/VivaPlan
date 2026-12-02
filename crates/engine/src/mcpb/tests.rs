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
