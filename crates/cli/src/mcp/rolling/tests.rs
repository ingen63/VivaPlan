use super::*;

/// #446/AK3: 49 runs get the note about the overlap, 50 runs do not; both name runs and period as MM.YYYY.
#[test]
fn issue_446_ak3_overlap_note_below_50_runs() {
    let few = note(49, &json!("1871-01"), &json!("2023-12"));
    assert_eq!(few["runs"], 49);
    assert_eq!(few["period"], json!({ "from": "01.1871", "to": "12.2023" }));
    assert!(few["overlap"].as_str().unwrap().contains("overlap strongly"), "{few}");
    let enough = note(50, &json!("1871-01"), &json!("2023-12"));
    assert!(enough.get("overlap").is_none(), "{enough}");
    assert!(enough["text"].as_str().unwrap().contains("50 runs"), "{enough}");
}

/// #446/AK3: Only `rolling` gets the information; the series is the file or the investment strategy.
#[test]
fn issue_446_ak3_only_rolling_and_series_reference() {
    let run = json!({ "batch": { "summary": { "runs": 60 } } });
    assert!(info(None, &json!({ "returns": { "source": "bootstrap" } }), None, &run).is_none());
    assert_eq!(
        series_ref(&json!({ "returns": { "series": "library:x.csv" } })).as_deref(),
        Some("library:x.csv")
    );
    assert_eq!(
        series_ref(&json!({ "returns": { "strategy": { "a": 1 } } })).as_deref(),
        Some("strategy:{\"a\":1}")
    );
    assert_eq!(runs(&json!({ "scenarios": { "results": [{ "runs": 7 }] } })), Some(7));
}

fn session() -> crate::mcp::session::Session {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    crate::mcp::session::Session::new(
        crate::AppData {
            library: Some(lib),
            settings: serde_json::Map::new(),
        },
        false,
    )
}

fn run(s: &mut crate::mcp::session::Session) -> Value {
    use crate::mcp::compute;
    let p = compute::prepare(s, "simulation_run", &json!({ "plan": "p1", "confirm": true })).unwrap();
    let out = compute::compute(&p, compute::next_job());
    compute::finish(s, p, out).unwrap().data
}

/// The example plan, open as p1.
fn example() -> crate::mcp::session::Session {
    let mut s = session();
    crate::mcp::tools::call(&mut s, "plan_open", &json!({ "example": true }))
        .expect("known tool")
        .unwrap();
    s
}

/// The example plan with «Alle historischen Startzeitpunkte» and an end `years` calendar years after the start year (the
/// bundled series of the example covers 1900 to 2020, so 72 years give 50 runs, 73 years 49).
fn rolling_runs(years: i32) -> Value {
    let mut s = example();
    let plan = &mut s.plans[0].plan;
    plan["returns"]["source"] = json!("rolling");
    plan["household"]["persons"][0]["birth"] = json!("1985-06");
    let milestones = plan["milestones"].as_array_mut().unwrap();
    let start: i32 = milestones.iter().find(|m| m["id"] == "start").unwrap()["date"]
        .as_str()
        .unwrap()[..4]
        .parse()
        .unwrap();
    let end = milestones.iter_mut().find(|m| m["id"] == "end").unwrap();
    *end = json!({ "id": "end", "kind": "date", "date": format!("{}-12", start + years - 1), "fixed": true });
    run(&mut s)["rolling"].clone()
}

/// #446/AK3: simulation_run with rolling names runs and period; 49 runs with the note about the overlap, 50 without.
// slow: computes the example plan 99 times over 72 years
#[test]
fn issue_446_ak3_simulation_run_rolling_49_and_50_runs() {
    let few = rolling_runs(73);
    assert_eq!(few["runs"], 49, "{few}");
    assert_eq!(few["period"], json!({ "from": "01.1900", "to": "12.2020" }), "{few}");
    assert!(few.get("overlap").is_some(), "{few}");
    let enough = rolling_runs(72);
    assert_eq!(enough["runs"], 50, "{enough}");
    assert!(enough.get("overlap").is_none(), "{enough}");
    assert!(
        enough["text"].as_str().unwrap().contains("from 01.1900 to 12.2020"),
        "{enough}"
    );
}

/// #446/AK2: The single run of the example plan (fixed returns) names its emergency sale and forced repayments with
/// the month as MM.YYYY in the verdict; without properties there is no such sentence.
// slow: computes the example plan
#[test]
fn issue_446_ak2_single_run_names_emergency_sale_and_forced_repayments() {
    let mut s = example();
    assert_eq!(s.plans[0].plan["returns"]["source"], "fixed");
    let a = run(&mut s);
    let verdict = a["verdict"].as_str().unwrap();
    // #449/AK10: the answer counts the emergencies; their kinds and months from the digest of the engine
    let stored = s.result(a["result"].as_str().unwrap()).unwrap().result.clone();
    let digest = s.call("digest", &json!({ "result": stored }), None).unwrap();
    let list = digest["emergencies"].as_array().unwrap();
    assert_eq!(a["digest"]["emergencies"], list.len(), "{a}");
    assert!(list.iter().any(|e| e["kind"] == "emergencySale"), "{a}");
    assert!(list.iter().any(|e| e["kind"] == "forcedRepayment"), "{a}");
    for e in list {
        let shown = crate::mcp::tools::month(&e["month"]);
        assert!(shown.len() == 7 && shown.as_bytes()[2] == b'.', "{shown}");
        let what = if e["kind"] == "emergencySale" {
            "emergency sale of a property"
        } else {
            "forced mortgage repayment (lump sum at a renewal)"
        };
        assert!(verdict.contains(&format!("{what} in {shown}")), "{verdict}");
    }
    assert!(a.get("rolling").is_none(), "{a}");

    let mut s = example();
    s.plans[0].plan["realestate"]["properties"] = json!([]);
    let a = run(&mut s);
    assert!(a["digest"].get("emergencies").is_none(), "{a}");
    assert!(!a["verdict"].as_str().unwrap().contains("Not planned"), "{a}");
}
