use super::*;
use std::cell::RefCell;
use std::path::PathBuf;

fn record(dir: &Path, api: u32) {
    std::fs::write(
        dir.join(engine::mcpb::RECORD_FILE),
        format!(r#"{{ "mcpbApi": {api} }}"#),
    )
    .unwrap();
}

// #384/AK2: the hint only with a recorded number below the smallest accepted one; not with a matching number or
// without a record.
#[test]
fn issue_384_ak2_status_from_the_record() {
    let data = tempfile::tempdir().unwrap();
    let st = |d: Option<&Path>| status(d, None, "1.0.0").outdated;
    assert!(!st(Some(data.path())), "without a record");
    assert!(!st(None), "without a data folder");
    record(data.path(), engine::mcpb::MCPB_API_MIN);
    assert!(!st(Some(data.path())), "matching number");
    record(data.path(), engine::mcpb::MCPB_API_MIN - 1);
    assert!(st(Some(data.path())), "number too small");
}

// #384/AK3: the button opens exactly the package of the bundle with the default program; without a package nothing
// is opened (and nothing is loaded: the only way out is `open`).
#[test]
fn issue_384_ak3_opens_the_package_of_the_bundle() {
    let res = tempfile::tempdir().unwrap();
    let package = res.path().join(RESOURCE);
    assert!(!status(None, Some(&package), "1.0.0").bundled);
    let opened: RefCell<Vec<PathBuf>> = RefCell::default();
    let open = |p: &Path| {
        opened.borrow_mut().push(p.to_path_buf());
        Ok(())
    };
    assert!(install_with(Some(&package), None, "1.0.0", open).is_err());
    assert!(install_with(None, None, "1.0.0", open).is_err());
    assert!(opened.borrow().is_empty());
    std::fs::write(&package, b"zip").unwrap();
    assert!(status(None, Some(&package), "1.0.0").bundled);
    install_with(Some(&package), None, "1.0.0", open).unwrap();
    assert_eq!(*opened.borrow(), vec![package]);
}

/// A record of `vivaplan mcp` with the contract number `api` and the package version `version`.
fn record_version(dir: &Path, api: u32, version: &str) {
    let text = format!(r#"{{ "mcpbApi": {api}, "version": "{version}" }}"#);
    std::fs::write(dir.join(engine::mcpb::RECORD_FILE), text).unwrap();
}

/// A data folder with a record and a bundle with a package.
fn setup(version: &str) -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let data = tempfile::tempdir().unwrap();
    record_version(data.path(), engine::mcpb::MCPB_API, version);
    let res = tempfile::tempdir().unwrap();
    let package = res.path().join(RESOURCE);
    std::fs::write(&package, b"zip").unwrap();
    (data, res, package)
}

// #412/AK1, AK2: offered at the start with an older package, a package in the bundle and nothing offered yet for this
// version; not with an equal or newer package, without a record or without a package in the bundle.
#[test]
fn issue_412_ak2_offer_only_for_an_older_package() {
    let (data, _res, package) = setup("1.0.0-beta.5");
    let st = status(Some(data.path()), Some(&package), "1.0.0-rc.1");
    assert!(st.older && st.offer && !st.outdated);
    assert_eq!(st.version, "1.0.0-rc.1");
    assert!(
        !status(Some(data.path()), None, "1.0.0-rc.1").offer,
        "no package in the bundle"
    );
    for same in ["1.0.0-rc.1", "1.0.0"] {
        record_version(data.path(), engine::mcpb::MCPB_API, same);
        let st = status(Some(data.path()), Some(&package), "1.0.0-rc.1");
        assert!(!st.older && !st.offer, "{same}");
    }
    std::fs::remove_file(data.path().join(engine::mcpb::RECORD_FILE)).unwrap();
    assert!(
        !status(Some(data.path()), Some(&package), "1.0.0-rc.1").offer,
        "no record"
    );
    assert!(!status(None, Some(&package), "1.0.0-rc.1").offer, "no data folder");
}

// #412/AK3, AK4: a successful opening remembers the version of the app, so that the same version offers nothing any
// more and the next version offers again; an error remembers nothing.
#[test]
fn issue_412_ak3_ak4_opening_remembers_the_version_errors_do_not() {
    let (data, _res, package) = setup("1.0.0-beta.5");
    let failed = install_with(Some(&package), Some(data.path()), "1.0.0-rc.1", |_| {
        Err("no program".into())
    });
    assert_eq!(failed, Err("no program".to_string()));
    assert!(
        status(Some(data.path()), Some(&package), "1.0.0-rc.1").offer,
        "after an error offered again"
    );
    install_with(Some(&package), Some(data.path()), "1.0.0-rc.1", |_| Ok(())).unwrap();
    let settings = engine::appdata::read_settings(data.path());
    assert_eq!(settings[OFFERED_KEY], "1.0.0-rc.1");
    let st = status(Some(data.path()), Some(&package), "1.0.0-rc.1");
    assert!(st.older && !st.offer, "offered once per version");
    assert!(
        status(Some(data.path()), Some(&package), "1.0.0-rc.2").offer,
        "the next update offers again"
    );
}

// #412/AK5, AK6: the setting switched off offers nothing; an outdated contract shows only the hint of #384.
#[test]
fn issue_412_ak5_ak6_setting_off_and_outdated_contract() {
    let (data, _res, package) = setup("1.0.0-beta.5");
    crate::settings::write_setting(data.path(), AUTO_KEY, false.into()).unwrap();
    assert!(
        !status(Some(data.path()), Some(&package), "1.0.0-rc.1").offer,
        "setting off"
    );
    crate::settings::write_setting(data.path(), AUTO_KEY, true.into()).unwrap();
    assert!(
        status(Some(data.path()), Some(&package), "1.0.0-rc.1").offer,
        "setting on"
    );
    if engine::mcpb::MCPB_API_MIN > 0 {
        record_version(data.path(), engine::mcpb::MCPB_API_MIN - 1, "1.0.0-beta.5");
        let st = status(Some(data.path()), Some(&package), "1.0.0-rc.1");
        assert!(st.outdated && st.older && !st.offer, "only the hint at the contract");
    }
}
