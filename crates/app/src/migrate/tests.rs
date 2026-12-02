use super::*;

/// Temporary folder that is deleted when the returned guard is dropped (end of the test).
fn tmp(name: &str) -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::Builder::new()
        .prefix(&format!("vivaplan-migrate-{name}-"))
        .tempdir()
        .unwrap();
    let p = d.path().to_path_buf();
    (d, p)
}

/// #44/AK4: settings, time series and subfolders are copied, the old folder stays in place.
#[test]
fn old_folder_is_copied_into_the_empty_new_one_and_kept() {
    let (_tmp, root) = tmp("copy");
    let old = root.join(LEGACY_IDENTIFIER);
    let new = root.join("ch.vivaplan-app.desktop");
    std::fs::create_dir_all(old.join("Zeitreihen/sub")).unwrap();
    std::fs::write(old.join("einstellungen.json"), r#"{"lastPlan":"/x/a.vplan"}"#).unwrap();
    std::fs::write(old.join("Zeitreihen/sub/r.csv"), "1").unwrap();
    assert!(take_over(&old, &new).unwrap());
    assert_eq!(
        std::fs::read_to_string(new.join("einstellungen.json")).unwrap(),
        r#"{"lastPlan":"/x/a.vplan"}"#
    );
    assert_eq!(std::fs::read_to_string(new.join("Zeitreihen/sub/r.csv")).unwrap(), "1");
    assert!(old.join("einstellungen.json").is_file());
    // A second start changes nothing (the new folder is not empty).
    std::fs::write(old.join("einstellungen.json"), "{}").unwrap();
    assert!(!take_over(&old, &new).unwrap());
    assert_ne!(std::fs::read_to_string(new.join("einstellungen.json")).unwrap(), "{}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn empty_new_folder_is_filled_without_old_folder_nothing_happens() {
    let (_tmp, root) = tmp("empty");
    let old = root.join(LEGACY_IDENTIFIER);
    let new = root.join("neu");
    assert!(!take_over(&old, &new).unwrap());
    assert!(!new.exists());
    std::fs::create_dir_all(&new).unwrap();
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("a"), "x").unwrap();
    assert!(take_over(&old, &new).unwrap());
    assert!(new.join("a").is_file());
    // A file instead of a folder as new target is an error that does not prevent the start.
    let file = root.join("datei");
    std::fs::write(&file, "x").unwrap();
    assert!(take_over(&old, &file).is_err());
    assert!(take_over_all(&[(old.clone(), file)]).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn empty_or_missing_is_detected_other_errors_stay_errors() {
    let (_tmp, root) = tmp("leer");
    assert!(is_empty_or_missing(&root.join("gibt-es-nicht")).unwrap());
    assert!(is_empty_or_missing(&root).unwrap());
    std::fs::write(root.join("a"), "x").unwrap();
    assert!(!is_empty_or_missing(&root).unwrap());
    // A file instead of a folder is neither empty nor missing: the error is reported, not swallowed.
    assert!(is_empty_or_missing(&root.join("a")).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pairs_from_the_new_folders() {
    let data = PathBuf::from("/h/Library/Application Support/ch.vivaplan-app.desktop");
    let web = webkit_dir(Path::new("/h"), "ch.vivaplan-app.desktop");
    assert_eq!(web, PathBuf::from("/h/Library/WebKit/ch.vivaplan-app.desktop"));
    let pairs = legacy_pairs(&[data.clone(), data.clone(), web.clone(), PathBuf::from("/")]);
    assert_eq!(
        pairs,
        vec![
            (
                Path::new("/h/Library/Application Support").join(LEGACY_IDENTIFIER),
                data
            ),
            (Path::new("/h/Library/WebKit").join(LEGACY_IDENTIFIER), web),
        ]
    );
    // If the new folder already has the old name, there is nothing to take over.
    assert!(legacy_pairs(&[PathBuf::from("/a").join(LEGACY_IDENTIFIER)]).is_empty());
}

#[test]
fn several_pairs_are_taken_over() {
    let (_tmp, root) = tmp("all");
    let old = root.join("a").join(LEGACY_IDENTIFIER);
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("f"), "1").unwrap();
    let new = root.join("a").join("neu");
    let pairs = vec![(old, new.clone()), (root.join("b/fehlt"), root.join("b/neu"))];
    assert_eq!(take_over_all(&pairs), vec![new]);
    let _ = std::fs::remove_dir_all(&root);
}
