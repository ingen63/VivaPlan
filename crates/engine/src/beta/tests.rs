use super::*;

const FAR: &str = "2099-12-31";

fn token(until: &str) -> String {
    issue(&TEST_SEED, "T001", "AB", until).unwrap()
}

fn code(r: Result<impl std::fmt::Debug, Message>) -> String {
    r.unwrap_err().code().to_string()
}

// #270/AK1: a token issued with the test key and a deadline in the future is redeemed and activates the data
// folder; the activation is found again (next start).
#[test]
fn issue_270_ak1_token_activates_and_stays_active() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().join("new-folder");
    let key = test_key();
    let t = token(FAR);
    assert!(t.starts_with("VP1.beta.T001.AB.2099-12-31."), "{t}");
    assert!(t.len() < 130, "short: {}", t.len());
    assert!(activation(&dir, Some(&key)).is_none());
    let (claims, act) = activate(&dir, &t, Some(&key), "2026-11-25").unwrap();
    assert_eq!((claims.who.as_str(), claims.id.as_str()), ("AB", "T001"));
    assert_eq!(act.activated, "2026-11-25");
    let (again, saved) = activation(&dir, Some(&key)).unwrap();
    assert_eq!((again, saved), (claims, act));
    let s = Status::of(Some(&dir), Some(&key));
    assert!(s.active);
    assert_eq!(s.who.as_deref(), Some("AB"));
    assert_eq!(s.activated.as_deref(), Some("2026-11-25"));
}

// #270/AK1: the deadline counts inclusive; a token copied with spaces and line breaks is accepted.
#[test]
fn issue_270_ak1_deadline_inclusive_and_whitespace_ignored() {
    let key = test_key();
    let t = token("2026-11-25");
    assert!(redeem(&t, Some(&key), "2026-11-25").is_ok());
    let broken = format!(" {}\n{} \n", &t[..40], &t[40..]);
    assert_eq!(redeem(&broken, Some(&key), "2026-01-01").unwrap().until, "2026-11-25");
}

// #270/AK2: a token whose deadline is over is refused with the message that a new token is needed.
#[test]
fn issue_270_ak2_expired_token_is_refused() {
    let key = test_key();
    let e = redeem(&token("2026-11-24"), Some(&key), "2026-11-25").unwrap_err();
    assert_eq!(e.code(), "beta_token_expired");
    assert!(
        e.text().contains("24.11.2026") && e.text().contains("new token"),
        "{}",
        e.text()
    );
    let d = tempfile::tempdir().unwrap();
    assert!(activate(d.path(), &token("2020-01-01"), Some(&key), "2026-11-25").is_err());
    assert!(!d.path().join(ACTIVATION_FILE).exists());
}

// #270/AK3: a token with one character changed (anywhere) and a token of another key are refused.
#[test]
fn issue_270_ak3_changed_or_foreign_token_is_refused() {
    let key = test_key();
    let t = token(FAR);
    for i in 0..t.len() {
        let mut b = t.clone().into_bytes();
        b[i] = if b[i] == b'A' { b'B' } else { b'A' };
        let changed = String::from_utf8(b).unwrap();
        assert!(verify(&changed, Some(&key)).is_err(), "position {i}: {changed}");
    }
    let foreign = issue(&[9; 32], "T001", "AB", FAR).unwrap();
    assert_eq!(code(verify(&foreign, Some(&key))), "beta_token_invalid");
    // The same token with the other key: valid.
    assert!(verify(&foreign, Some(&SigningKey::from_bytes(&[9; 32]).verifying_key())).is_ok());
    for bad in [
        "",
        "abc",
        "VP1.beta.T001.AB.2099-12-31",
        "VP2.beta.T001.AB.2099-12-31.AAAA",
    ] {
        assert_eq!(code(verify(bad, Some(&key))), "beta_token_malformed", "{bad}");
    }
}

// #270/AK3: without a real public key (placeholder) no token is accepted.
#[test]
fn issue_270_ak3_placeholder_key_accepts_nothing() {
    assert!(parse_key("PLACEHOLDER-REPLACE-WITH-THE-PUBLIC-KEY-FROM-beta-token-keygen").is_none());
    assert_eq!(code(verify(&token(FAR), None)), "beta_no_key");
    // A weak key (all zeros) is no key either.
    assert!(parse_key(&"00".repeat(32)).is_none());
    let (_, public) = key_pair(&TEST_SEED);
    assert_eq!(parse_key(&public), Some(test_key()));
    assert_eq!(parse_key(&format!(" {public}\n")), Some(test_key()));
}

// #270/AK11: the built-in key is the placeholder or a valid key, never the test key; key files and the key pair.
#[test]
fn issue_270_ak11_public_key_is_not_the_test_key() {
    let (_, test_public) = key_pair(&TEST_SEED);
    assert_ne!(PUBLIC_KEY.to_lowercase(), test_public);
    assert!(PUBLIC_KEY.starts_with("PLACEHOLDER") || parse_key(PUBLIC_KEY).is_some());
    // Without the environment variable the debug build checks against the built-in key.
    if std::env::var_os(TEST_KEY_VAR).is_none() {
        assert_eq!(key(), parse_key(PUBLIC_KEY));
    }
    let (private, public) = key_pair(&[7; 32]);
    assert_eq!(private, "07".repeat(32));
    assert_eq!(public.len(), 64);
    let file = format!(
        "# VivaPlan beta token private key\n{}\n{}\n",
        &private[..32],
        &private[32..]
    );
    assert_eq!(parse_private_key(&file), Some([7; 32]));
    assert_eq!(parse_private_key("zz"), None);
    assert_eq!(parse_private_key(&"07".repeat(31)), None);
}

// #270/AK5: an activation stays valid when the deadline of its token is over; a broken or foreign activation
// file is no activation.
#[test]
fn issue_270_ak5_activation_outlives_the_deadline() {
    let d = tempfile::tempdir().unwrap();
    let key = test_key();
    activate(d.path(), &token("2026-11-30"), Some(&key), "2026-11-25").unwrap();
    // The status does not look at the date at all: after the deadline the activation is still there.
    assert!(today().as_str() > "2026-11-24");
    assert!(Status::of(Some(d.path()), Some(&key)).active);
    let file = d.path().join(ACTIVATION_FILE);
    std::fs::write(&file, "no json").unwrap();
    assert!(activation(d.path(), Some(&key)).is_none());
    let foreign = Activation {
        token: issue(&[9; 32], "T001", "AB", FAR).unwrap(),
        activated: "2026-11-25".into(),
    };
    std::fs::write(&file, serde_json::to_string(&foreign).unwrap()).unwrap();
    assert!(activation(d.path(), Some(&key)).is_none());
    let s = Status::of(Some(d.path()), Some(&key));
    assert_eq!((s.active, s.who), (!required(), None));
    assert!(!Status::of(None, Some(&key)).active || !required());
}

// #270: fields of a token are checked when issuing.
#[test]
fn issue_270_issue_checks_the_fields() {
    assert_eq!(code(issue(&TEST_SEED, "", "AB", FAR)), "beta_token_field_invalid");
    assert_eq!(code(issue(&TEST_SEED, "T1", "A.B", FAR)), "beta_token_field_invalid");
    assert_eq!(
        code(issue(&TEST_SEED, "T1", &"A".repeat(17), FAR)),
        "beta_token_field_invalid"
    );
    assert!(issue(&TEST_SEED, "T-1", &"A".repeat(16), FAR).is_ok());
    for bad in [
        "2026-02-29",
        "2026-13-01",
        "2026-04-31",
        "26-01-01",
        "2026-1-01",
        "1999-12-31",
        "2026-01-0x",
    ] {
        assert_eq!(
            code(issue(&TEST_SEED, "T1", "AB", bad)),
            "beta_token_date_invalid",
            "{bad}"
        );
    }
    for good in ["2028-02-29", "2000-02-29", "2026-12-31", "2026-04-30"] {
        assert!(valid_date(good), "{good}");
    }
    assert!(!valid_date("2100-02-29"));
}

// #270/AK3: a token signed with the right key but with an invalid field is refused as malformed.
#[test]
fn issue_270_ak3_signed_but_invalid_fields_are_refused() {
    let signing = SigningKey::from_bytes(&TEST_SEED);
    let signed = |body: &str| format!("{body}.{}", base64url(&signing.sign(body.as_bytes()).to_bytes()));
    assert!(verify(&signed("VP1.beta.T1.AB.2099-12-31"), Some(&test_key())).is_ok());
    for body in [
        "VP1.beta.T_1.AB.2099-12-31",
        "VP1.beta.T1.A_B.2099-12-31",
        "VP1.beta.T1.AB.2099-13-31",
        "VP1.gamma.T1.AB.2099-12-31",
    ] {
        assert_eq!(
            code(verify(&signed(body), Some(&test_key()))),
            "beta_token_malformed",
            "{body}"
        );
    }
}

// #270/AK11: the test key only with the environment variable (debug build), otherwise the built-in key; the
// feature switch decides whether an activation is needed.
#[test]
fn issue_270_ak11_test_key_only_with_the_variable() {
    std::env::set_var(TEST_KEY_VAR, "1");
    assert_eq!(key(), Some(test_key()));
    std::env::set_var(TEST_KEY_VAR, "");
    assert_eq!(key(), parse_key(PUBLIC_KEY));
    std::env::remove_var(TEST_KEY_VAR);
    assert_eq!(key(), parse_key(PUBLIC_KEY));
    assert_eq!(required(), cfg!(feature = "beta-token"));
}

// #425/AK1: the feature `beta-token` is no longer in `default`; the standard build needs no activation.
#[test]
fn issue_425_ak1_no_activation_by_default() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let default = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("default"))
        .expect("default features");
    assert!(!default.contains("beta-token"), "{default}");
    assert!(
        manifest.lines().any(|l| l.trim() == "beta-token = []"),
        "the feature stays"
    );
    if !cfg!(feature = "beta-token") {
        assert!(!required());
        assert!(Status::of(None, None).active);
    }
}

// #270: dates and base64url.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_270_dates_and_encoding() {
    assert_eq!(date_of_day(0), "1970-01-01");
    assert_eq!(date_of_day(20_417), "2025-11-25");
    assert_eq!(date_of_day(11_016), "2000-02-29");
    // Century and era boundaries of the calendar.
    for (day, date) in [
        (47_540, "2100-02-28"),
        (47_541, "2100-03-01"),
        (84_065, "2200-03-01"),
        (157_053, "2399-12-31"),
        (157_113, "2400-02-29"),
        (157_114, "2400-03-01"),
    ] {
        assert_eq!(date_of_day(day), date);
    }
    // Separators of a date.
    for bad in ["2026x01-01", "2026-01x01", "2026-01-011"] {
        assert!(!valid_date(bad), "{bad}");
    }
    assert_eq!(today().len(), 10);
    assert!(
        today().as_str() >= "2026-11-25" && today().as_str() < "2100-01-01",
        "{}",
        today()
    );
    assert!(valid_date(&today()));
    assert_eq!(swiss_date("2026-12-31"), "31.12.2026");
    assert_eq!(swiss_date("x"), "x");
    for (raw, enc) in [
        (&b""[..], ""),
        (b"f", "Zg"),
        (b"fo", "Zm8"),
        (b"foo", "Zm9v"),
        (b"\xfb\xff", "-_8"),
    ] {
        assert_eq!(base64url(raw), enc);
        assert_eq!(from_base64url(enc).unwrap(), raw);
    }
    assert_eq!(from_base64url("Z"), None);
    assert_eq!(from_base64url("A"), None, "a single character is no byte");
    assert_eq!(from_base64url("AAAAA"), None);
    assert_eq!(from_base64url("Zh"), None, "bits left over");
    assert_eq!(from_base64url("Z+8"), None);
    assert_eq!(from_hex("0g"), None);
    assert_eq!(from_hex("abc"), None);
}
