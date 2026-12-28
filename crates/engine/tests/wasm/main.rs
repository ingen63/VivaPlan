//! #496: The engine as WebAssembly module (`crates/web`) answers like the native one. The module runs in Node
//! (`host.mjs`), without files and with a clock only from outside, like in the browser. #497: also in parts.
//!
//! Run with `make wasm`, which builds the module first; not part of `make test` (`test = false` in `Cargo.toml`).

#[allow(dead_code, reason = "only the calls of the table are used here")]
#[path = "../command_sweep.rs"]
mod command_sweep;
#[path = "../golden.rs"]
mod golden;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use engine::{dispatch, library};
use serde_json::{json, Value};

/// Open age limits for the golden plans, as in `tests/all.rs`.
pub fn any_age(mut v: Value) -> Value {
    v["limits"] = json!({ "ahvMin": 0, "ahvMax": 130, "pkMin": 0, "pkMax": 130 });
    v
}

fn module() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), |d| root.join(d));
    let file = target.join("wasm32-unknown-unknown/release/vivaplan_web.wasm");
    assert!(file.is_file(), "{}: mit `make wasm` bauen", file.display());
    file
}

/// Imports of the module and its answers to the requests, all in one instance.
fn run_module(clock: Value, requests: &[Value]) -> (Vec<String>, Vec<Value>) {
    let host = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wasm/host.mjs");
    let mut node = Command::new("node")
        .arg(host)
        .arg(module())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node startet");
    let input = json!({ "clock": clock, "requests": requests }).to_string();
    node.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = node.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", out.status);
    let text = String::from_utf8(out.stdout).unwrap();
    let mut lines = text.lines();
    let imports = serde_json::from_str(lines.next().unwrap()).unwrap();
    let answers: Vec<Value> = lines.map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(answers.len(), requests.len());
    (imports, answers)
}

fn ask(requests: &[Value]) -> Vec<Value> {
    run_module(Value::Null, requests).1
}

/// Without running times and without the folder of the data library, which the module does not have.
fn comparable(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.remove("elapsedMs");
            o.values_mut().for_each(comparable);
        }
        Value::Array(a) => a.iter_mut().for_each(comparable),
        _ => {}
    }
}

fn differences(wasm: &Value, native: &Value) -> Vec<String> {
    let mut d = vec![];
    golden::diff("", wasm, native, &mut d);
    d.truncate(5);
    d
}

/// #496/AK1, AK3: Every compute command of `ipc-commands.json` answers without a crash and like the native engine with
/// a data folder (measured values: the same fields).
#[test]
fn issue_496_ak1_every_compute_command_answers_like_native() {
    let folder = tempfile::tempdir().unwrap();
    let samples = command_sweep::samples();
    let table = command_sweep::table();
    let requests: Vec<Value> = samples
        .iter()
        .map(|(cmd, args)| json!({ "cmd": cmd, "args": args }))
        .collect();
    let answers = ask(&requests);
    assert!(answers.len() >= 20);
    for (i, ((cmd, args), answer)) in samples.iter().zip(answers).enumerate() {
        let mut wasm = answer.get("ok").unwrap_or_else(|| panic!("{cmd}: {answer}")).clone();
        let mut native = dispatch::call(cmd, args, folder.path(), Path::new("/")).unwrap();
        if cmd == "library_list" {
            assert_eq!(wasm["dir"], "");
            native["dir"] = json!("");
        }
        if table["compute"][i]["compare"] == "keys" {
            let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
            assert_eq!(keys(&wasm), keys(&native), "{cmd}");
            continue;
        }
        comparable(&mut wasm);
        comparable(&mut native);
        assert_eq!(differences(&wasm, &native), [""; 0], "{cmd}");
        if cmd == "run_simulation" || cmd == "preview" {
            assert!(wasm["error"].is_null(), "{cmd}: {}", wasm["error"]);
        }
    }
}

/// #496/AK2: The golden plans give the numbers of the golden files, with the tolerance of the golden tests.
#[test]
fn issue_496_ak2_golden_plans_give_the_stored_numbers() {
    let cases = golden::cases();
    let requests: Vec<Value> = cases
        .iter()
        .map(|(_, plan)| json!({ "cmd": "run_simulation", "args": { "plan": plan } }))
        .collect();
    for ((name, _), answer) in cases.iter().zip(ask(&requests)) {
        let out = answer.get("ok").unwrap_or_else(|| panic!("{name}: {answer}")).clone();
        assert!(out["error"].is_null(), "{name}: {}", out["error"]);
        let d = differences(&golden::condensed(out), &golden::stored(name));
        assert_eq!(d, [""; 0], "{name}");
    }
}

/// #496/AK3: Every bundled series computes a historical course without a data folder, with the numbers of the native
/// engine.
#[test]
fn issue_496_ak3_bundled_series_compute_without_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    library::seed(folder.path()).unwrap();
    let (_, plan) = golden::cases().swap_remove(5);
    let requests: Vec<Value> = library::BUILTIN
        .iter()
        .map(|(file, _)| {
            let mut plan = plan.clone();
            plan["returns"]["series"] = json!(format!("library:{file}"));
            plan["returns"]["startDate"] = json!("1990-01"); // within all series
            json!({ "cmd": "run_simulation", "args": { "plan": plan } })
        })
        .collect();
    for (request, answer) in requests.iter().zip(ask(&requests)) {
        let series = &request["args"]["plan"]["returns"]["series"];
        let native = dispatch::call("run_simulation", &request["args"], folder.path(), Path::new("/")).unwrap();
        assert!(
            answer["ok"]["single"].is_object(),
            "{series}: {}",
            answer["ok"]["error"]
        );
        let d = differences(&golden::condensed(answer["ok"].clone()), &golden::condensed(native));
        assert_eq!(d, [""; 0], "{series}");
    }
}

/// #496/AK4: Current month and running time come from the page.
#[test]
fn issue_496_ak4_clock_of_the_page() {
    let plan = golden::cases().swap_remove(0).1;
    let clock = json!({ "epochMs": 1_941_000_000_000_u64, "stepMs": 7 }); // 2031-07-05
    let requests = [
        json!({ "cmd": "blank_plan", "args": {} }),
        json!({ "cmd": "blank_plan", "args": { "start": "2030-02" } }),
        json!({ "cmd": "run_simulation", "args": { "plan": plan } }),
    ];
    let (_, answers) = run_module(clock, &requests);
    assert_eq!(answers[0]["ok"]["milestones"][0]["date"], "2031-07");
    assert_eq!(answers[1]["ok"]["milestones"][0]["date"], "2030-02");
    assert_eq!(answers[2]["ok"]["elapsedMs"], 7.0);
}

/// #496/AK5: A missing series of one's own gives the existing messages, and the module goes on answering.
#[test]
fn issue_496_ak5_missing_own_series_is_a_message() {
    let (_, plan) = golden::cases().swap_remove(5);
    let run = |series: &str| {
        let mut plan = plan.clone();
        plan["returns"]["series"] = json!(series);
        json!({ "cmd": "run_simulation", "args": { "plan": plan } })
    };
    let info = |series: &str| json!({ "cmd": "series_info", "args": { "path": series, "planPath": null } });
    let (own, file) = ("library:Eigene.csv", "eigene.csv");
    let answers = ask(&[
        run(own),
        run(file),
        info(own),
        info(file),
        run("library:Shiller CHF.csv"),
    ]);
    let codes: Vec<&Value> = [
        &answers[0]["ok"]["error"],
        &answers[1]["ok"]["error"],
        &answers[2]["error"],
        &answers[3]["error"],
    ]
    .map(|e| &e["code"])
    .to_vec();
    assert_eq!(
        codes,
        [
            "library_unknown",
            "series_unreadable",
            "library_unknown",
            "series_unreadable"
        ]
    );
    assert!(answers[4]["ok"]["error"].is_null());
}

/// #503/AK1, AK2: A series of the user's own comes with the request and gives the numbers of the native engine with the
/// same file in its data library; without its text the message names the file.
#[test]
fn issue_503_ak1_own_series_computes_like_native() {
    let folder = tempfile::tempdir().unwrap();
    let text = library::BUILTIN[0].1.replacen("0.0", "0.01", 2000); // changed, so that no bundled series fits
    std::fs::write(folder.path().join("Eigene.csv"), &text).unwrap();
    let (_, mut plan) = golden::cases().swap_remove(5);
    plan["returns"]["series"] = json!("library:Eigene.csv");
    let args = json!({ "plan": plan });
    let request = |series: Value| json!({ "cmd": "run_simulation", "args": args, "series": series });
    let answers = ask(&[
        request(json!({ "library:Eigene.csv": text })),
        request(json!({ "library:Eigene.csv": null })),
    ]);
    let mut wasm = answers[0]["ok"].clone();
    let mut native = dispatch::call("run_simulation", &args, folder.path(), Path::new("/")).unwrap();
    assert!(native["error"].is_null(), "{}", native["error"]);
    comparable(&mut wasm);
    comparable(&mut native);
    assert_eq!(differences(&wasm, &native), [""; 0]);
    let error = &answers[1]["ok"]["error"];
    assert_eq!(
        (&error["code"], &error["params"]["file"]),
        (&json!("library_unknown"), &json!("Eigene.csv"))
    );
}

/// #496/AK6: The module can reach nothing but the clock, the progress (#498) and the panic text of the page.
#[test]
fn issue_496_ak6_module_imports_only_clock_and_log() {
    let (mut imports, _) = run_module(Value::Null, &[]);
    imports.sort();
    assert_eq!(
        imports,
        [
            "host.epoch_ms",
            "host.log",
            "host.now_ms",
            "host.preparing",
            "host.progress"
        ]
    );
}

/// #497/AK1, AK2, AK3: Computed in parts, each in an instance of its own, the module gives the answer it gives undivided,
/// to the last digit.
#[test]
fn issue_497_ak1_parts_in_several_instances_give_the_undivided_answer() {
    let plan = |source: &str| {
        let mut p = engine::api::example_plan();
        p["returns"]["source"] = json!(source);
        p["returns"]["series"] = json!("library:Shiller CHF.csv");
        for key in ["bootstrap", "parametric"] {
            p["returns"][key]["paths"] = json!(1000);
        }
        p["scenarios"] = json!({ "sweeps": [] });
        p
    };
    let mut varied = plan("bootstrap");
    varied["scenarios"]["sweeps"] = json!([{ "param": "wealth.stockShare", "from": 0.4, "to": 0.6, "step": 0.1 }]);
    let search = json!({ "strategies": ["standard", "fixed_rate"], "paths": 100, "checkPaths": 200, "samples": 3 });
    let requests = [
        json!({ "cmd": "run_simulation", "args": { "plan": plan("bootstrap") } }),
        json!({ "cmd": "run_simulation", "args": { "plan": plan("parametric") } }),
        json!({ "cmd": "run_simulation", "args": { "plan": plan("rolling") } }),
        json!({ "cmd": "run_simulation", "args": { "plan": plan("fixed") } }),
        json!({ "cmd": "run_simulation", "args": { "plan": varied } }),
        json!({ "cmd": "rerun_paths", "args": { "plan": plan("bootstrap"), "picks": [[0, 7], [50, 999]] } }),
        json!({ "cmd": "optimize", "args": { "plan": plan("parametric"), "request": search } }),
    ];
    let counts = [1, 3, 8];
    let all: Vec<Value> = requests
        .iter()
        .flat_map(|r| {
            let divided = counts.map(|n| {
                let mut r = r.clone();
                r["parts"] = json!(n);
                r
            });
            std::iter::once(r.clone()).chain(divided)
        })
        .collect();
    let mut answers = ask(&all);
    answers.iter_mut().for_each(comparable);
    for (request, answers) in requests.iter().zip(answers.chunks(1 + counts.len())) {
        let name = format!("{} {}", request["cmd"], request["args"]["plan"]["returns"]["source"]);
        let whole = &answers[0];
        assert!(whole["ok"].is_object() && whole["ok"]["error"].is_null(), "{name}");
        for (divided, n) in answers[1..].iter().zip(counts) {
            assert!(divided == whole, "{name}: {n} parts differ");
        }
    }
}

/// #498/AK4: The module reports its progress while it computes, also with a single strategy (which only one worker
/// computes).
#[test]
fn issue_498_ak4_progress_during_the_computation() {
    let mut plan = engine::api::example_plan();
    plan["returns"]["source"] = json!("bootstrap");
    plan["returns"]["bootstrap"]["paths"] = json!(500);
    plan["scenarios"] = json!({ "sweeps": [] });
    let search = json!({ "strategies": ["fixed_rate"], "paths": 200, "checkPaths": 200, "samples": 3 });
    let answers = ask(&[
        json!({ "cmd": "run_simulation", "args": { "plan": plan, "jobId": 1 }, "progress": true }),
        json!({ "cmd": "optimize", "args": { "plan": plan, "request": search, "jobId": 2 }, "progress": true }),
    ]);
    let steps = |i: usize| -> Vec<[f64; 2]> { serde_json::from_value(answers[i]["steps"].clone()).unwrap() };
    for (i, runs) in [(0, 500.0), (1, 1000.0)] {
        let steps = steps(i);
        assert!(steps.len() >= 50, "{i}: {} steps", steps.len());
        assert!(steps.windows(2).all(|w| w[1][0] > w[0][0]), "{i}: counts up");
        assert!(steps.iter().all(|s| s[1] >= 500.0), "{i}: total known");
        assert!(steps.last().unwrap()[0] >= runs, "{i}: {:?}", steps.last());
    }
    // The optimization first generates its return paths (search and check); this is reported too.
    let prepared: Vec<[f64; 2]> = serde_json::from_value(answers[1]["prepared"].clone()).unwrap();
    assert!(prepared.len() >= 200, "{} steps", prepared.len());
    assert_eq!(prepared.last(), Some(&[200.0, 200.0]));
    for w in prepared.windows(2) {
        assert!(
            w[1][0] > w[0][0] || w[0][0] == w[0][1],
            "a preparation ends before the next one: {w:?}"
        );
    }
}
