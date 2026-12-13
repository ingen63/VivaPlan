//! #435: The validation rejects a historical start outside the series like the computation does.

use std::path::Path;

use engine::validate::{Issue, Severity};
use engine::{api, batch, dispatch, market, sim::Simulator};
use serde_json::{json, Value};

/// Monthly series from 01.1970 to 12.1971 (invented values).
fn series_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut csv = String::from("Date,Stocks,Bonds,Inflation\n");
    for k in 0..24 {
        csv += &format!("{}-{:02},0.004,0.001,0.0005\n", 1970 + k / 12, k % 12 + 1);
    }
    std::fs::write(dir.path().join("r.csv"), csv).unwrap();
    dir
}

fn plan(source: &str, start: &str) -> Value {
    crate::any_age(json!({
        "project": { "name": "Test" },
        "household": { "persons": [ { "id": "A", "name": "Anna", "birth": "1965-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01" },
            { "id": "retire", "name": "Pensionierung", "kind": "date", "date": "2040-01" },
            { "id": "ahv", "name": "AHV", "kind": "date", "date": "2040-01" },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2031-12" }
        ],
        "pension": {
            "pk": { "capital": 100_000, "at": "retire", "lumpsum": 0.5, "conversion": 0.05 },
            "ahv": { "monthly": 2_000, "at": "ahv" }
        },
        "flows": { "income": 5_000, "spending": 4_000 },
        "wealth": { "stocks": 1_000, "bonds": 1_000, "cash": 1_000, "stockShare": 0.5, "reserveMonths": 3 },
        "returns": {
            "source": source, "series": "r.csv", "startDate": start,
            "fixed": { "stocks": 0.04, "bonds": 0.01, "inflation": 0.01 }
        },
        "taxes": { "income": [], "wealth": [], "capital": [] }
    }))
}

fn start_errors(issues: &[Issue]) -> Vec<&Issue> {
    issues
        .iter()
        .filter(|i| i.severity == Severity::Error && i.field.as_deref() == Some("returns.startDate"))
        .collect()
}

/// Does the computation accept the start? Same series and paths as a run.
fn computation_accepts(v: &Value, dir: &Path) -> bool {
    let p: engine::model::Plan = serde_json::from_value(v.clone()).unwrap();
    let sim = Simulator::new(&p).unwrap();
    let ds = batch::load_series(&p, dir, None).unwrap();
    batch::market_paths(&p, &sim, ds.as_ref()).is_ok()
}

/// #435/AK1: Start 01.1960 before a series from 01.1970: error at the start date that names the period.
#[test]
fn issue_435_ak1_start_before_series_is_an_error_with_the_period() {
    let dir = series_dir();
    let v = plan("historical", "1960-01");
    assert!(
        start_errors(&api::validate(&v)).is_empty(),
        "the plain validation loads no series"
    );
    let issues = api::validate_with_data(&v, dir.path(), None);
    let errs = start_errors(&issues);
    assert_eq!(errs.len(), 1, "{issues:?}");
    assert_eq!(errs[0].section, "returns");
    let text = errs[0].message.text();
    assert!(
        text.contains("1960") && text.contains("1970") && text.contains("1971"),
        "{text}"
    );
    // the same message as the computation
    let p: engine::model::Plan = serde_json::from_value(v).unwrap();
    let sim = Simulator::new(&p).unwrap();
    let ds = batch::load_series(&p, dir.path(), None).unwrap();
    let e = batch::market_paths(&p, &sim, ds.as_ref()).err().unwrap();
    assert_eq!(e.message().text(), text);
}

/// #435/AK1: The editor (preview), the dispatcher (MCP `plan_validate`) and the command line get the message too.
#[test]
fn issue_435_ak1_preview_and_dispatcher_report_the_start() {
    let dir = series_dir();
    let v = plan("historical", "1972-01");
    let out = api::preview(&v, dir.path(), None);
    assert_eq!(start_errors(&out.issues).len(), 1, "{:?}", out.issues);
    let file = dir.path().join("plan.vplan");
    let args = json!({ "plan": v, "path": file.to_str().unwrap() });
    let answer = dispatch::call("validate", &args, dir.path(), Path::new("/")).unwrap();
    let fields: Vec<_> = answer
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["field"].as_str())
        .collect();
    assert!(fields.contains(&"returns.startDate"), "{answer}");
}

/// #435/AK2: First and last month of the series are valid; validation and computation decide alike at the edges.
#[test]
fn issue_435_ak2_edges_decided_alike() {
    let dir = series_dir();
    for (start, valid) in [
        ("1969-12", false),
        ("1970-01", true),
        ("1971-12", true),
        ("1972-01", false),
    ] {
        let v = plan("historical", start);
        let validation = start_errors(&api::validate_with_data(&v, dir.path(), None)).is_empty();
        assert_eq!(validation, valid, "validation at {start}");
        assert_eq!(computation_accepts(&v, dir.path()), valid, "computation at {start}");
    }
    // annual series (1956–2024): January of the first and December of the last year
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for (start, valid) in [
        ("1955-12", false),
        ("1956-01", true),
        ("2024-12", true),
        ("2025-01", false),
    ] {
        let mut v = plan("historical", start);
        v["returns"]["series"] = json!("renditen-muster.csv");
        let validation = start_errors(&api::validate_with_data(&v, &fixtures, None)).is_empty();
        assert_eq!(validation, valid, "validation at {start}");
        assert_eq!(computation_accepts(&v, &fixtures), valid, "computation at {start}");
    }
}

/// #435/AK2: The computation decides with the shared function.
#[test]
fn issue_435_ak2_shared_check_names_series_and_period() {
    let dir = series_dir();
    let ds = market::DataSet::load_csv(&dir.path().join("r.csv")).unwrap();
    assert!(market::check_historical_start(&ds, ds.first).is_ok());
    assert!(market::check_historical_start(&ds, ds.last()).is_ok());
    assert!(market::check_historical_start(&ds, ds.first.plus(-1)).is_err());
    assert!(market::check_historical_start(&ds, ds.last().plus(1)).is_err());
}

/// #435/AK3: A series that cannot be loaded adds no message and does not crash.
#[test]
fn issue_435_ak3_unloadable_series_adds_nothing() {
    let dir = series_dir();
    for series in ["library:fehlt.csv", "fehlt.csv"] {
        let mut v = plan("historical", "1960-01");
        v["returns"]["series"] = json!(series);
        let plain = api::validate(&v);
        let with_data = api::validate_with_data(&v, dir.path(), Some(dir.path()));
        assert_eq!(with_data.len(), plain.len(), "{series}: {with_data:?}");
    }
    // an unreadable plan: only the messages of the plain validation
    let broken = json!({ "returns": 5 });
    assert_eq!(
        api::validate_with_data(&broken, dir.path(), None).len(),
        api::validate(&broken).len()
    );
}

/// #435/AK4: With all start dates (rolling) the start date gives no error; the computation runs all starts.
#[test]
fn issue_435_ak4_rolling_ignores_the_start_date() {
    let dir = series_dir();
    let mut v = plan("rolling", "1900-01");
    v["milestones"][3]["date"] = json!("2030-06");
    assert!(start_errors(&api::validate_with_data(&v, dir.path(), None)).is_empty());
    let p: engine::model::Plan = serde_json::from_value(v).unwrap();
    let sim = Simulator::new(&p).unwrap();
    let ds = batch::load_series(&p, dir.path(), None).unwrap().unwrap();
    let paths = batch::market_paths(&p, &sim, Some(&ds)).unwrap();
    assert_eq!(paths.len(), market::rolling_starts(&ds, sim.start, sim.months()).len());
}
