//! #406: Uncovered shortfall instead of negative wealth: yearly values and digest (presentation only; the computation
//! stays the same).

use std::path::{Path, PathBuf};

use engine::api;
use serde_json::{json, Value};

use crate::plan_builder::PlanBuilder;

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// Wealth 100 000 in cash, spending 150 000 per year (12 500 per month), return and inflation 0, two years.
fn short_plan() -> Value {
    PlanBuilder::new("Fehlbetrag")
        .dates("2030-01", "2030-01", "2031-12")
        .wealth(0, 0, 100_000, 1, 0)
        .flows(0, 12_500)
        .build()
}

/// Answer of `run` as the user interface receives it (through JSON text).
fn result(plan: &Value) -> Value {
    let out = api::run(plan, &library(), Some(&library()));
    assert!(out.error.is_none(), "{:?}", out.error);
    serde_json::from_str(&serde_json::to_string(&out).unwrap()).unwrap()
}

/// #406/AK1: The example of the issue: end of year 1 the shortfall is 50 000, end of year 2 200 000 (cumulated,
/// positive), nominal and real alike (inflation 0); 0 while nothing is missing.
#[test]
fn issue_406_ak1_cumulated_shortfall_per_year() {
    let res = result(&short_plan());
    let y = api::yearly(&res["single"]).unwrap();
    let gaps = |rows: &[engine::digest::YearRow]| rows.iter().map(|r| r.shortfall.round()).collect::<Vec<_>>();
    assert_eq!(gaps(&y.nominal), vec![50_000.0, 200_000.0]);
    assert_eq!(gaps(&y.real), vec![50_000.0, 200_000.0]);
    // the liquid wealth itself is computed as before (negative)
    assert_eq!(y.nominal[1].liquid.round(), -200_000.0);
    let mut rich = short_plan();
    rich["wealth"]["cash"] = json!(400_000);
    let y = api::yearly(&result(&rich)["single"]).unwrap();
    assert!(y.nominal.iter().chain(&y.real).all(|r| r.shortfall == 0.0));
    let row = serde_json::to_value(&y.nominal[0]).unwrap();
    assert_eq!(
        row["shortfall"],
        json!(0.0),
        "0 while nothing is missing, not missing: {row}"
    );
}

/// #406/AK1: Real values in prices of the start month like the wealth.
#[test]
fn issue_406_ak1_real_shortfall_in_prices_of_the_start() {
    let mut plan = short_plan();
    plan["returns"]["fixed"]["inflation"] = json!(0.02);
    let y = api::yearly(&result(&plan)["single"]).unwrap();
    for (n, r) in y.nominal.iter().zip(&y.real) {
        assert!(n.shortfall > 0.0);
        assert!((r.shortfall - (-r.liquid)).abs() < 1e-6, "real like the liquid wealth");
        assert!(r.shortfall < n.shortfall, "real below nominal with inflation");
    }
}

/// #406/AK3: The digest names a negative end wealth as uncovered shortfall (positive), nominal and real; missing
/// when the end wealth is not negative. The end wealth itself stays signed.
#[test]
fn issue_406_ak3_digest_names_the_shortfall_of_a_single_run() {
    let d = api::digest(&result(&short_plan())).unwrap().unwrap();
    let e = &d.end_wealth[0];
    assert_eq!(e.nominal.map(f64::round), Some(-200_000.0));
    assert_eq!(e.shortfall_nominal.map(f64::round), Some(200_000.0));
    assert_eq!(e.shortfall_real.map(f64::round), Some(200_000.0));
    let mut rich = short_plan();
    rich["wealth"]["cash"] = json!(400_000);
    let d = serde_json::to_value(api::digest(&result(&rich)).unwrap().unwrap()).unwrap();
    let e = &d["endWealth"][0];
    assert!(
        e.get("shortfallNominal").is_none() && e.get("shortfallReal").is_none(),
        "{e}"
    );
}

/// #406/AK3: Several runs: the percentiles stay ordered by the (signed) end wealth; negative ones carry the shortfall.
#[test]
fn issue_406_ak3_percentiles_stay_ordered_by_wealth() {
    let stored = json!({ "batch": { "summary": {
        "runs": 100, "successRate": 0.5,
        "percentiles": [
            { "percent": 0, "endTotal": -300_000.0, "endTotalReal": -250_000.0 },
            { "percent": 5, "endTotal": -10_000.0, "endTotalReal": -8_000.0 },
            { "percent": 50, "endTotal": 120_000.0, "endTotalReal": 100_000.0 }
        ],
        "percentilesReal": [
            { "percent": 0, "endTotal": -300_000.0, "endTotalReal": -250_000.0 },
            { "percent": 5, "endTotal": -10_000.0, "endTotalReal": -8_000.0 },
            { "percent": 50, "endTotal": 120_000.0, "endTotalReal": 100_000.0 }
        ]
    } } });
    let d = api::digest(&stored).unwrap().unwrap();
    let order: Vec<u32> = d.end_wealth.iter().map(|e| e.percent).collect();
    assert_eq!(order, vec![0, 5, 50]);
    let nominal: Vec<Option<f64>> = d.end_wealth.iter().map(|e| e.nominal).collect();
    assert_eq!(nominal, vec![Some(-300_000.0), Some(-10_000.0), Some(120_000.0)]);
    let gaps: Vec<_> = d
        .end_wealth
        .iter()
        .map(|e| (e.shortfall_nominal, e.shortfall_real))
        .collect();
    assert_eq!(
        gaps,
        vec![
            (Some(300_000.0), Some(250_000.0)),
            (Some(10_000.0), Some(8_000.0)),
            (None, None)
        ]
    );
}

/// #406/AK3: `describe` (section limits) explains the uncovered shortfall with the fields of the answers.
#[test]
fn issue_406_ak3_describe_names_the_shortfall() {
    let c = api::describe(
        Some(engine::describe::Section::Limits),
        None,
        &library(),
        Some(&library()),
        "de",
    );
    let limits = c.limits.unwrap().join(" ");
    for term in ["uncovered shortfall", "shortfallNominal", "stay ordered by the wealth"] {
        assert!(limits.contains(term), "{term}: {limits}");
    }
}
