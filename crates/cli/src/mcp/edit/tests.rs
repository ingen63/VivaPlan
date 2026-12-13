use super::*;
use serde_json::Map;

fn session() -> Session {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    // #351/AK1: German as chosen in the settings, so the texts do not depend on the locale of the computer.
    let mut settings = Map::new();
    settings.insert("language".into(), json!("de"));
    Session::new(
        crate::AppData {
            library: Some(lib),
            settings,
        },
        false,
    )
}

/// A session with the example plan saved as `dir/<name>` and opened as p1.
fn opened(dir: &Path, name: &str) -> (Session, PathBuf) {
    let file = dir.join(name);
    std::fs::write(&file, engine::api::example_plan().to_string()).unwrap();
    let mut s = session();
    let r = super::super::tools::call(&mut s, "plan_open", &json!({ "path": file.display().to_string() }));
    assert!(r.unwrap().is_ok());
    (s, file)
}

fn ok(o: Outcome) -> Value {
    match o {
        Ok(a) => a.data,
        Err(e) => panic!("{e}"),
    }
}

fn set(s: &mut Session, changes: Value) -> Outcome {
    call(s, "plan_set", &json!({ "plan": "p1", "changes": changes }))
}

fn save_done(s: &mut Session, args: Value, can_ask: bool) -> Outcome {
    match save(s, &args, can_ask) {
        Save::Done(o) => o,
        Save::Ask(p) => panic!("asks: {}", p.message),
    }
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

/// #212/AK1: plan_set changes by path with old and new value and the checks; a wrong path changes nothing.
#[test]
fn issue_212_ak1_plan_set_all_or_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let before = s.plan("p1").unwrap().plan.clone();
    let a = ok(set(
        &mut s,
        json!([{ "path": "wealth.stockShare", "value": 0.3 }, { "path": "withdrawal.strategy", "value": "vpw" }]),
    ));
    assert_eq!(a["steps"], 1);
    let paths: Vec<&str> = a["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["wealth.stockShare", "withdrawal.strategy"]);
    assert_eq!(a["changes"][0]["old"], before["wealth"]["stockShare"]);
    assert_eq!(a["changes"][0]["new"], json!(0.3));
    assert!(a["checks"]["errors"].is_u64());
    let e = set(
        &mut s,
        json!([{ "path": "wealth.stockShare", "value": 0.9 }, { "path": "wealth.nope", "value": 1 }]),
    )
    .err()
    .unwrap();
    assert!(e.starts_with("No change made"), "{e}");
    assert_eq!(s.plan("p1").unwrap().plan["wealth"]["stockShare"], json!(0.3));
    assert_eq!(s.plan("p1").unwrap().history.len(), 1);
    // The same value again is no step.
    let same = ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    assert_eq!(same["changes"], json!([]));
    assert_eq!(same["steps"], 1);
    for bad in [
        json!([]),
        json!([{ "value": 1 }]),
        json!([{ "path": "wealth.stockShare" }]),
    ] {
        assert!(set(&mut s, bad.clone()).is_err(), "{bad}");
    }
}

/// #212/AK1: plan_changes against the file, plan_undo step by step and all.
#[test]
fn issue_212_ak1_changes_and_undo() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let changes = |s: &mut Session| ok(call(s, "plan_changes", &json!({ "plan": "p1" })));
    assert_eq!(changes(&mut s)["count"], 0);
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    ok(set(
        &mut s,
        json!([{ "path": "wealth.stockShare", "value": 0.4 }, { "path": "withdrawal.strategy", "value": "vpw" }]),
    ));
    let c = changes(&mut s);
    assert_eq!(c["count"], 2);
    assert_eq!(c["steps"], 2);
    assert_eq!(c["file"], "plan.vplan");
    assert_eq!(c["changes"][0]["current"], json!(0.4));
    let u = ok(call(&mut s, "plan_undo", &json!({ "plan": "p1" })));
    assert_eq!(u["steps"], 1);
    assert_eq!(u["undone"].as_array().unwrap().len(), 2);
    assert_eq!(u["changesAgainstFile"], 1);
    assert_eq!(s.plan("p1").unwrap().plan["wealth"]["stockShare"], json!(0.3));
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.5 }])));
    let all = ok(call(&mut s, "plan_undo", &json!({ "plan": "p1", "all": true })));
    assert_eq!(all["steps"], 0);
    assert_eq!(all["changesAgainstFile"], 0);
    assert_eq!(changes(&mut s)["count"], 0);
    assert!(call(&mut s, "plan_undo", &json!({ "plan": "p1" })).is_err());
}

/// #333/AK2: plan_set refuses a field the app does not show and names the field to change instead.
#[test]
fn issue_333_ak2_plan_set_refuses_hidden_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let e = set(&mut s, json!([{ "path": "flows.spendingFactor", "value": 0.85 }])).unwrap_err();
    assert!(
        e.contains("not shown in the app") && e.contains("withdrawal.floor"),
        "{e}"
    );
    assert!(s.plan("p1").unwrap().plan["flows"].get("spendingFactor").is_none());
    // all or none: a visible field in the same call is not changed either
    let e = set(
            &mut s,
            json!([{ "path": "wealth.stockShare", "value": 0.3 }, { "path": "realestate.properties.0.inflation", "value": true }]),
        )
        .unwrap_err();
    assert!(e.contains("inflationValue"), "{e}");
    assert_ne!(s.plan("p1").unwrap().plan["wealth"]["stockShare"], json!(0.3));
}

/// #333/AK3, AK5: plan_apply of a variant with flows.spendingFactor stores no factor but floor and ceiling times
/// the factor (strategy with a withdrawal rate); the answer names every change with the label of the app.
#[test]
fn issue_333_ak3_ak5_plan_apply_translates_the_factor() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    ok(set(
        &mut s,
        json!([{ "path": "withdrawal.strategy", "value": "guardrails" }, { "path": "withdrawal.floor", "value": 0.95 },
                   { "path": "withdrawal.ceiling", "value": 1.5 }]),
    ));
    let result = json!({
        "status": "done",
        "set": {},
        "result": { "ranking": [ { "rank": 1, "settings": [{ "path": "flows.spendingFactor", "value": 0.85 }] } ] },
    });
    let id = s.add_result("p1", "evaluate", result);
    let a = ok(call(&mut s, "plan_apply", &json!({ "result": id })));
    let p = &s.plan("p1").unwrap().plan;
    assert!(p["flows"].get("spendingFactor").is_none(), "{}", p["flows"]);
    assert_eq!(p["withdrawal"]["floor"], json!(0.81));
    assert_eq!(p["withdrawal"]["ceiling"], json!(1.28));
    assert_eq!(a["translated"]["flows.spendingFactor"], json!(0.85));
    let texts: Vec<&str> = a["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert!(texts.contains(&"Untergrenze: 95 % → 81 %"), "{texts:?}");
    assert!(texts.contains(&"Obergrenze: 150 % → 128 %"), "{texts:?}");
}

/// #333/AK5: plan_set and plan_save name the changes with the label of the app.
#[test]
fn issue_333_ak5_answers_name_changes_with_labels() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let a = ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    let text = a["changes"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("Aktienquote") && text.ends_with("→ 30 %"), "{text}");
    let saved = match save(&mut s, &json!({ "plan": "p1" }), false) {
        Save::Done(Ok(a)) => a.data,
        _ => panic!("gespeichert"),
    };
    assert_eq!(saved["changes"][0]["text"], json!(text));
}

/// #212/AK1: plan_apply takes over the fixed values and a variant of an evaluate result as one step.
#[test]
fn issue_212_ak1_plan_apply() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let result = json!({
        "status": "done",
        "set": { "withdrawal.strategy": "vpw" },
        "result": { "ranking": [
            { "rank": 1, "settings": [{ "path": "wealth.stockShare", "value": 0.6 }] },
            { "rank": 2, "settings": [{ "path": "wealth.stockShare", "value": 0.4 }] },
        ] },
    });
    let id = s.add_result("p1", "evaluate", result);
    let a = ok(call(&mut s, "plan_apply", &json!({ "result": id, "rank": 2 })));
    assert_eq!(a["from"]["rank"], 2);
    assert_eq!(a["steps"], 1);
    let p = &s.plan("p1").unwrap().plan;
    assert_eq!(p["wealth"]["stockShare"], json!(0.4));
    assert_eq!(p["withdrawal"]["strategy"], "vpw");
    ok(call(&mut s, "plan_apply", &json!({ "result": id })));
    assert_eq!(s.plan("p1").unwrap().plan["wealth"]["stockShare"], json!(0.6));
    assert!(call(&mut s, "plan_apply", &json!({ "result": id, "rank": 3 })).is_err());
    let run = s.add_result("p1", "simulation_run", json!({}));
    assert!(call(&mut s, "plan_apply", &json!({ "result": run }))
        .unwrap_err()
        .contains("evaluate"));
}

/// #212/AK2, rule 1: without path and overwrite a new file next to the opened one; nothing existing is touched.
#[test]
fn issue_212_ak2_rule1_new_file_next_to_the_plan() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, file) = opened(tmp.path(), "plan.vplan");
    let original = std::fs::read(&file).unwrap();
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    let a = ok(save_done(&mut s, json!({ "plan": "p1" }), true));
    assert_eq!(a["saved"], "plan (AI).vplan");
    assert_eq!(a["backup"], Value::Null);
    let b = ok(save_done(&mut s, json!({ "plan": "p1" }), true));
    assert_eq!(b["saved"], "plan (AI 2).vplan");
    assert_eq!(std::fs::read(&file).unwrap(), original);
    let written = engine::api::read_plan(&tmp.path().join("plan (AI).vplan")).unwrap();
    assert_eq!(written["wealth"]["stockShare"], json!(0.3));
    assert_eq!(
        files(tmp.path()),
        ["plan (AI 2).vplan", "plan (AI).vplan", "plan.vplan"]
    );
    // An existing file named by path is not touched without overwrite.
    let e = save_done(&mut s, json!({ "plan": "p1", "path": "plan (AI).vplan" }), true).unwrap_err();
    assert!(e.contains("rule 1"), "{e}");
    let c = ok(save_done(&mut s, json!({ "plan": "p1", "path": "other.vplan" }), true));
    assert_eq!(c["saved"], "other.vplan");
}

/// #212/AK2, rule 2: an existing file only with overwrite: true and after the question with the changes; without a
/// way to ask the server refuses and names rule 1.
#[test]
fn issue_212_ak2_rule2_overwrite_only_after_asking() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, file) = opened(tmp.path(), "plan.vplan");
    let original = std::fs::read(&file).unwrap();
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    let e = save_done(&mut s, json!({ "plan": "p1", "overwrite": true }), false).unwrap_err();
    assert!(e.contains("cannot ask") && e.contains("rule 1"), "{e}");
    assert_eq!(std::fs::read(&file).unwrap(), original);
    let Save::Ask(p) = save(&mut s, &json!({ "plan": "p1", "overwrite": true }), true) else {
        panic!("no question");
    };
    assert!(
        p.message.contains("plan.vplan") && p.message.contains("wealth.stockShare"),
        "{}",
        p.message
    );
    assert!(!p.message.contains(tmp.path().to_str().unwrap()));
    assert_eq!(
        std::fs::read(&file).unwrap(),
        original,
        "nothing written before the answer"
    );
    ok(write(&mut s, p));
    assert_eq!(
        engine::api::read_plan(&file).unwrap()["wealth"]["stockShare"],
        json!(0.3)
    );
    // overwrite on a file that does not exist yet needs no question.
    ok(save_done(
        &mut s,
        json!({ "plan": "p1", "path": "new.vplan", "overwrite": true }),
        false,
    ));
}

/// #212/AK2, rule 3: a backup <file>.bak before replacing; written through a temporary file (no rest left).
#[test]
fn issue_212_ak2_rule3_backup_and_temporary_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, file) = opened(tmp.path(), "plan.vplan");
    let original = std::fs::read(&file).unwrap();
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    let Save::Ask(p) = save(&mut s, &json!({ "plan": "p1", "overwrite": true }), true) else {
        panic!("no question");
    };
    let a = ok(write(&mut s, p));
    assert_eq!(a["saved"], "plan.vplan");
    assert_eq!(a["backup"], "plan.vplan.bak");
    assert_eq!(std::fs::read(tmp.path().join("plan.vplan.bak")).unwrap(), original);
    assert_eq!(files(tmp.path()), ["plan.vplan", "plan.vplan.bak"]);
    // After saving, the changes count against the saved file.
    assert_eq!(ok(call(&mut s, "plan_changes", &json!({ "plan": "p1" })))["count"], 0);
    // The writing goes through engine::api::write_plan, which writes a temporary file and renames it (#136).
    // #397: saving is in edit/save.rs; both files together are checked.
    let code = [include_str!("../edit.rs"), include_str!("save.rs")]
        .map(|f| f.split("#[cfg(test)]").next().unwrap())
        .concat();
    assert!(code.contains("engine::api::write_plan(&p.target"));
    assert!(!code.contains("std::fs::write("));
}

/// #212/AK2, rule 4: a file changed since opening (time or content) is not replaced, also not after the question.
#[test]
fn issue_212_ak2_rule4_file_changed_since_opening() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, file) = opened(tmp.path(), "plan.vplan");
    ok(set(&mut s, json!([{ "path": "wealth.stockShare", "value": 0.3 }])));
    let mut other = engine::api::example_plan();
    other["wealth"]["stockShare"] = json!(0.9);
    std::fs::write(&file, other.to_string()).unwrap();
    let e = save_done(&mut s, json!({ "plan": "p1", "overwrite": true }), true).unwrap_err();
    assert!(e.contains("rule 4"), "{e}");
    // Changed while the user is asked.
    let (mut s, file) = opened(tmp.path(), "second.vplan");
    let Save::Ask(p) = save(&mut s, &json!({ "plan": "p1", "overwrite": true }), true) else {
        panic!("no question");
    };
    std::fs::write(&file, other.to_string()).unwrap();
    assert!(write(&mut s, p).unwrap_err().contains("rule 4"));
    assert_eq!(
        engine::api::read_plan(&file).unwrap()["wealth"]["stockShare"],
        json!(0.9)
    );
    assert!(!tmp.path().join("second.vplan.bak").exists());
    // Only the time changed: also refused.
    let (mut s, file) = opened(tmp.path(), "third.vplan");
    let f = std::fs::File::options().write(true).open(&file).unwrap();
    f.set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
    let Save::Done(Err(e)) = save(&mut s, &json!({ "plan": "p1", "overwrite": true }), true) else {
        panic!("not refused");
    };
    assert!(e.contains("rule 4"), "{e}");
}

/// #212/AK2, rule 5: an old .rplan file is never replaced; saved as .vplan.
#[test]
fn issue_212_ak2_rule5_rplan_never_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, file) = opened(tmp.path(), "old.rplan");
    let original = std::fs::read(&file).unwrap();
    let e = save_done(&mut s, json!({ "plan": "p1", "overwrite": true }), true).unwrap_err();
    assert!(e.contains("rule 5"), "{e}");
    let e = save_done(
        &mut s,
        json!({ "plan": "p1", "path": "old.rplan", "overwrite": true }),
        true,
    )
    .unwrap_err();
    assert!(e.contains("rule 5"), "{e}");
    let a = ok(save_done(&mut s, json!({ "plan": "p1" }), true));
    assert_eq!(a["saved"], "old (AI).vplan");
    assert_eq!(std::fs::read(&file).unwrap(), original);
    assert!(save_done(&mut s, json!({ "plan": "p1", "path": "x.json" }), true).is_err());
}

/// #212/AK2, rule 6: only into the folder of the opened plan or a folder released with --allow-dir.
#[test]
fn issue_212_ak2_rule6_only_allowed_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let (plans, elsewhere, released) = (
        tmp.path().join("plans"),
        tmp.path().join("other"),
        tmp.path().join("out"),
    );
    for d in [&plans, &elsewhere, &released] {
        std::fs::create_dir(d).unwrap();
    }
    let (mut s, _) = opened(&plans, "plan.vplan");
    for path in [
        elsewhere.join("x.vplan").display().to_string(),
        "../other/x.vplan".into(),
        "sub/x.vplan".into(),
    ] {
        let e = save_done(&mut s, json!({ "plan": "p1", "path": path }), true).unwrap_err();
        assert!(e.contains("rule 6") || e.contains("does not exist"), "{path}: {e}");
    }
    assert!(files(&elsewhere).is_empty());
    let e = save_done(
        &mut s,
        json!({ "plan": "p1", "path": released.join("x.vplan").display().to_string() }),
        true,
    )
    .unwrap_err();
    assert!(e.contains("rule 6"), "{e}");
    s.allowed.push(std::fs::canonicalize(&released).unwrap());
    let a = ok(save_done(
        &mut s,
        json!({ "plan": "p1", "path": released.join("x.vplan").display().to_string() }),
        true,
    ));
    assert_eq!(a["saved"], "x.vplan");
    // The example plan has no folder of its own: only released folders.
    let mut ex = session();
    assert!(
        super::super::tools::call(&mut ex, "plan_open", &json!({ "example": true }))
            .unwrap()
            .is_ok()
    );
    assert!(save_done(&mut ex, json!({ "plan": "p1" }), true)
        .unwrap_err()
        .contains("--allow-dir"));
    // A link in the folder is not written through.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(elsewhere.join("t.vplan"), plans.join("link.vplan")).unwrap();
        let e = save_done(
            &mut s,
            json!({ "plan": "p1", "path": "link.vplan", "overwrite": true }),
            true,
        )
        .unwrap_err();
        assert!(e.contains("link"), "{e}");
        assert!(files(&elsewhere).is_empty());
    }
}

/// #269/AK4: A new plan (no file) is saved as a new file in a released folder (relative paths there); without a
/// released folder or outside of it nothing is written.
#[test]
fn issue_269_ak4_new_plan_saved_in_a_released_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let (released, elsewhere) = (tmp.path().join("plans"), tmp.path().join("other"));
    std::fs::create_dir(&released).unwrap();
    std::fs::create_dir(&elsewhere).unwrap();
    let mut s = session();
    ok(super::super::tools::call(&mut s, "plan_open", &json!({ "new": true })).unwrap());
    ok(set(
        &mut s,
        json!([{ "path": "household.persons.0.name", "value": "Person 1" }]),
    ));
    // without a released folder: no file and a hint
    let e = save_done(&mut s, json!({ "plan": "p1" }), true).unwrap_err();
    assert!(e.contains("new plan") && e.contains("--allow-dir"), "{e}");
    let e = save_done(
        &mut s,
        json!({ "plan": "p1", "path": elsewhere.join("n.vplan").display().to_string() }),
        true,
    )
    .unwrap_err();
    assert!(e.contains("rule 6"), "{e}");
    s.allowed.push(std::fs::canonicalize(&released).unwrap());
    let e = save_done(
        &mut s,
        json!({ "plan": "p1", "path": elsewhere.join("n.vplan").display().to_string() }),
        true,
    )
    .unwrap_err();
    assert!(e.contains("rule 6"), "{e}");
    assert!(files(&elsewhere).is_empty());
    // relative: into the released folder, a new file; an existing one is not touched
    let a = ok(save_done(&mut s, json!({ "plan": "p1", "path": "Mine.vplan" }), true));
    assert_eq!(a["saved"], "Mine.vplan");
    assert_eq!(files(&released), ["Mine.vplan"]);
    let saved = engine::api::read_plan(&released.join("Mine.vplan")).unwrap();
    assert_eq!(saved["household"]["persons"][0]["name"], "Person 1");
    assert_eq!(saved["wealth"]["stocks"], 0);
    let e = save_done(&mut s, json!({ "plan": "p1", "path": "Mine.vplan" }), true).unwrap_err();
    assert!(e.contains("rule 1"), "{e}");
}

/// #263/AK2: With released folders plan_open reads only inside them (subfolders included); `..`, a linked file
/// and a linked folder leading out are refused, the error names only the file. Without them every path as before.
#[test]
fn issue_263_ak2_plan_open_only_inside_released_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("A"), tmp.path().join("B"));
    std::fs::create_dir_all(a.join("sub")).unwrap();
    std::fs::create_dir(&b).unwrap();
    let example = engine::api::example_plan().to_string();
    for f in [a.join("p.vplan"), a.join("sub").join("p.vplan"), b.join("q.vplan")] {
        std::fs::write(f, &example).unwrap();
    }
    let open = |s: &mut Session, p: &Path| {
        super::super::tools::call(s, "plan_open", &json!({ "path": p.display().to_string() })).unwrap()
    };
    let mut s = session();
    assert!(
        open(&mut s, &b.join("q.vplan")).is_ok(),
        "without --allow-dir every path"
    );
    s.allowed.push(std::fs::canonicalize(&a).unwrap());
    assert!(open(&mut s, &a.join("p.vplan")).is_ok());
    assert!(open(&mut s, &a.join("sub").join("p.vplan")).is_ok());
    let mut refused = vec![
        b.join("q.vplan"),
        a.join("sub").join("..").join("..").join("B").join("q.vplan"),
    ];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(b.join("q.vplan"), a.join("link.vplan")).unwrap();
        std::os::unix::fs::symlink(&b, a.join("out")).unwrap();
        refused.push(a.join("link.vplan"));
        refused.push(a.join("out").join("q.vplan"));
    }
    for p in refused {
        let e = open(&mut s, &p).unwrap_err();
        assert!(
            e.contains("outside the plan folder") && e.contains("--allow-dir"),
            "{e}"
        );
        assert!(!e.contains(&tmp.path().display().to_string()), "{e}");
    }
    let e = open(&mut s, &a.join("none.vplan")).unwrap_err();
    assert_eq!(e, "none.vplan was not found");
}

/// #263: A released folder includes its subfolders for saving as for reading; outside stays refused (rule 6).
#[test]
fn issue_263_ak3_save_into_subfolders_of_a_released_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("A"), tmp.path().join("B"));
    std::fs::create_dir_all(a.join("sub")).unwrap();
    std::fs::create_dir(&b).unwrap();
    let (mut s, _) = opened(&a, "plan.vplan");
    s.allowed.push(std::fs::canonicalize(&a).unwrap());
    let a2 = ok(save_done(&mut s, json!({ "plan": "p1", "path": "sub/x.vplan" }), true));
    assert_eq!(a2["saved"], "x.vplan");
    assert!(a.join("sub").join("x.vplan").is_file());
    let e = save_done(
        &mut s,
        json!({ "plan": "p1", "path": b.join("x.vplan").display().to_string() }),
        true,
    )
    .unwrap_err();
    assert!(e.contains("rule 6"), "{e}");
}

/// #302/AK1: The description of plan_save.path says that a file name alone is enough and that a plan without a file
/// (new or example plan) lands in the first released plan folder.
#[test]
fn issue_302_ak1_save_path_description_names_the_file_name_alone() {
    let save = list().into_iter().find(|t| t["name"] == "plan_save").unwrap();
    let path = save["inputSchema"]["properties"]["path"]["description"]
        .as_str()
        .unwrap();
    for part in [
        "A file name alone is enough",
        "new or example plan",
        "first released plan folder",
        "~/",
    ] {
        assert!(path.contains(part), "{part}: {path}");
    }
    let text = save["description"].as_str().unwrap();
    assert!(
        text.contains("first released plan folder") && text.contains("My plan.vplan"),
        "{text}"
    );
}

/// A session with a staged home folder (`home`) holding the released folder `plans` and the folder `other`, with a
/// new plan opened as p1.
fn with_staged_home(home: &Path) -> Session {
    std::fs::create_dir(home.join("plans")).unwrap();
    std::fs::create_dir(home.join("other")).unwrap();
    let mut s = session();
    s.home = Some(home.to_path_buf());
    s.allowed.push(std::fs::canonicalize(home.join("plans")).unwrap());
    ok(super::super::tools::call(&mut s, "plan_open", &json!({ "new": true })).unwrap());
    s
}

/// #302/AK3, AK5: `~/` at the start of path is the home folder for plan_save and plan_open, as for --allow-dir; a
/// new plan is saved with a `~/` path into a released folder under a staged home folder and opened again. Rule 6
/// still applies afterwards.
#[test]
fn issue_302_ak3_tilde_is_the_home_folder_for_save_and_open() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let mut s = with_staged_home(home);
    let a = ok(save_done(
        &mut s,
        json!({ "plan": "p1", "path": "~/plans/Meine Pension.vplan" }),
        true,
    ));
    assert_eq!(a["saved"], "Meine Pension.vplan");
    assert_eq!(files(&home.join("plans")), ["Meine Pension.vplan"]);
    let o = super::super::tools::call(&mut s, "plan_open", &json!({ "path": "~/plans/Meine Pension.vplan" }))
        .unwrap()
        .unwrap();
    assert_eq!(o.data["file"], "Meine Pension.vplan");
    // rule 6 unchanged: a folder under home that is not released stays refused, nothing is written
    let e = save_done(&mut s, json!({ "plan": "p1", "path": "~/other/x.vplan" }), true).unwrap_err();
    assert!(e.contains("rule 6"), "{e}");
    assert!(files(&home.join("other")).is_empty());
    // only `~/` at the start: elsewhere the tilde is a normal character
    assert_eq!(
        super::super::with_home("a/~/b.vplan", Some(home)),
        Path::new("a/~/b.vplan")
    );
    assert_eq!(super::super::with_home("~/b.vplan", None), Path::new("~/b.vplan"));
    assert_eq!(super::super::with_home("~", Some(home)), home.join(""));
}

/// #302/AK4: If the folder of the target does not exist or is outside the released folders, the message says that
/// a file name alone saves into the plan folder; it names no folder.
#[test]
fn issue_302_ak4_error_names_the_way_out_without_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let mut s = with_staged_home(home);
    for path in [
        "~/Documents/VivaPlan/Meine Pension.vplan".to_string(),
        "~/other/Meine Pension.vplan".to_string(),
        home.join("other").join("Meine Pension.vplan").display().to_string(),
    ] {
        let e = save_done(&mut s, json!({ "plan": "p1", "path": path }), true).unwrap_err();
        assert!(
            e.contains("give only a file name such as `My plan.vplan`: it is saved in the plan folder"),
            "{path}: {e}"
        );
        for folder in ["Documents", "VivaPlan", "other", "plans", &home.display().to_string()] {
            assert!(!e.contains(folder), "{folder} in: {e}");
        }
    }
    // the way out works
    let a = ok(save_done(
        &mut s,
        json!({ "plan": "p1", "path": "Meine Pension.vplan" }),
        true,
    ));
    assert_eq!(a["saved"], "Meine Pension.vplan");
    assert_eq!(files(&home.join("plans")), ["Meine Pension.vplan"]);
}

/// #433/AK1: plan_set, plan_changes, plan_apply and the settings of evaluate name the balances at the simulation start
/// with the start of the plan (MM.YYYY) instead of `{startTxt}`.
#[test]
fn issue_433_ak1_change_texts_name_the_simulation_start() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let a = ok(set(&mut s, json!([{ "path": "pension.pk.capital", "value": 500_000 }])));
    let expected = "Altersguthaben per Simulationsstart (03.2026): 1'000'000 → 500'000";
    assert_eq!(a["changes"][0]["text"], json!(expected));
    // plan_changes lists paths and values without texts
    let c = ok(call(&mut s, "plan_changes", &json!({ "plan": "p1" })));
    assert_eq!(c["changes"][0]["path"], "pension.pk.capital");
    let result = json!({
        "status": "done",
        "set": {},
        "result": { "ranking": [ { "rank": 1, "settings": [
            { "path": "pillar3a.0.balance", "value": 20_000 },
            { "path": "realestate.properties.0.worth", "value": 1_500_000 },
        ] } ] },
    });
    let id = s.add_result("p1", "evaluate", result);
    let a = ok(call(&mut s, "plan_apply", &json!({ "result": id })));
    let texts = a["changes"].to_string();
    assert!(texts.contains("Guthaben per Simulationsstart (03.2026): "), "{texts}");
    assert!(texts.contains("Marktwert per Simulationsstart (03.2026): "), "{texts}");
    let plan = s.plan("p1").unwrap().plan.clone();
    let mut variant = json!({ "settings": [{ "path": "pension.pk.capital", "value": 600_000 }] });
    name_variant("de", &plan, &json!({}), &mut variant, false);
    assert_eq!(
        variant["settings"][0]["text"],
        json!("Altersguthaben per Simulationsstart (03.2026): 600'000")
    );
    assert!(!format!("{a}{c}{variant}").contains("{startTxt}"));
}

/// #436/AK1: plan_set, plan_apply and the settings of evaluate name canton and municipality with the labels of the
/// app and their names, an empty old value as «–».
#[test]
fn issue_436_ak1_place_of_residence_in_the_words_of_the_app() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut s, _) = opened(tmp.path(), "plan.vplan");
    let changes = json!([
        { "path": "taxes.location.canton", "value": "ZH" },
        { "path": "taxes.location.municipality", "value": 261 },
    ]);
    // a plan without a place of residence: the new place as a whole
    let a = ok(set(&mut s, changes));
    let text = a["changes"][0]["text"].as_str().unwrap();
    assert_eq!(text, "Wohnort: – → Kanton: Zürich, Gemeinde: Zürich");
    let a = ok(set(&mut s, json!([{ "path": "taxes.location.canton", "value": "" }])));
    assert_eq!(a["changes"][0]["text"], json!("Kanton: Zürich → –"));
    let a = ok(set(&mut s, json!([{ "path": "taxes.location.canton", "value": "ZH" }])));
    assert_eq!(a["changes"][0]["text"], json!("Kanton: – → Zürich"));
    let result = json!({
        "status": "done",
        "set": {},
        "result": { "ranking": [ { "rank": 1, "settings": [
            { "path": "taxes.location.canton", "value": "BE" },
            { "path": "taxes.location.municipality", "value": 351 },
        ] } ] },
    });
    let id = s.add_result("p1", "evaluate", result);
    let a = ok(call(&mut s, "plan_apply", &json!({ "result": id })));
    let texts = a["changes"].to_string();
    assert!(texts.contains("Gemeinde: Zürich → Bern"), "{texts}");
    assert!(texts.contains("Kanton: Zürich → Bern"), "{texts}");
    let plan = s.plan("p1").unwrap().plan.clone();
    let mut variant = json!({ "settings": [{ "path": "taxes.location.municipality", "value": 261 }] });
    name_variant("de", &plan, &json!({}), &mut variant, false);
    assert_eq!(variant["settings"][0]["text"], json!("Gemeinde: Zürich"));
    for c in a["changes"].as_array().unwrap() {
        assert!(!c["text"].as_str().unwrap().contains("taxes."), "{c}");
    }
}
