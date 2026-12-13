//! #429: The year rows (`api::yearly`, `result_get` view `yearly`) carry the buckets of the liquid wealth: cash, bonds
//! and stocks of the last month of the row, nominal or real; their sum is `liquid`. Fictitious plans only.

use std::path::{Path, PathBuf};

use engine::api;
use serde_json::{json, Value};

use crate::plan_builder::PlanBuilder;

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// The example plan with fixed returns (one run) and without variations.
fn fixed_plan() -> Value {
    let mut v = PlanBuilder::example().build();
    v["returns"]["source"] = json!("fixed");
    v["scenarios"]["sweeps"] = json!([]);
    v
}

/// The single run of a plan as the user interface receives it (through JSON text).
fn single(plan: &Value) -> Value {
    let out = api::run(plan, &library(), Some(&library()));
    assert!(out.error.is_none(), "{:?}", out.error);
    let out: Value = serde_json::from_str(&serde_json::to_string(&out).unwrap()).unwrap();
    out["single"].clone()
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("number: {v}"))
}

/// Year rows (`nominal`, `real`) of a run.
fn rows(run: &Value, kind: &str) -> Vec<Value> {
    let y = serde_json::to_value(api::yearly(run).unwrap()).unwrap();
    y[kind].as_array().unwrap().clone()
}

/// Last month record of the calendar year of `row`.
fn last_record<'a>(run: &'a Value, row: &Value) -> &'a Value {
    let year = row["year"].to_string();
    run["records"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|r| r["month"].as_str().unwrap().starts_with(&year))
        .unwrap()
}

/// `|cash + bonds + stocks − liquid| < 0.01` and no NaN in the three buckets.
fn assert_sum(row: &Value) {
    let (c, b, s) = (num(&row["cash"]), num(&row["bonds"]), num(&row["stocks"]));
    assert!(c.is_finite() && b.is_finite() && s.is_finite(), "{row}");
    assert!((c + b + s - num(&row["liquid"])).abs() < 0.01, "{row}");
}

/// #429/AK1, #429/AK4: Every year row has cash, bonds and stocks of the last month of the row (in the first and the
/// last year not December), exactly the month records the chart of the liquid wealth by asset class draws; their sum is `liquid`.
#[test]
fn issue_429_ak1_ak4_year_row_buckets_from_the_last_month() {
    let run = single(&fixed_plan());
    let nominal = rows(&run, "nominal");
    assert!(nominal.len() > 2);
    assert!(nominal[0]["months"].as_u64().unwrap() < 12 || nominal.last().unwrap()["months"].as_u64().unwrap() < 12);
    let mut stocks = 0;
    for row in &nominal {
        let last = last_record(&run, row);
        for key in ["cash", "bonds", "stocks", "liquid"] {
            assert_eq!(num(&row[key]), num(&last[key]), "{key} {}", row["year"]);
        }
        assert_sum(row);
        stocks += usize::from(num(&row["stocks"]) > 0.0);
    }
    assert!(stocks > 0, "the example plan holds stocks");
}

/// #429/AK1: A plan without investments gives three zeros, not missing fields.
#[test]
fn issue_429_ak1_without_investments_three_zeros() {
    let run = single(&PlanBuilder::new("Ohne Anlagen").build());
    for kind in ["nominal", "real"] {
        for row in rows(&run, kind) {
            for key in ["cash", "bonds", "stocks"] {
                assert_eq!(row[key], json!(0.0), "{key} {row}");
            }
        }
    }
}

/// #429/AK2: With real values the buckets are the nominal values divided by the price index of the same month; their
/// sum is the real `liquid`.
#[test]
fn issue_429_ak2_real_buckets_in_todays_purchasing_power() {
    let run = single(&fixed_plan());
    let (nominal, real) = (rows(&run, "nominal"), rows(&run, "real"));
    let mut inflated = 0;
    for (r, n) in real.iter().zip(&nominal) {
        let index = num(&last_record(&run, n)["priceIndex"]);
        inflated += usize::from(index > 1.0);
        for key in ["cash", "bonds", "stocks"] {
            assert!(
                (num(&r[key]) - num(&n[key]) / index).abs() < 1e-9,
                "{key} {}",
                r["year"]
            );
        }
        assert_sum(r);
    }
    assert!(inflated > 0, "the example plan has inflation");
}

/// #429/AK3: When the wealth is depleted (shortfall > 0) the sum still holds and nothing is NaN. Decision: as in the
/// simulation the shortfall is negative cash, bonds and stocks end at 0. Also with the strategy «3-Topf».
#[test]
fn issue_429_ak3_depleted_wealth_negative_cash_bonds_and_stocks_zero() {
    let mut poor = fixed_plan();
    poor["flows"]["spending"] = json!(40_000);
    let mut buckets = poor.clone();
    buckets["withdrawal"]["strategy"] = json!("three_buckets");
    buckets["withdrawal"]["buckets"] = json!({"cashYears": 1, "bondYears": 1, "refillThreshold": -1});
    for plan in [poor, buckets] {
        let run = single(&plan);
        let mut depleted = 0;
        for kind in ["nominal", "real"] {
            for row in rows(&run, kind) {
                assert_sum(&row);
                if num(&row["shortfall"]) > 0.0 {
                    depleted += 1;
                    assert_eq!((num(&row["bonds"]), num(&row["stocks"])), (0.0, 0.0), "{row}");
                    assert!((num(&row["cash"]) + num(&row["shortfall"])).abs() < 0.01, "{row}");
                }
            }
        }
        assert!(depleted > 0, "the run depletes the wealth");
    }
}
