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
    let st = |d: Option<&Path>| status(d, None).outdated;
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
    assert!(!status(None, Some(&package)).bundled);
    let opened: RefCell<Vec<PathBuf>> = RefCell::default();
    let open = |p: &Path| {
        opened.borrow_mut().push(p.to_path_buf());
        Ok(())
    };
    assert!(install_with(Some(&package), open).is_err());
    assert!(install_with(None, open).is_err());
    assert!(opened.borrow().is_empty());
    std::fs::write(&package, b"zip").unwrap();
    assert!(status(None, Some(&package)).bundled);
    install_with(Some(&package), open).unwrap();
    assert_eq!(*opened.borrow(), vec![package]);
}
