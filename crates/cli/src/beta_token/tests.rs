use super::*;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

// #270/AK1, AK11: keygen writes the private key outside the repository only; issue makes a token that the matching
// public key accepts; check shows it.
#[test]
#[allow(clippy::too_many_lines, reason = "test scenario: one flow with its data and checks")]
fn issue_270_ak1_keygen_issue_check() {
    let d = tempfile::tempdir().unwrap();
    let repo = d.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    let file = d.path().join("beta.key");
    let out = keygen(&file, &repo, &[5; 32]).unwrap();
    let public = out.lines().last().unwrap().to_string();
    assert_eq!(
        beta::parse_key(&public),
        Some(beta::parse_key(&beta::key_pair(&[5; 32]).1).unwrap())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    }
    // Never over an existing file, never into the repository.
    assert!(keygen(&file, &repo, &[6; 32]).unwrap_err().contains("exists already"));
    assert!(keygen(&repo.join("k.key"), &repo, &[6; 32])
        .unwrap_err()
        .contains("inside the repository"));
    assert!(!repo.join("k.key").exists());
    assert!(keygen(&d.path().join("missing/k.key"), &repo, &[6; 32]).is_err());

    let key = file.to_str().unwrap();
    let token = run(
        &args(&[
            "issue",
            "--key",
            key,
            "--who",
            "AB",
            "--until",
            "2099-12-31",
            "--id",
            "T7",
        ]),
        &repo,
    )
    .unwrap();
    assert!(token.starts_with("VP1.beta.T7.AB.2099-12-31."), "{token}");
    let checked = run(
        &args(&["check", token.trim(), "--public", &public, "--today", "2026-11-25"]),
        &repo,
    )
    .unwrap();
    assert!(
        checked.contains("initials AB") && checked.contains("31.12.2099") && checked.contains(": yes"),
        "{checked}"
    );
    let late = run(
        &args(&["check", token.trim(), "--public", &public, "--today", "2100-01-01"]),
        &repo,
    )
    .unwrap();
    assert!(late.contains(": no – "), "{late}");
    // Without --id a random one (#278: only where /dev/urandom exists).
    let random = run(
        &args(&["issue", "--key", key, "--who", "AB", "--until", "2099-12-31"]),
        &repo,
    );
    if cfg!(unix) {
        assert_eq!(random.unwrap().split('.').nth(2).unwrap().len(), 6);
    } else {
        assert!(random.unwrap_err().contains("/dev/urandom"));
    }
}

// #270: wrong calls end with a message.
#[test]
fn issue_270_tool_errors() {
    let d = tempfile::tempdir().unwrap();
    let repo = d.path();
    let bad = d.path().join("bad.key");
    std::fs::write(&bad, "nonsense").unwrap();
    let bad = bad.to_str().unwrap();
    for (a, expected) in [
        (vec!["keygen"], "--out"),
        (vec!["issue", "--who", "AB", "--until", "2099-12-31"], "--key"),
        (vec!["issue", "--key", bad, "--until", "2099-12-31"], "--who"),
        (vec!["issue", "--key", bad, "--who", "AB"], "--until"),
        (
            vec!["issue", "--key", bad, "--who", "AB", "--until", "2099-12-31"],
            "not a private key",
        ),
        (
            vec!["issue", "--key", "/missing/k", "--who", "AB", "--until", "2099-12-31"],
            "/missing/k",
        ),
        (vec!["check"], "needs a token"),
        (vec!["check", "VP1.beta.x", "--public", "zz"], "--public"),
        (vec!["frobnicate"], "unknown command"),
    ] {
        let e = run(&args(&a), repo).unwrap_err();
        assert!(e.contains(expected), "{a:?}: {e}");
    }
    let seed = d.path().join("ok.key");
    std::fs::write(&seed, "11".repeat(32)).unwrap();
    let e = run(
        &args(&[
            "issue",
            "--key",
            seed.to_str().unwrap(),
            "--who",
            "A.B",
            "--until",
            "2099-12-31",
            // fixed id: without it, Windows fails earlier for lack of random numbers (#278)
            "--id",
            "T1",
        ]),
        repo,
    )
    .unwrap_err();
    assert!(e.contains("letters, digits or hyphens"), "{e}");
    assert!(run(&args(&["--help"]), repo).unwrap().contains("keygen"));
    assert_eq!(random_id(&[0xab; 32]), "ABABAB");
    assert_eq!(random_bytes().is_ok(), cfg!(unix));
    assert!(repo_root().join("Cargo.toml").is_file());
}
