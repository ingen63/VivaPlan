use super::*;
use std::path::Path;

fn library() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// #265/AK6: The report (`--json`) names the percentiles in both orders: `percentiles` ascends nominally,
/// `percentilesReal` in today's purchasing power.
// slow: run of the example plan with 60 paths
#[test]
fn issue_265_ak6_report_names_both_orders() {
    let mut plan = crate::api::example_plan();
    plan["scenarios"]["sweeps"] = json!([]);
    plan["returns"]["source"] = json!("parametric");
    plan["returns"]["parametric"] = json!({ "paths": 60, "mu": 0.06, "sigma": 0.15, "df": 0, "seed": 3 });
    // #303: the inflation of the former example strategy keeps the two orders apart
    plan["returns"]["strategy"] = json!({ "stocks": "sp500", "bonds": "usa" });
    // #306: and the former rules of inflation of the example (nominal earned income, rent with inflation)
    plan.as_object_mut().unwrap().remove("indexedByDefault");
    plan["pension"]["ahv"]["indexed"] = json!(true);
    for p in plan["realestate"]["properties"].as_array_mut().unwrap() {
        for k in ["inflation", "inflationFixCosts", "inflationRent", "inflationValue"] {
            p[k] = json!(true);
        }
    }
    let v = serde_json::to_value(run(&crate::api::run(&plan, Path::new("."), Some(&library())))).unwrap();
    let col = |list: &str, key: &str| -> Vec<i64> {
        v["batch"][list]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p[key].as_i64().unwrap())
            .collect()
    };
    let ascending = |x: Vec<i64>| x.windows(2).all(|w| w[0] <= w[1]);
    assert_eq!(col("percentilesReal", "percent"), col("percentiles", "percent"));
    assert!(ascending(col("percentiles", "endTotal")));
    assert!(ascending(col("percentilesReal", "endTotalReal")));
    assert!(
        !ascending(col("percentiles", "endTotalReal")),
        "Ordnungen gleich: Testfall ohne Aussage"
    );
}

/// #207/AK5: the result of `run` for the example plan stays below 20 000 characters (with variations), also
/// with several paths.
// slow: full run of the example plan with variations
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_207_ak5_run_report_of_the_example_is_short() {
    let plan = crate::api::example_plan();
    let text = serde_json::to_string(&run(&crate::api::run(&plan, Path::new("."), Some(&library())))).unwrap();
    assert!(text.len() < 20_000, "{} characters", text.len());
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["format"], RUN_FORMAT);
    assert!(v["error"].is_null(), "{v}");
    assert!(v["single"]["endTotal"].is_i64());
    let years = &v["single"]["years"];
    assert_eq!(years["columns"][0], "year");
    assert_eq!(years["rows"][0].as_array().unwrap().len(), SINGLE_COLUMNS.len());
    assert_eq!(v["scenarios"]["params"][0], "wealth.stockShare");
    assert_eq!(v["scenarios"]["results"].as_array().unwrap().len(), 8);

    let mut multi = plan.clone();
    multi["returns"]["source"] = json!("parametric");
    multi["returns"]["parametric"]["paths"] = json!(200);
    let text = serde_json::to_string(&run(&crate::api::run(&multi, Path::new("."), Some(&library())))).unwrap();
    assert!(text.len() < 20_000, "{} characters", text.len());
    let v: Value = serde_json::from_str(&text).unwrap();
    assert!(v["single"].is_null());
    assert_eq!(v["batch"]["runs"], 200);
    assert_eq!(v["batch"]["percentiles"][0]["percent"], 0);
    assert_eq!(v["batch"]["years"]["columns"], json!(BATCH_COLUMNS));
    let rows = v["batch"]["years"]["rows"].as_array().unwrap();
    let last = rows.last().unwrap();
    assert!(last[7].as_f64().unwrap() <= 1.0);
    // One row per year, the last one for the last month (June 2065, not a December).
    assert_eq!(rows.first().unwrap()[0], 2026);
    assert_eq!(last[0], 2065);
    assert_eq!(rows.len(), 2065 - 2026 + 1);
}

/// #207/AK1: the yearly values of a single run: wealth at the end of the year, flows summed over the year.
#[test]
fn issue_207_ak1_single_run_years_sum_the_flows() {
    let mut plan = crate::api::example_plan();
    plan["scenarios"]["sweeps"] = json!([]);
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    let res = out.single.as_ref().unwrap();
    let r = run(&out);
    let s = r.single.unwrap();
    assert!(r.scenarios.is_none());
    // The second year: a full year with income, spending and taxes.
    let year = res.records[0].month.year() + 1;
    let sum = |f: fn(&crate::sim::MonthRecord) -> f64| -> f64 {
        res.records.iter().filter(|m| m.month.year() == year).map(f).sum()
    };
    let row = &s.years.rows[1];
    assert_eq!(row[0], json!(year));
    assert!(sum(|m| m.taxes) > 0.0);
    assert_eq!(row[7], json!(amount(sum(|m| m.income))));
    assert_eq!(row[8], json!(amount(sum(|m| m.spending))));
    assert_eq!(row[10], json!(amount(sum(|m| m.taxes))));
    let last = res.records.last().unwrap();
    assert_eq!(s.years.rows.last().unwrap()[6], json!(amount(last.total)));
    assert_eq!(s.end_total, amount(res.summary.end_total));
    assert_eq!(s.events.len(), res.events.len());
}

/// #271/AK8: the report shows the care home costs in the column `care` only for a plan with a care home.
#[test]
fn issue_271_ak8_report_column_care() {
    let mut plan = crate::api::example_plan();
    plan["scenarios"]["sweeps"] = json!([]);
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    assert!(!run(&out).single.unwrap().years.columns.contains(&"care"));
    plan["household"]["persons"][0]["careHome"] = json!({ "age": 85, "monthly": 9000, "sell": true });
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    let res = out.single.as_ref().unwrap();
    let s = run(&out).single.unwrap();
    let col = s.years.columns.iter().position(|c| *c == "care").expect("column care");
    assert_eq!(col, SINGLE_COLUMNS.len());
    let (i, row) = s
        .years
        .rows
        .iter()
        .enumerate()
        .find(|(_, r)| r[col] != json!(0))
        .expect("a year with costs");
    let year = row[0].as_i64().unwrap() as i32;
    let sum: f64 = res
        .records
        .iter()
        .filter(|m| m.month.year() == year)
        .map(|m| m.care)
        .sum();
    assert!(i > 0 && sum > 0.0);
    assert_eq!(row[col], json!(amount(sum)));
}

/// #149/AK6: the report shows the taxable yield of the wealth in the column `taxableYield` only with a yield; the
/// value of a year is the assessed yield of December.
#[test]
fn issue_149_ak6_report_column_taxable_yield() {
    let mut plan = crate::api::example_plan();
    plan["scenarios"]["sweeps"] = json!([]);
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    assert!(!run(&out).single.unwrap().years.columns.contains(&"taxableYield"));
    plan["taxes"]["investmentYield"] = json!({ "stocks": 0.02, "bonds": 0.01 });
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    let res = out.single.as_ref().unwrap();
    let s = run(&out).single.unwrap();
    let col = s
        .years
        .columns
        .iter()
        .position(|c| *c == "taxableYield")
        .expect("column taxableYield");
    assert_eq!(col, SINGLE_COLUMNS.len());
    let dec = res.records.iter().find(|m| m.month.is_december()).expect("a December");
    assert!(dec.assessed_yield > 0.0);
    let row = s.years.rows.iter().find(|r| r[0] == json!(dec.month.year())).unwrap();
    assert_eq!(row[col], json!(amount(dec.assessed_yield)));
}

/// #281/AK5: the report shows the taxable income of the tax year (canton) in the column `taxableIncome` directly
/// before `taxes`; a year without an assessment (the last year without a December) shows 0.
#[test]
fn issue_281_ak5_report_column_taxable_income() {
    let mut plan = crate::api::example_plan();
    plan["scenarios"]["sweeps"] = json!([]);
    let out = crate::api::run(&plan, Path::new("."), Some(&library()));
    let res = out.single.as_ref().unwrap();
    let s = run(&out).single.unwrap();
    let col = s.years.columns.iter().position(|c| *c == "taxableIncome").unwrap();
    assert_eq!(s.years.columns[col + 1], "taxes");
    assert_eq!(s.years.columns[col - 1], "spending");
    let dec = res.records.iter().filter(|m| m.month.is_december()).nth(1).unwrap();
    assert!(dec.assessed_taxable > 0.0);
    let row = s.years.rows.iter().find(|r| r[0] == json!(dec.month.year())).unwrap();
    assert_eq!(row[col], json!(amount(dec.assessed_taxable)));
    // #430/AK3: the last year ends before December: assessed in its last month (before #430 no assessment, 0)
    let last = res.records.last().unwrap();
    assert!(!last.month.is_december());
    assert!(last.assessed_taxable > 0.0);
    assert_eq!(s.years.rows.last().unwrap()[col], json!(amount(last.assessed_taxable)));
}

/// #207/AK1: the other formats.
#[test]
fn issue_207_ak1_validate_bench_and_error_formats() {
    let v = validate(crate::api::validate(&crate::api::example_plan()));
    assert!(v.valid);
    assert_eq!(v.format, VALIDATE_FORMAT);
    let mut bad = crate::api::example_plan();
    bad["taxes"]["multiplier"] = json!(-1);
    let v = validate(crate::api::validate(&bad));
    assert!(!v.valid);
    let b = serde_json::to_value(BenchReport::new(2000, 500, 0.5, 8, 1234.4)).unwrap();
    assert_eq!(
        b,
        json!({ "format": BENCH_FORMAT, "runs": 2000, "months": 500, "elapsedMs": 500.0, "usPerRun": 250.0, "cores": 8, "check": 1234 })
    );
    let mut broken = crate::api::example_plan();
    broken["wealth"]["cash"] = json!("x");
    let r = run(&crate::api::run(&broken, Path::new("."), Some(&library())));
    assert!(r.error.is_some() && r.single.is_none() && r.batch.is_none());
    let d = serde_json::to_string(&diff(vec![crate::fieldpath::Change {
        path: "a.b".into(),
        old: json!(1),
        new: json!(2),
    }]))
    .unwrap();
    assert_eq!(
        d,
        r#"{"format":"vivaplan-diff/1","changes":[{"path":"a.b","old":1,"new":2}]}"#
    );
    assert_eq!(amount(f64::NAN), 0);
    assert_eq!(share(0.123_456), 0.1235);
}
