use super::*;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn settings(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

/// Stand-in for the network: counts the searches and installations.
fn counting(result: Result<Option<Offer>, String>) -> (Search, Arc<AtomicUsize>) {
    let n = Arc::new(AtomicUsize::new(0));
    let (c, i) = (n.clone(), n.clone());
    let search = Search {
        check: Box::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
            let r = result.clone();
            Box::pin(async move { r })
        }),
        install: Box::new(move || {
            i.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(()) })
        }),
    };
    (search, n)
}

fn offer() -> Offer {
    Offer {
        version: "9.0.0".into(),
        notes: Some("neu".into()),
        date: None,
    }
}

// #309/AK4: without consent («Nein», no answer, anything but true) no search reaches the network.
#[test]
fn issue_309_ak4_no_network_without_consent() {
    for s in [
        json!({}),
        json!({ "updateCheck": false }),
        json!({ "updateCheck": "true" }),
        json!({ "updateCheck": 1 }),
        json!({ "updateCheck": null }),
    ] {
        let (search, n) = counting(Ok(Some(offer())));
        let found = tauri::async_runtime::block_on(check(&settings(s.clone()), Some(&search)));
        assert_eq!(found, None, "{s}");
        let installed = tauri::async_runtime::block_on(install(&settings(s.clone()), Some(&search)));
        assert!(installed.is_err(), "{s}");
        assert_eq!(n.load(Ordering::SeqCst), 0, "network reached with {s}");
    }
}

// #309/AK3: with consent the search runs and reports the version found.
#[test]
fn issue_309_ak3_search_with_consent() {
    let (search, n) = counting(Ok(Some(offer())));
    let yes = settings(json!({ "updateCheck": true }));
    assert_eq!(
        tauri::async_runtime::block_on(check(&yes, Some(&search))),
        Some(offer())
    );
    assert_eq!(n.load(Ordering::SeqCst), 1);
    assert_eq!(tauri::async_runtime::block_on(install(&yes, Some(&search))), Ok(()));
    assert_eq!(n.load(Ordering::SeqCst), 2);
    let (none, _) = counting(Ok(None));
    assert_eq!(tauri::async_runtime::block_on(check(&yes, Some(&none))), None);
}

// #309/AK5: no internet or a server error is no error for the user: no new version.
#[test]
fn issue_309_ak5_errors_are_silent() {
    let (search, n) = counting(Err("error sending request".into()));
    let yes = settings(json!({ "updateCheck": true }));
    assert_eq!(tauri::async_runtime::block_on(check(&yes, Some(&search))), None);
    assert_eq!(n.load(Ordering::SeqCst), 1);
    assert_eq!(tauri::async_runtime::block_on(check(&yes, None)), None);
    assert!(tauri::async_runtime::block_on(install(&yes, None)).is_err());
}

// #309/AK6: an invalid signature is named as such; other errors get the general text.
#[test]
fn issue_309_ak6_signature_error_has_its_own_text() {
    let bad = tauri_plugin_updater::Error::SignatureUtf8("bad".into());
    assert_eq!(failure(&bad).key, "update.badSignature");
    assert!(failure(&bad).reason.contains("bad"));
    let other = tauri_plugin_updater::Error::EmptyEndpoints;
    assert_eq!(failure(&other).key, "update.failed");
}

// #309/AK6: every signature-related error kind maps to the signature text, not only one of them.
#[test]
fn issue_309_ak6_all_signature_kinds_map_to_bad_signature() {
    use tauri_plugin_updater::Error as E;
    for e in [E::SignatureUtf8("x".into()), E::MissingSignedVersion] {
        assert_eq!(failure(&e).key, "update.badSignature", "{e}");
    }
}

// #309/AK4: an installation error of the updater reaches the caller unchanged (key and reason).
#[test]
fn issue_309_install_failure_is_passed_on() {
    let search = Search {
        check: Box::new(|| Box::pin(async { Ok(None) })),
        install: Box::new(|| {
            Box::pin(async {
                Err(Failure {
                    key: "update.badSignature",
                    reason: "boom".into(),
                })
            })
        }),
    };
    let yes = settings(json!({ "updateCheck": true }));
    let r = tauri::async_runtime::block_on(install(&yes, Some(&search)));
    assert_eq!(
        r,
        Err(Failure {
            key: "update.badSignature",
            reason: "boom".into()
        })
    );
}

// #309/AK4: refusals name their reason (no consent vs. no updater) and use the general text key.
#[test]
fn issue_309_install_refusal_reasons() {
    let no = settings(json!({}));
    let yes = settings(json!({ "updateCheck": true }));
    let (search, _) = counting(Ok(None));
    let a = tauri::async_runtime::block_on(install(&no, Some(&search))).unwrap_err();
    assert_eq!((a.key, a.reason.as_str()), ("update.failed", "no consent"));
    let b = tauri::async_runtime::block_on(install(&yes, None)).unwrap_err();
    assert_eq!((b.key, b.reason.as_str()), ("update.failed", "no updater"));
}

// #309/AK4: the real search without public key does not ask the server (error before any request), and an
// installation without a found version fails; both run on the mock runtime without network.
#[test]
fn issue_309_real_search_without_pubkey_or_pending_update_fails_locally() {
    use tauri::test::{mock_builder, mock_context, noop_assets};
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let handle = app.handle().clone();
    assert_eq!(pubkey(&handle), "");
    install_search(&handle);
    let search = handle.state::<Search>();
    let checked = tauri::async_runtime::block_on((search.check)());
    assert_eq!(
        checked,
        Err("no public key for update signatures in tauri.conf.json".to_string())
    );
    let installed = tauri::async_runtime::block_on((search.install)());
    assert_eq!(
        installed,
        Err(Failure {
            key: "update.failed",
            reason: "no update found".into()
        })
    );
}
