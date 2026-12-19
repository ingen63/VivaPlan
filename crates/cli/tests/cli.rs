//! Interface tests: all command line commands and the local development server.

// #116: memory limit per test process (engine::test_alloc).
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

/// #206: The command line reads the app's data folder; the tests do not see the real one (home folder without data).
fn bin() -> Command {
    with_home(&root().join("target/vivaplan-cli-no-home"))
}

/// #206: Command line with `home` as home folder (HOME, APPDATA; no XDG_DATA_HOME).
fn with_home(home: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vivaplan"));
    c.env("HOME", home)
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .env_remove("XDG_DATA_HOME");
    c
}

/// #206: Data folder of the app below the home folder `home`, as the app determines it per operating system.
fn app_data_in(home: &Path) -> PathBuf {
    let base = if cfg!(target_os = "macos") {
        home.join("Library").join("Application Support")
    } else if cfg!(windows) {
        home.join("AppData").join("Roaming")
    } else {
        home.join(".local").join("share")
    };
    base.join("ch.vivaplan-app.desktop")
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Temporary folder that is deleted when the returned guard is dropped (end of the test).
fn tmp(name: &str) -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::Builder::new()
        .prefix(&format!("vivaplan-cli-{name}-"))
        .tempdir()
        .unwrap();
    let p = d.path().to_path_buf();
    (d, p)
}

fn run(args: &[&str]) -> Output {
    bin().args(args).current_dir(root()).output().unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// Example plan with adjusted returns, as a file.
fn plan_file(dir: &Path, source: &str, extra: impl Fn(&mut serde_json::Value)) -> String {
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root().join("crates/engine/assets/example.vplan")).unwrap())
            .unwrap();
    v["returns"]["source"] = serde_json::json!(source);
    v["returns"]["bootstrap"] = serde_json::json!({ "paths": 200, "block": 12, "seed": 1 });
    v["returns"]["parametric"] = serde_json::json!({ "paths": 50, "mu": 0.07, "sigma": 0.15, "df": 6 });
    extra(&mut v);
    let p = dir.join(format!("{source}.vplan"));
    std::fs::write(&p, v.to_string()).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn usage_and_schema() {
    let o = run(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("Usage"));
    // #61: short form of the disclaimer in one line; #143/AK7: names tax and investment advice
    assert!(text(&o).contains("Model calculation without guarantee. No tax or investment advice. Taxes are estimates."));
    let o = run(&["schema"]);
    assert!(o.status.success());
    let schema: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(schema["properties"]["returns"].is_object());
}

// #93/AK2: `vivaplan --version` prints the workspace version (Cargo.toml, `version = "…"` under `[workspace.package]`).
#[test]
fn version_is_printed() {
    let ws = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let want = ws
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .unwrap()
        .trim_end_matches('"')
        .to_string();
    for flag in ["--version", "-V"] {
        let o = run(&[flag]);
        assert!(o.status.success(), "{flag}");
        assert_eq!(text(&o).trim(), format!("vivaplan {want}"), "{flag}");
    }
}

#[test]
fn run_single_with_outputs() {
    let (_tmp, d) = tmp("single");
    let p = plan_file(&d, "fixed", |_| {});
    let (csv, json) = (d.join("m.csv"), d.join("r.json"));
    let o = run(&[
        "run",
        &p,
        "--events",
        "--csv",
        csv.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("Wealth at the end") && t.contains("Events:") && t.contains("(age "),
        "{t}"
    );
    let rows = std::fs::read_to_string(&csv).unwrap();
    assert!(rows.lines().count() > 300);
    // #143/AK1: the export names the taxes «estimated»; the values stay exact (AK2)
    assert!(
        rows.lines().next().unwrap().ends_with(",spending,taxes_estimated"),
        "{rows}"
    );
    assert!(t.contains("Estimated taxes total:"), "{t}");
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    assert!(r["summary"]["endTotal"].is_number());
}

#[test]
fn run_batches() {
    let (_tmp, d) = tmp("batch");
    for src in ["rolling", "bootstrap", "parametric", "historical"] {
        let p = plan_file(&d, src, |_| {});
        let json = d.join(format!("{src}.json"));
        let o = run(&["run", &p, "--json", json.to_str().unwrap()]);
        let t = text(&o);
        assert!(o.status.success(), "{src}: {t}");
        if src != "historical" {
            assert!(t.contains("runs") && t.contains("percentile"), "{src}: {t}");
            assert!(std::fs::read_to_string(&json).unwrap().contains("successRate"));
        }
    }
}

#[test]
fn validate_and_errors() {
    let (_tmp, d) = tmp("validate");
    let ok = plan_file(&d, "fixed", |_| {});
    let o = run(&["validate", &ok]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("valid"));
    // Without a series and without an investment strategy (#69), the returns for `rolling` are missing.
    let bad = plan_file(&d, "rolling", |v| {
        v["returns"]["series"] = serde_json::Value::Null;
        v["returns"].as_object_mut().unwrap().remove("strategy");
    });
    let o = run(&["validate", &bad]);
    assert!(!o.status.success());
    assert!(text(&o).contains("ERROR"));
    let o = run(&["run", "does-not-exist.vplan"]);
    assert!(!o.status.success());
    assert!(text(&o).contains("Error"));
    let o = run(&["validate"]);
    assert!(text(&o).contains("Project file missing"));
}

#[test]
fn bench_runs_paths() {
    let (_tmp, d) = tmp("bench");
    let p = plan_file(&d, "fixed", |_| {});
    let o = run(&["bench", &p, "--paths", "200"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("200 runs"));
}

#[test]
fn import_legacy_config() {
    let (_tmp, d) = tmp("legacy");
    let out = d.join("legacy.vplan");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/tests/fixtures/legacy_fixed.json");
    let fixtures = fixture.parent().unwrap().to_str().unwrap().to_string();
    let o = run(&[
        "import-legacy",
        fixture.to_str().unwrap(),
        "--start-year",
        "2026",
        "--base",
        &fixtures,
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&["validate", out.to_str().unwrap()]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&["import-legacy", fixture.to_str().unwrap()]);
    assert!(text(&o).contains("--start-year"));
}

#[test]
fn library_import_commands() {
    let (_tmp, lib) = tmp("library");
    let l = lib.to_str().unwrap();
    let o = run(&["library", "--library", l]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("Shiller CHF.csv") && text(&o).contains("CHF"));
    // #94: the original table exists only locally; without it this part is skipped.
    let shiller = root().join("crates/engine/data/quellen/shiller-index.ods");
    if engine::test_resource::DATA.available(shiller.exists()) {
        let o = run(&["import-shiller", shiller.to_str().unwrap(), "--library", l]);
        assert!(o.status.success(), "{}", text(&o));
        assert!(
            text(&o).contains("Written: Shiller CHF + CH-Obligationen.csv"),
            "{}",
            text(&o)
        );
    }
    let cube = root().join("crates/engine/data/quellen/snb-zimoma.csv");
    let o = run(&["import-snb", cube.to_str().unwrap(), "--library", l]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("zimoma imported"));
    let o = run(&["import-snb", "--library", l]);
    assert!(text(&o).contains("SNB file missing"));
    let o = run(&["import-shiller", "--library", l]);
    assert!(text(&o).contains("Shiller file missing"));
}

// ---------- Development server ----------

struct Server(Child, u16);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn server() -> Server {
    let port = 20_000 + (std::process::id() % 20_000) as u16;
    let srv = Server(
        bin()
            .args(["ui-dev", "--port", &port.to_string()])
            .current_dir(root())
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
        port,
    );
    // #83: wait for the state (port open) instead of a fixed delay; up to 30 s, so that a slow runner
    // under coverage measurement can start the server too.
    for _ in 0..600 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return srv;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("development server does not start");
}

fn http(port: u16, method: &str, path: &str, body: &str) -> (String, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    write!(
        s,
        "{method} {path} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    (head.to_string(), body.to_string())
}

#[test]
fn dev_server_serves_ui_and_api() {
    let srv = server();
    let p = srv.1;
    let (h, b) = http(p, "GET", "/", "");
    assert!(h.contains("200") && h.contains("text/html") && b.contains("VivaPlan"));
    for f in ["/app.js", "/charts.js", "/api.js", "/util.js"] {
        let (h, _) = http(p, "GET", f, "");
        assert!(h.contains("text/javascript"), "{f}: {h}");
    }
    let (h, _) = http(p, "GET", "/../Cargo.toml", "");
    assert!(h.contains("404"));
    let (_, plan) = http(p, "POST", "/api/example_plan", "{}");
    let args = format!("{{\"plan\": {plan}}}");
    let (h, b) = http(p, "POST", "/api/validate", &args);
    assert!(h.contains("200") && b.starts_with('['), "{h}");
    let (_, b) = http(p, "POST", "/api/preview", &args);
    assert!(b.contains("\"result\""));
    let (_, b) = http(p, "POST", "/api/run_simulation", &args);
    assert!(b.contains("\"single\"") || b.contains("\"batch\""));
    let args_r = format!("{{\"plan\": {plan}, \"picks\": [[50, 0]]}}");
    let (_, b) = http(p, "POST", "/api/rerun_paths", &args_r);
    assert!(b.contains("\"details\""), "{b}");
    let (_, b) = http(p, "POST", "/api/bench_plan", &args);
    assert!(b.contains("\"usPerRun\"") && b.contains("\"usGenerate\""), "{b}");
    let (_, b) = http(p, "POST", "/api/series_info", r#"{"path": "library:Shiller CHF.csv"}"#);
    assert!(b.contains("\"currency\":\"CHF\""), "{b}");
    let (h, b) = http(p, "POST", "/api/series_info", "{}");
    assert!(h.contains("400") && b.contains("Path missing"));
    let (_, b) = http(p, "POST", "/api/library_list", "{}");
    assert!(b.contains("Shiller USD.csv"));
    let (h, b) = http(p, "POST", "/api/open_plan", "{}");
    assert!(h.contains("400") && b.contains("desktop app"));
}

#[test]
fn optimize_compares_strategies_and_respects_ruin_limit() {
    let (_tmp, d) = tmp("optimize");
    let f = plan_file(&d, "parametric", |_| {});
    let json = d.join("opt.json");
    let o = run(&[
        "optimize",
        &f,
        "--strategy",
        "fixed_rate,guardrails,vpw,endowment",
        "--paths",
        "100",
        "--check-paths",
        "200",
        "--samples",
        "4",
        "--json",
        json.to_str().unwrap(),
    ]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("Starting point") && t.contains("Fixed rate") && t.contains("Guardrails"),
        "{t}"
    );
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    assert_eq!(r.as_array().unwrap().len(), 4);
    for s in r.as_array().unwrap() {
        assert!(s["validated"]["ruin"].as_f64().unwrap() <= 1.0);
        assert!(s["validated"]["median"].as_f64().unwrap() >= 0.0);
    }
    assert!(!run(&["optimize", &f, "--strategy", "nonsense"]).status.success());
    assert!(!run(&["optimize"]).status.success());
}

// slow: runs the optimization twice through the binary (100 search and 200 check paths)
#[test]
fn optimize_uses_saved_settings_and_options_override_them() {
    let (_tmp, d) = tmp("optimize-saved");
    let f = plan_file(&d, "parametric", |p| {
        p["optimization"] = serde_json::json!({
            "maxRuin": 0.02, "ruinAge": 90, "paths": 100, "checkPaths": 200, "samples": 2, "strategies": ["fixed_rate"]
        });
    });
    let t = text(&run(&["optimize", &f]));
    assert!(t.contains("ruin ≤ 2.0 % until age 90"), "{t}");
    assert!(t.contains("Fixed rate") && !t.contains("Guardrails"), "{t}");
    let t = text(&run(&["optimize", &f, "--max-ruin", "8", "--strategy", "vpw"]));
    assert!(
        t.contains("ruin ≤ 8.0 %") && t.contains("VPW") && !t.contains("Fixed rate"),
        "{t}"
    );
}

#[test]
fn optimize_goal_two_needs_a_property_and_is_selectable() {
    let (_tmp, d) = tmp("optimize-goal");
    let settings = serde_json::json!({ "paths": 100, "checkPaths": 100, "samples": 1, "strategies": ["fixed_rate"] });
    let f = plan_file(&d, "parametric", |p| p["optimization"] = settings.clone());
    // Goal 2 with the example plan's property
    let t = text(&run(&["optimize", &f, "--goal", "2", "--min-consumption", "50"]));
    assert!(
        t.contains("Goal 2 “No emergency sale of real estate”") && t.contains("unplanned property sale"),
        "{t}"
    );
    // Invalid goal
    assert!(!run(&["optimize", &f, "--goal", "9"]).status.success());
    // Goal 1 chosen explicitly: as before
    let t = text(&run(&["optimize", &f, "--goal", "1"]));
    assert!(t.contains("Goal: ruin"), "{t}");
    // Without a property: error message
    let g = plan_file(&d, "bootstrap", |p| {
        p["optimization"] = settings.clone();
        p["realestate"]["properties"] = serde_json::json!([]);
    });
    assert!(!run(&["optimize", &g, "--goal", "2"]).status.success());
}

// #144/AK3: `run` and `validate` reject a file from a newer version (non-zero exit code, message with the
// format id); the current and the old format id and a file without one calculate as before.
#[test]
fn issue_144_ak3_cli_rejects_an_unknown_format() {
    let (_tmp, d) = tmp("format");
    let newer = plan_file(&d, "fixed", |v| v["format"] = serde_json::json!("vivaplan/2"));
    for cmd in ["run", "validate"] {
        let o = run(&[cmd, &newer]);
        assert!(!o.status.success(), "{cmd}: {}", text(&o));
        assert!(
            text(&o).contains("The file has the format “vivaplan/2”. It requires a newer version of VivaPlan"),
            "{cmd}: {}",
            text(&o)
        );
    }
    for format in [Some("vivaplan/1"), Some("pensionsplaner/1"), None] {
        let ok = plan_file(&d, "fixed", |v| match format {
            Some(f) => v["format"] = serde_json::json!(f),
            None => {
                v.as_object_mut().unwrap().remove("format");
            }
        });
        let o = run(&["validate", &ok]);
        assert!(o.status.success(), "{format:?}: {}", text(&o));
    }
}

// #196/AK7: `run` and `optimize` calculate with the switch «Immobilien nie verkaufen» from the file.
#[test]
fn issue_196_ak7_cli_uses_never_sell_from_the_file() {
    let (_tmp, d) = tmp("never-sell");
    let settings = serde_json::json!({ "paths": 100, "checkPaths": 100, "samples": 1, "strategies": ["fixed_rate"] });
    let file = |source: &str, on: bool| {
        let s = settings.clone();
        let p = plan_file(&d, source, move |p| {
            p["optimization"] = s.clone();
            p["realestate"]["neverSell"] = serde_json::json!(on);
        });
        let to = d.join(format!("{source}-{on}.vplan"));
        std::fs::rename(&p, &to).unwrap();
        to.to_string_lossy().into_owned()
    };
    // run: without the switch the house is sold, with it there is no sale and the wealth is depleted.
    let off = text(&run(&["run", &file("fixed", false), "--events"]));
    assert!(
        off.contains("Emergency sale Haus") || off.contains("Sale Haus"),
        "{off}"
    );
    let on = text(&run(&["run", &file("fixed", true), "--events"]));
    assert!(!on.contains("Sale Haus") && !on.contains("Emergency sale"), "{on}");
    assert!(
        on.contains("Wealth depleted") && on.contains("“Never sell properties” is switched on"),
        "{on}"
    );
    // optimize: no run with an emergency sale.
    let share = |on: bool| {
        let json = d.join(format!("opt-{on}.json"));
        let o = run(&["optimize", &file("parametric", on), "--json", json.to_str().unwrap()]);
        assert!(o.status.success(), "{}", text(&o));
        let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
        r[0]["validated"]["emergencyShare"].as_f64().unwrap()
    };
    assert!(share(false) > 0.0);
    assert_eq!(share(true), 0.0);
}

// #197/AK4: `optimize --compare` compares the strategies with the plan's values without search, on the plan's paths;
// `--property both` shows every strategy twice.
#[test]
fn issue_197_ak4_cli_compare_without_optimization() {
    let (_tmp, d) = tmp("compare");
    let f = plan_file(&d, "parametric", |_| {});
    let json = d.join("compare.json");
    let o = run(&[
        "optimize",
        "--compare",
        &f,
        "--strategy",
        "standard,guardrails",
        "--property",
        "both",
        "--json",
        json.to_str().unwrap(),
    ]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("Comparison of strategies without optimization") && t.contains("50 paths (as in run)"),
        "{t}"
    );
    assert!(
        t.contains("Guardrails (as planned)") && t.contains("Guardrails (never sell properties)"),
        "{t}"
    );
    assert!(
        t.contains("End wealth") && t.contains("Plan values") && !t.contains("Optimization"),
        "{t}"
    );
    // #205/AK1: the share of months at the floor (or «–») per strategy
    assert!(t.contains("At floor"), "{t}");
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    let list = r.as_array().unwrap();
    assert_eq!(list.len(), 4);
    for s in list {
        assert_eq!(s["evaluations"], 1);
        assert_eq!(s["validated"]["endTotal"].as_array().unwrap().len(), 5);
    }
    assert_eq!(list.iter().filter(|s| s["neverSell"] == true).count(), 2);
    assert!(!run(&["optimize", &f, "--compare", "--property", "x"]).status.success());
}

// #199/AK4: `run` reports the runs with an unaffordable mortgage renewed in full (never sell) in the report and in
// the JSON; without the switch the line and the field are missing (#199/AK5).
#[test]
fn issue_199_ak4_cli_reports_unaffordable_renewals() {
    let (_tmp, d) = tmp("unaffordable");
    let report = |on: bool| {
        let p = plan_file(&d, "bootstrap", |p| {
            p["realestate"]["neverSell"] = serde_json::json!(on)
        });
        let json = d.join(format!("run-{on}.json"));
        let o = run(&["run", &p, "--json", json.to_str().unwrap()]);
        assert!(o.status.success(), "{}", text(&o));
        let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
        (text(&o), r)
    };
    let (t, r) = report(true);
    let n = r["unaffordableRenewalRuns"].as_u64().unwrap();
    assert!(n > 0, "{r}");
    assert!(
        t.contains(&format!(
            "Unaffordable mortgage renewed in full (never sell) in {n} runs ("
        )),
        "{t}"
    );
    let (t, r) = report(false);
    assert!(r.get("unaffordableRenewalRuns").is_none(), "{r}");
    assert!(!t.contains("Unaffordable"), "{t}");
}

// #199/AK4: the report of a single run names the renewals kept only because of «Immobilien nie verkaufen».
#[test]
fn issue_199_ak4_cli_single_run_reports_unaffordable_renewals() {
    let (_tmp, d) = tmp("unaffordable-single");
    let p = plan_file(&d, "fixed", |p| {
        p["realestate"]["neverSell"] = serde_json::json!(true);
        p["returns"]["fixed"]["stocks"] = serde_json::json!(-0.05);
    });
    let json = d.join("r.json");
    let o = run(&["run", &p, "--json", json.to_str().unwrap()]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    let n = r["summary"]["unaffordableRenewals"].as_u64().unwrap();
    assert!(
        t.contains(&format!("Unaffordable renewals kept:   {n} (never sell)")),
        "{t}"
    );
}

// #204/AK1: `optimize` and `optimize --compare` list floor and ceiling with the plan value for VPW and endowment.
#[test]
fn issue_204_ak1_cli_lists_the_limits_for_vpw_and_endowment() {
    let (_tmp, d) = tmp("limits");
    let f = plan_file(&d, "parametric", |p| {
        p["withdrawal"]["floor"] = serde_json::json!(0.8);
        p["withdrawal"]["ceiling"] = serde_json::json!(1.25);
    });
    let limits = "Floor of living expenses 80.0 %, Ceiling of living expenses 125.0 %";
    let o = run(&["optimize", "--compare", &f, "--strategy", "vpw,endowment"]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert_eq!(t.matches(limits).count(), 2, "{t}");
    let o = run(&[
        "optimize",
        &f,
        "--strategy",
        "vpw,endowment",
        "--paths",
        "50",
        "--check-paths",
        "50",
        "--samples",
        "2",
    ]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert_eq!(t.matches(&format!("fixed: {limits}")).count(), 2, "{t}");
}

fn stdout_json(o: &Output) -> serde_json::Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", text(o)))
}

// #207/AK1: `run`, `optimize`, `validate` and `bench` print with `--json` a fixed format on the standard output (and
// nothing else there); `--json <file.json>` still saves the detailed result.
#[test]
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_207_ak1_json_on_standard_output() {
    let (_tmp, d) = tmp("json-out");
    let fixed = plan_file(&d, "fixed", |_| {});
    let o = run(&["run", &fixed, "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v = stdout_json(&o);
    assert_eq!(v["format"], "vivaplan-run/1");
    assert!(v["single"]["years"]["rows"].as_array().unwrap().len() > 30);
    // #281/AK5: the yearly values carry the taxable income of the tax year directly before the taxes
    let columns: Vec<&str> = v["single"]["years"]["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    let col = columns.iter().position(|c| *c == "taxableIncome").expect("#281/AK5");
    assert_eq!(columns[col + 1], "taxes");
    // `--json` in front of the plan is a switch, not a file name
    let v = stdout_json(&run(&["run", "--json", &fixed]));
    assert_eq!(v["format"], "vivaplan-run/1");
    let boot = plan_file(&d, "bootstrap", |_| {});
    let v = stdout_json(&run(&["run", &boot, "--json"]));
    assert_eq!(v["batch"]["runs"], 200);

    let o = run(&["validate", &fixed, "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(
        stdout_json(&o),
        serde_json::json!({ "format": "vivaplan-validate/1", "valid": true, "issues": [] })
    );
    let bad = plan_file(&d, "historical", |v| v["taxes"]["multiplier"] = serde_json::json!(-1));
    let o = run(&["validate", "--json", &bad]);
    assert!(!o.status.success());
    let v = stdout_json(&o);
    assert_eq!(v["valid"], false);
    assert_eq!(v["issues"][0]["field"], "taxes.multiplier");

    let o = run(&["bench", &fixed, "--paths", "100", "--json"]);
    let v = stdout_json(&o);
    assert_eq!(v["format"], "vivaplan-bench/1");
    assert_eq!(v["runs"], 100);
    assert!(v["usPerRun"].as_f64().unwrap() > 0.0);

    let param = plan_file(&d, "parametric", |_| {});
    let o = run(&[
        "optimize",
        &param,
        "--strategy",
        "fixed_rate",
        "--paths",
        "50",
        "--check-paths",
        "50",
        "--samples",
        "2",
        "--json",
    ]);
    let v = stdout_json(&o);
    assert_eq!(v["format"], "vivaplan-optimize/1");
    assert_eq!(v["outcomes"].as_array().unwrap().len(), 1);
    assert!(v["outcomes"][0]["validated"]["ruin"].is_number());

    // A run that fails: the error in the format and a failure exit code.
    let broken = d.join("broken.vplan");
    let mut p: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&fixed).unwrap()).unwrap();
    p["milestones"][1]["person"] = serde_json::json!("Z");
    std::fs::write(&broken, p.to_string()).unwrap();
    let o = run(&["run", broken.to_str().unwrap(), "--json"]);
    assert!(!o.status.success());
    assert!(stdout_json(&o)["error"]["text"].is_string());
}

// #207/AK2, AK3: `set` changes values by field path into a new file next to the plan; on an error nothing is written.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_207_ak2_ak3_set_writes_a_new_file() {
    let (_tmp, d) = tmp("set");
    let p = plan_file(&d, "fixed", |_| {});
    let before = std::fs::read_to_string(&p).unwrap();
    let o = run(&["set", &p, "wealth.stockShare@retire=0.4", "project.name=Neu"]);
    assert!(o.status.success(), "{}", text(&o));
    let first = d.join("fixed-1.vplan");
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), first.to_str().unwrap());
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&first).unwrap()).unwrap();
    assert_eq!(v["project"]["name"], "Neu");
    assert_eq!(
        v["wealth"]["stockShare"]["rows"][1],
        serde_json::json!({ "from": "retire", "value": 0.4 })
    );
    assert_eq!(std::fs::read_to_string(&p).unwrap(), before);
    // The next free number, never overwriting
    let o = run(&["set", &p, "wealth.cash=1"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(d.join("fixed-2.vplan").exists());

    // AK2: unknown path or wrong type: messages, no file
    let o = run(&[
        "set",
        &p,
        "wealth.cash=2",
        "wealth.stockShar=0.5",
        "wealth.bonds=\"viel\"",
    ]);
    let t = text(&o);
    assert!(!o.status.success());
    assert!(
        t.contains("Unknown field path “wealth.stockShar”") && t.contains("expected number"),
        "{t}"
    );
    assert!(t.contains("No change made"), "{t}");
    assert!(!d.join("fixed-3.vplan").exists());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), before);
    let o = run(&["set", &p]);
    assert!(text(&o).contains("Changes missing"), "{}", text(&o));

    // AK3: `-o` to an existing file only with `--overwrite`, after a backup
    let out = first.to_str().unwrap();
    let o = run(&["set", &p, "wealth.cash=3", "-o", out]);
    assert!(!o.status.success());
    assert!(text(&o).contains("--overwrite"), "{}", text(&o));
    let old_first = std::fs::read_to_string(&first).unwrap();
    let o = run(&["set", &p, "wealth.cash=3", "-o", out, "--overwrite"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(std::fs::read_to_string(d.join("fixed-1.vplan.bak")).unwrap(), old_first);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&first).unwrap()).unwrap();
    assert_eq!(v["wealth"]["cash"], 3);
    // `--overwrite` without `-o` replaces the plan itself, after a backup
    let o = run(&["set", &p, "wealth.cash=4", "--overwrite"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(std::fs::read_to_string(format!("{p}.bak")).unwrap(), before);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(v["wealth"]["cash"], 4);
    // A new file without `-o` does not need `--overwrite`; a new `-o` file neither
    let fresh = d.join("fresh.vplan");
    let o = run(&["set", &p, "wealth.cash=5", "-o", fresh.to_str().unwrap()]);
    assert!(o.status.success() && fresh.exists(), "{}", text(&o));
    // The validation of the changed plan is shown as notes; the file is written all the same.
    let o = run(&["set", &p, "taxes.multiplier=-1"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("ERROR [taxes]"), "{}", text(&o));
}

// #236/AK5: The CLI knows the switch «Erwerbseinkommen endet mit dem Bezug der Pensionskasse»: schema, `set`,
// `validate` (no warning about earned income after the payout) and `run`.
#[test]
fn issue_236_ak5_cli_knows_the_income_end_switch() {
    let o = run(&["schema"]);
    let schema = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(schema.matches("incomeEndsAtRetirement").count(), 2, "flows and partner");
    let (_tmp, d) = tmp("income-end");
    // income 10'000 also after the payout: warning
    let p = plan_file(&d, "fixed", |v| v["flows"]["income"] = serde_json::json!(10_000));
    let o = run(&["validate", &p]);
    assert!(text(&o).contains("earned income is still 10'000"), "{}", text(&o));
    let o = run(&["set", &p, "flows.incomeEndsAtRetirement=true"]);
    assert!(o.status.success(), "{}", text(&o));
    let on = d.join("fixed-1.vplan");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&on).unwrap()).unwrap();
    assert_eq!(v["flows"]["incomeEndsAtRetirement"], true);
    let o = run(&["validate", on.to_str().unwrap()]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!text(&o).contains("earned income is still"), "{}", text(&o));
    let o = run(&["run", on.to_str().unwrap()]);
    assert!(o.status.success(), "{}", text(&o));
}

// #207/AK4: `diff` lists per difference the field path, the old and the new value.
#[test]
fn issue_207_ak4_diff_of_two_plans() {
    let (_tmp, d) = tmp("diff");
    let p = plan_file(&d, "fixed", |_| {});
    let o = run(&["set", &p, "household.persons.0.name=Max", "withdrawal.floor=0.8"]);
    assert!(o.status.success(), "{}", text(&o));
    let q = d.join("fixed-1.vplan");
    let o = run(&["diff", &p, q.to_str().unwrap()]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        "household.persons.0.name: \"Erika Muster\" → \"Max\"\nwithdrawal.floor: 0 → 0.8\n"
    );
    let v = stdout_json(&run(&["diff", &p, q.to_str().unwrap(), "--json"]));
    assert_eq!(v["format"], "vivaplan-diff/1");
    assert_eq!(
        v["changes"][1],
        serde_json::json!({ "path": "withdrawal.floor", "old": 0, "new": 0.8 })
    );
    let o = run(&["diff", &p, &p]);
    assert!(text(&o).contains("No differences."));
    let o = run(&["diff", &p]);
    assert!(!o.status.success());
    assert!(text(&o).contains("Two project files expected"));
}

// #214/AK6: `run --metric <json>` (several times, also a list) with the values in `--json` and in the report; over the
// whole duration from retirement median and P10 of real consumption equal those of `optimize --compare` (#214/AK4).
#[test]
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_214_ak6_run_with_metrics() {
    let (_tmp, d) = tmp("metric");
    let f = plan_file(&d, "parametric", |v| {
        v["withdrawal"]["strategy"] = serde_json::json!("guardrails")
    });
    let list = serde_json::json!([
        consumption_value("median", None, 0.5),
        consumption_value("p10", None, 0.1),
        { "name": "ruin85", "quantity": "depleted", "window": { "toAge": 85 }, "reduce": "any",
          "aggregate": { "kind": "probability" } }
    ])
    .to_string();
    let first15 = consumption_value("median15", Some(15), 0.5).to_string();
    let o = run(&["run", &f, "--metric", &first15, "--json", "--metric", &list]);
    assert!(o.status.success(), "{}", text(&o));
    let v = stdout_json(&o);
    let m = v["metrics"].as_array().expect("metrics");
    let names: Vec<&str> = m.iter().map(|x| x["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["median15", "median", "p10", "ruin85"]);
    assert_eq!(m[0]["values"], 50 * 15);
    assert_eq!(m[3]["values"], 50);
    assert!(m[3]["stdError"].is_number() && m[3]["value"].is_number());
    assert_eq!(m[0]["metric"]["window"]["years"], 15);
    assert_eq!(v["batch"]["runs"], 50, "the result of run stays");

    // Same as the comparison of the strategies on the plan's paths.
    let json = d.join("compare.json");
    let o = run(&[
        "optimize",
        "--compare",
        &f,
        "--strategy",
        "guardrails",
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    assert_eq!(m[1]["value"], r[0]["validated"]["median"]);
    assert_eq!(m[2]["value"], r[0]["validated"]["p10"]);

    // Report without --json
    let o = run(&["run", &f, "--metric", &first15]);
    let t = text(&o);
    assert!(
        o.status.success() && t.contains("Metrics:") && t.contains("median15"),
        "{t}"
    );

    // Errors: invalid JSON, unknown building block, empty window
    let o = run(&["run", &f, "--metric", "{"]);
    assert!(!o.status.success() && text(&o).contains("--metric {"), "{}", text(&o));
    let o = run(&["run", &f, "--metric"]);
    assert!(
        !o.status.success() && text(&o).contains("--metric needs"),
        "{}",
        text(&o)
    );
    let bad = r#"[{"quantity": "total", "reduce": "atEnd", "aggregate": {"kind": "mean"}, "window": {"fromAge": 200}},
        {"quantity": "x", "reduce": "sum", "aggregate": {"kind": "mean"}}]"#;
    let o = run(&["run", &f, "--json", "--metric", bad]);
    assert!(!o.status.success());
    let e = &stdout_json(&o)["error"];
    assert_eq!(e["code"], "plan_errors");
    assert_eq!(
        e["params"]["errors"].as_array().unwrap().len(),
        1,
        "parse errors first: {e}"
    );
    let bad = r#"{"quantity": "total", "reduce": "atEnd", "aggregate": {"kind": "mean"}, "window": {"fromAge": 200}}"#;
    let o = run(&["run", &f, "--metric", bad]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("Metric #1: the window contains no month"),
        "{}",
        text(&o)
    );
}

fn consumption_value(name: &str, years: Option<u32>, q: f64) -> serde_json::Value {
    let mut window = serde_json::json!({ "from": "retirement" });
    if let Some(y) = years {
        window["years"] = serde_json::json!(y);
    }
    serde_json::json!({ "name": name, "quantity": "consumption", "real": true, "window": window,
        "reduce": "annualSums", "aggregate": { "kind": "quantile", "q": q } })
}

/// #216: The example of the issue as an experiment file (30 variants).
fn experiment_file(dir: &Path, budget: serde_json::Value, vary: Option<serde_json::Value>) -> String {
    let vary = vary.unwrap_or_else(|| {
        serde_json::json!([
            { "path": "wealth.stockShare@start", "values": [0.4, 0.6, 0.8] },
            { "path": "wealth.stockShare@retire", "values": [0.3, 0.5] },
            { "group": [
                { "set": { "withdrawal.strategy": "fixed_rate" },
                  "vary": [ { "path": "withdrawal.fixedRate.rate", "values": [0.03, 0.04, 0.05] } ] },
                { "set": { "withdrawal.strategy": "endowment", "withdrawal.endowment": { "rate": 0.04, "smoothing": 0.5 } },
                  "vary": [ { "path": "withdrawal.endowment.rate", "values": [0.03, 0.04] } ] }
            ] }
        ])
    });
    let exp = serde_json::json!({
        "vary": vary,
        "metrics": [
            { "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } },
            { "name": "cons15", "quantity": "consumption", "real": true,
              "window": { "from": "retirement", "years": 15 }, "reduce": "annualSums", "aggregate": { "kind": "mean" } }
        ],
        "constraints": [ { "metric": "ruin", "op": "le", "value": 0.02 } ],
        "objective": { "maximize": "cons15" },
        "budget": budget
    });
    let p = dir.join("experiment.json");
    std::fs::write(&p, exp.to_string()).unwrap();
    p.to_string_lossy().into_owned()
}

/// #216/AK9: `vivaplan evaluate <plan> <experiment.json> [--json]`; the output stays below 20'000 characters.
#[test]
fn issue_216_ak9_evaluate_json_and_text() {
    let (_tmp, d) = tmp("evaluate");
    let f = plan_file(&d, "parametric", |_| {});
    let e = experiment_file(&d, serde_json::json!({ "paths": 60, "confirmPaths": 120 }), None);
    let o = run(&["evaluate", &f, &e, "--json", "--yes"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(o.stdout.len() < 20_000, "{}", o.stdout.len());
    let v = stdout_json(&o);
    assert_eq!(v["status"], "done");
    assert_eq!(v["result"]["variants"], 30);
    assert_eq!(v["result"]["ranking"].as_array().unwrap().len(), 5);
    assert_eq!(v["result"]["experiment"]["confirm"], true, "--yes confirms");
    assert!(v["estimate"]["seconds"].is_null(), "with confirmation not measured");
    assert!(v["result"]["ranking"][0]["confirm"]["figures"].is_array());

    let o = run(&["evaluate", &f, &e]);
    assert!(o.status.success(), "{}", text(&o));
    let t = text(&o);
    assert!(t.contains("Experiment: 30 variants") && t.contains("confirmed:"), "{t}");
    assert!(t.len() < 20_000);

    // An invalid experiment: messages, nothing computed, error code.
    let bad = d.join("bad.json");
    std::fs::write(
        &bad,
        r#"{"vary": [{"path": "wealth.stockShar", "values": [1]}], "metrics": []}"#,
    )
    .unwrap();
    let o = run(&["evaluate", &f, bad.to_str().unwrap(), "--json"]);
    assert!(!o.status.success());
    let v = stdout_json(&o);
    assert_eq!(v["status"], "invalid");
    assert_eq!(v["errors"][0]["params"]["path"], "vary[0].values[0]");
}

/// #216/AK7: From an estimated 60 s the command line stops with the estimate and computes only with `--yes`.
#[test]
fn issue_216_ak7_evaluate_stops_without_yes() {
    let (_tmp, d) = tmp("evaluate-long");
    let f = plan_file(&d, "parametric", |_| {});
    let vary = serde_json::json!([ { "path": "flows.spending", "range": [3000, 12495, 5] } ]);
    let e = experiment_file(&d, serde_json::json!({ "paths": 10000, "top": 1 }), Some(vary));
    let o = run(&["evaluate", &f, &e]);
    assert!(!o.status.success(), "{}", text(&o));
    let t = text(&o);
    assert!(t.contains("Estimate: 1900 variants") && t.contains("--yes"), "{t}");
}

/// #219/AK4: `describe` as text and JSON under 20 000 characters, the whole catalog and every section; a section alone
/// holds only itself.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_219_ak4_describe_small_and_in_sections() {
    let o = run(&["describe"]);
    assert!(o.status.success(), "{}", text(&o));
    let t = String::from_utf8(o.stdout).unwrap();
    assert!(t.chars().count() < 20_000, "{}", t.chars().count());
    for s in [
        "## fields",
        "## series",
        "## state",
        "## metrics",
        "## experiment",
        "## examples",
        "## performance",
    ] {
        assert!(t.contains(s), "{s}");
    }
    assert!(
        t.contains("µs per run") && t.contains("stockShare: series|curve, share, 0..1"),
        "{t}"
    );
    let o = run(&["describe", "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stdout).chars().count() < 20_000);
    let v = stdout_json(&o);
    assert_eq!(v["format"], "vivaplan-describe/1");
    assert!(v["performance"]["usPerRun"].as_f64().is_some_and(|u| u > 0.0), "{v}");

    for s in [
        "fields",
        "series",
        "state",
        "metrics",
        "experiment",
        "examples",
        "limits",
    ] {
        let o = run(&["describe", s]);
        assert!(o.status.success(), "{}", text(&o));
        let t = String::from_utf8(o.stdout).unwrap();
        assert!(t.chars().count() < 20_000, "{s}: {}", t.chars().count());
        assert_eq!(t.matches("\n## ").count(), 1, "{s}: {t}");
        assert!(t.contains(&format!("## {s}")), "{s}");
        let o = run(&["describe", s, "--json"]);
        assert!(String::from_utf8_lossy(&o.stdout).chars().count() < 20_000, "{s}");
        let v = stdout_json(&o);
        assert!(v.get(s).is_some() && v.get("performance").is_none(), "{s}");
    }
    // The fields with their meaning only in the section.
    let o = run(&["describe", "fields"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("upper: number, share, 0..1 – Upper guardrail"));

    let o = run(&["describe", "nothing"]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("Unknown section nothing; sections: fields"),
        "{}",
        text(&o)
    );
    let o = run(&["describe", "fields", "state"]);
    assert!(!o.status.success());
}

/// #219/AK1: The microseconds per run on the given plan (`--plan`), otherwise on the example plan.
#[test]
fn issue_219_ak1_describe_measures_the_given_plan() {
    let (_tmp, d) = tmp("describe");
    let f = plan_file(&d, "parametric", |_| {});
    let o = run(&["describe", "performance", "--plan", &f, "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    let v = stdout_json(&o);
    assert_eq!(v["performance"]["plan"], "given");
    assert!(v["performance"]["usPerRun"].as_f64().is_some_and(|u| u > 0.0), "{v}");
    let o = run(&["describe", "performance"]);
    let t = text(&o);
    assert!(t.contains("Measured on the example plan in"), "{t}");
    let o = run(&["describe", "--plan", "missing.vplan"]);
    assert!(!o.status.success());
}

/// #219/AK3: An example of the catalog runs with `vivaplan evaluate` on the example plan.
#[test]
fn issue_219_ak3_example_runs_with_evaluate() {
    let (_tmp, d) = tmp("describe-example");
    let o = run(&["describe", "examples", "--json"]);
    let v = stdout_json(&o);
    let ex = v["examples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == "lumpSum")
        .expect("example lumpSum");
    let e = d.join("lump.json");
    std::fs::write(&e, ex["experiment"].to_string()).unwrap();
    let plan = root().join("crates/engine/assets/example.vplan");
    let o = run(&["evaluate", plan.to_str().unwrap(), e.to_str().unwrap(), "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    let r = stdout_json(&o);
    assert_eq!(r["status"], "done");
    assert_eq!(r["result"]["variants"], 3);
}

/// #206: Fixed format of `run --json` from a command.
fn run_json(c: &mut Command) -> (serde_json::Value, String) {
    let o = c.current_dir(root()).output().unwrap();
    (stdout_json(&o), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// #206: Example plan with bootstrap paths, 3a contributions of 7000 and without its own affordability (the settings
/// count, #233).
fn plan_206(dir: &Path) -> String {
    plan_file(dir, "bootstrap", |v| {
        v["pillar3a"][0]["contribution"] = serde_json::json!(7000);
        v["realestate"].as_object_mut().unwrap().remove("affordability");
    })
}

/// #206: Data folder with settings `settings` and optionally the series `file` in «Zeitreihen».
fn data_folder(dir: &Path, settings: &str, file: Option<&str>) {
    std::fs::create_dir_all(dir.join("Zeitreihen")).unwrap();
    std::fs::write(dir.join("einstellungen.json"), settings).unwrap();
    if let Some(f) = file {
        std::fs::copy(
            root().join("crates/engine/data/Shiller CHF.csv"),
            dir.join("Zeitreihen").join(f),
        )
        .unwrap();
    }
}

// #206/AK2: Without --library and --data-dir the command line takes the app's data folder (settings and library);
// --data-dir overrides it.
#[test]
fn issue_206_ak2_data_folder_of_the_app_and_data_dir() {
    let (_tmp, d) = tmp("206-ak2");
    let home = d.join("home");
    data_folder(&app_data_in(&home), r#"{"limits": {"pillar3aMax": 2000}}"#, None);
    let plan = plan_206(&d);
    // The limit of the app's settings applies: the contribution of 7000 is too high.
    let (v, _) = run_json(with_home(&home).args(["run", &plan, "--json"]));
    assert_eq!(
        v["error"]["params"]["errors"][0]["code"], "pillar3a_contribution_range",
        "{v}"
    );
    let o = with_home(&home)
        .args(["validate", &plan])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(!o.status.success() && text(&o).contains("2'000"), "{}", text(&o));
    // --data-dir with other settings overrides the app's data folder.
    let other = d.join("other");
    data_folder(&other, r#"{"limits": {"pillar3aMax": 7000}}"#, None);
    let (v, err) = run_json(with_home(&home).args(["run", &plan, "--json", "--data-dir", other.to_str().unwrap()]));
    assert!(v["error"].is_null(), "{v}");
    assert_eq!(v["batch"]["runs"], 200);
    assert!(!err.contains("Note"), "{err}");
    // A given data folder that does not exist is an error.
    let o = run(&["run", &plan, "--data-dir", d.join("missing").to_str().unwrap()]);
    assert!(
        !o.status.success() && text(&o).contains("Data folder not found"),
        "{}",
        text(&o)
    );
}

// #206/AK3: Limits and affordability of the settings work as in the app: the result equals the engine's result for the
// plan as the user interface sends it (limits and affordability added, api.js).
#[test]
fn issue_206_ak3_settings_give_the_same_result_as_in_the_app() {
    let (_tmp, d) = tmp("206-ak3");
    let plan = plan_206(&d);
    let dir = d.join("data");
    data_folder(
        &dir,
        r#"{"limits": {"pillar3aMax": 7000, "pkMin": 55}, "affordability": {"sustainability": 0.2}}"#,
        None,
    );
    let (cli, _) = run_json(bin().args(["run", &plan, "--json", "--data-dir", dir.to_str().unwrap()]));
    // The plan as the app sends it to the engine.
    let mut ui: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&plan).unwrap()).unwrap();
    let mut limits = serde_json::to_value(engine::settings::Limits::default()).unwrap();
    limits["pillar3aMax"] = serde_json::json!(7000);
    limits["pkMin"] = serde_json::json!(55);
    ui["limits"] = limits;
    let mut afford = serde_json::to_value(engine::model::Affordability::default()).unwrap();
    afford["sustainability"] = serde_json::json!(0.2);
    ui["realestate"]["affordability"] = afford;
    let app = serde_json::to_value(engine::api::run_report(&ui, &d, None)).unwrap();
    assert!(cli["error"].is_null(), "{cli}");
    assert_eq!(cli["batch"]["successRate"], app["batch"]["successRate"]);
    assert_eq!(cli["batch"]["percentiles"], app["batch"]["percentiles"]);
    // The settings change the result (otherwise the comparison would prove nothing).
    let (default, _) = run_json(bin().args(["run", &plan, "--json"]));
    assert_ne!(default["batch"]["percentiles"], cli["batch"]["percentiles"]);
}

// #206/AK4: A series imported in the app (`library:<file>`) works on the command line without further options.
#[test]
fn issue_206_ak4_series_of_the_app_library() {
    let (_tmp, d) = tmp("206-ak4");
    let home = d.join("home");
    data_folder(&app_data_in(&home), "{}", Some("Imported.csv"));
    let plan = plan_file(&d, "bootstrap", |v| {
        v["returns"]["series"] = serde_json::json!("library:Imported.csv")
    });
    let (v, _) = run_json(with_home(&home).args(["run", &plan, "--json"]));
    assert!(v["error"].is_null(), "{v}");
    assert_eq!(v["batch"]["runs"], 200);
    // Without the app's data folder the series is unknown.
    let (v, _) = run_json(bin().args(["run", &plan, "--json"]));
    assert!(v["error"]["text"].as_str().unwrap().contains("Imported.csv"), "{v}");
}

// #206/AK5: Without the data folder the command line calculates with the built-in series and the default limits and
// says so once.
#[test]
fn issue_206_ak5_without_data_folder_builtin_series_and_one_note() {
    let (_tmp, d) = tmp("206-ak5");
    let plan = plan_file(&d, "bootstrap", |_| {});
    let metric = consumption_value("median", None, 0.5).to_string();
    let o = run(&["run", &plan, "--metric", &metric]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert_eq!(t.matches("data folder of the app not found").count(), 1, "{t}");
    assert!(t.contains("built-in series and the default limits"), "{t}");
    // Same result as with an empty data folder (default limits, shipped series).
    let empty = d.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let (a, err) = run_json(bin().args(["run", &plan, "--json"]));
    assert!(err.contains("not found"), "{err}");
    let (b, err) = run_json(bin().args(["run", &plan, "--json", "--data-dir", empty.to_str().unwrap()]));
    assert!(err.is_empty(), "{err}");
    assert_eq!(a["batch"], b["batch"]);
}

/// #409/AK7: `vivaplan validate` shows the warning «contributions after the pension fund payout» in the words of the app
/// (payout month, amount), without a message key or field path. Example plan: payout at 58 = 06.2028.
#[test]
fn issue_409_ak7_validate_warns_about_contributions_after_payout() {
    let (_tmp, d) = tmp("pk-contribution");
    let plan = plan_file(&d, "fixed", |v| {
        v["pension"]["pk"]["contribution"] = serde_json::json!({ "mode": "timed",
            "rows": [ { "from": "start", "value": 1000 }, { "from": "retire", "value": 1500 } ] });
    });
    let o = run(&["validate", &plan]);
    let t = text(&o);
    assert!(
        t.contains("After the pension fund payout (06.2028), pension fund contributions are still 1'500 per month"),
        "{t}"
    );
    assert!(
        !t.contains("pk_contribution_after_pk") && !t.contains("pk.contribution"),
        "{t}"
    );
}

/// #424/AK5: The command line computes with Switzerland (Pictet): run (historical and Monte Carlo, bootstrap), the
/// comparison of strategies and the optimization.
// slow: runs the binary six times
#[test]
fn issue_424_ak5_cli_runs_compares_and_optimizes_with_pictet() {
    let (_tmp, d) = tmp("pictet");
    let pictet = |v: &mut serde_json::Value| {
        v["returns"]["strategy"] = serde_json::json!({ "stocks": "chPictet", "bonds": "chPictet" });
    };
    let end_total = |f: &str, src: &str| {
        let json = d.join(format!("{src}.json"));
        let o = run(&["run", f, "--json", json.to_str().unwrap()]);
        assert!(o.status.success(), "{src}: {}", text(&o));
        let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
        r.to_string()
    };
    for src in ["historical", "bootstrap"] {
        // The same plan with Switzerland (JST) gives another result: the run computes with Pictet.
        let jst = end_total(
            &plan_file(&d, src, |v| {
                v["returns"]["strategy"] = serde_json::json!({ "stocks": "chJst", "bonds": "ch" });
            }),
            src,
        );
        let with_pictet = end_total(&plan_file(&d, src, pictet), src);
        assert_ne!(with_pictet, jst, "{src}");
    }
    let f = plan_file(&d, "bootstrap", pictet);
    let o = run(&["optimize", "--compare", &f, "--strategy", "standard,guardrails"]);
    assert!(o.status.success(), "{}", text(&o));
    let json = d.join("opt.json");
    let o = run(&[
        "optimize",
        &f,
        "--strategy",
        "fixed_rate",
        "--paths",
        "50",
        "--check-paths",
        "50",
        "--samples",
        "2",
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let r: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    assert!(r[0]["validated"]["median"].as_f64().unwrap() >= 0.0);
}

/// #435/AK1: `validate` (text and `--json`) rejects a historical start before the series of the plan.
#[test]
fn issue_435_ak1_validate_rejects_start_outside_the_series() {
    let (_tmp, d) = tmp("start-outside");
    let bad = plan_file(&d, "historical", |v| {
        v["returns"]["startDate"] = serde_json::json!("1800-01")
    });
    let o = run(&["validate", &bad]);
    assert!(!o.status.success());
    assert!(text(&o).contains("ERROR") && text(&o).contains("1800"), "{}", text(&o));
    let v = stdout_json(&run(&["validate", "--json", &bad]));
    assert_eq!(v["valid"], false);
    let fields: Vec<_> = v["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["field"].clone())
        .collect();
    assert!(fields.contains(&serde_json::json!("returns.startDate")), "{v}");
}

/// Line with a number of four or more digits without thousands separator right before « CHF», if any (#442).
fn bare_amount_before_chf(text: &str) -> Option<&str> {
    text.lines().find(|l| {
        l.match_indices(" CHF")
            .any(|(i, _)| l[..i].chars().rev().take_while(char::is_ascii_digit).count() >= 4)
    })
}

/// #442/AK1, AK2: `vivaplan run --events` writes the amounts of the events with thousands separator (2'116'961 CHF);
/// months stay MM.YYYY.
#[test]
fn issue_442_ak1_run_events_amounts_with_separator() {
    let (_tmp, d) = tmp("442-events");
    let p = plan_file(&d, "fixed", |_| {});
    let o = run(&["run", &p, "--events"]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    let events = t.split("Events:").nth(1).expect("events");
    assert_eq!(bare_amount_before_chf(events), None, "{events}");
    let grouped = events
        .lines()
        .filter(|l| {
            l.contains(" CHF")
                && l.split(" CHF")
                    .any(|s| s.rsplit(' ').next().unwrap_or("").contains('\''))
        })
        .count();
    assert!(grouped >= 3, "{events}");
    // AK2: the month of each event stays MM.YYYY, the age without separator
    for l in events.lines().filter(|l| l.contains("(age ")) {
        let month = l.trim_start().split(' ').next().unwrap();
        assert!(
            month.len() == 7 && month.as_bytes()[2] == b'.' && !month.contains('\''),
            "{l}"
        );
    }
}

/// #442/AK3: `vivaplan run` with many paths names the percentiles with English ordinal numbers.
#[test]
fn issue_442_ak3_run_percentiles_with_ordinals() {
    let (_tmp, d) = tmp("442-percentiles");
    let p = plan_file(&d, "bootstrap", |_| {});
    let o = run(&["run", &p]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    for want in [
        "  1st percentile",
        "  5th percentile",
        " 50th percentile",
        " 99th percentile",
        "200 runs",
    ] {
        assert!(t.contains(want), "{want}: {t}");
    }
    assert!(!t.contains("1th") && !t.contains(" 1 runs"), "{t}");
}

/// #488/AK2: `vivaplan validate` names the hint «AHV pension of 0» as a note; the plan stays valid.
#[test]
fn issue_488_ak2_validate_names_the_zero_ahv_pension() {
    let (_tmp, d) = tmp("488-ahv-zero");
    let p = plan_file(&d, "fixed", |v| v["pension"]["ahv"]["monthly"] = serde_json::json!(0));
    let o = run(&["validate", &p]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(
        t.contains("Note    [pension] AHV pension per month: 0 although the AHV pension starts within the simulation."),
        "{t}"
    );
    assert_eq!(t.matches("AHV pension per month: 0").count(), 1, "{t}");
    let p = plan_file(&d, "fixed", |_| {});
    assert!(!text(&run(&["validate", &p])).contains("AHV pension per month: 0"));
}
