//! #396: Shared courses (`tests/fixtures/series-cases.json`) against `resolve::Curve`. The same cases run in the user
//! interface (`e2e/unit/series-parity.test.js`, `seriesValueAt`), which shows values of courses in the editor.

use engine::model::{Plan, Series};
use engine::resolve::{Curve, Resolver};
use engine::time::YearMonth;
use serde_json::Value;
use std::path::Path;

fn cases() -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/series-cases.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["cases"].as_array().unwrap().clone()
}

#[test]
fn issue_396_ak2_engine_computes_the_shared_series_cases() {
    let plan: Plan = serde_json::from_str(include_str!("../assets/new.vplan")).unwrap();
    let r = Resolver::new(&plan).unwrap();
    let cases = cases();
    assert!(cases.len() >= 8);
    for c in cases {
        let s: Series = serde_json::from_value(c["series"].clone()).unwrap();
        let curve = Curve::compile(&s, &r).unwrap();
        for (m, want) in c["at"].as_object().unwrap() {
            let got = curve.at(m.parse::<YearMonth>().unwrap());
            let want = want.as_f64().unwrap();
            assert!(
                (got - want).abs() < 1e-9,
                "{}: {m} gives {got}, expected {want}",
                c["name"]
            );
        }
    }
}
