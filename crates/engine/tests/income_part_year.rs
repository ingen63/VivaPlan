//! #342: Rows of the earned income entered out of order apply by their date, not by their position in the list. The
//! amounts per month are those the app stores for the amounts per year of the bug report (50 000 from the start up to
//! 06.2026, 56 000 from 06.2026 to the end of the year, 0 from 04.2027).

use engine::model::Plan;
use engine::sim::{SimResult, Simulator};
use serde_json::json;

fn run() -> SimResult {
    let v = json!({
        "project": { "name": "Teiljahr" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1962-03" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2026-01", "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "date", "date": "2028-01" },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "date", "date": "2028-01" },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2028-12", "fixed": true }
        ],
        "pension": {
            "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
            "ahv": { "monthly": 0, "at": "ahv" }
        },
        "flows": {
            "income": { "mode": "timed", "rows": [
                { "from": "start", "value": 10_000 }, { "from": "2027-04", "value": 0 }, { "from": "2026-06", "value": 8_000 }
            ] },
            "spending": 1000
        },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
        "taxes": { "income": [], "wealth": [], "capital": [], "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } }
    });
    let plan: Plan = serde_json::from_value(crate::any_age(v)).expect("plan readable");
    let s = Simulator::new(&plan).expect("plan valid");
    let path = engine::market::fixed_path(&s.fixed, s.start, s.months());
    s.run(&path, true)
}

fn earned(r: &SimResult, year: i32) -> f64 {
    r.records
        .iter()
        .filter(|x| x.month.year() == year)
        .map(|x| x.earned)
        .sum()
}

#[test]
fn issue_342_unsorted_rows_apply_by_date() {
    let r = run();
    // January–May 10 000, June–December 8 000; January–March 2027 still 8 000, from April 0.
    assert!((earned(&r, 2026) - 106_000.0).abs() < 0.5, "2026: {}", earned(&r, 2026));
    assert!((earned(&r, 2027) - 24_000.0).abs() < 0.5, "2027: {}", earned(&r, 2027));
    assert_eq!(earned(&r, 2028), 0.0);
}
