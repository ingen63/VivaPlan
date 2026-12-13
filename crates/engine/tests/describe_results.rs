//! #445: `describe` explains the intended peculiarities of the results: year rows, real values, the margin of the
//! search, ranges at their edges, the triggers without taxes and the simplifications of the model. Fictitious plans
//! only.

use std::path::{Path, PathBuf};

use engine::describe::{Catalog, Section};
use engine::validate::Severity;
use serde_json::{json, Value};

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn section(s: Section) -> Catalog {
    engine::api::describe(Some(s), None, &library(), Some(&library()), "de")
}

/// The section `results` as JSON.
fn results() -> Value {
    serde_json::to_value(section(Section::Results).results.expect("results")).unwrap()
}

/// Text of an entry of the year rows (`name` as listed, e.g. `taxIncome, taxWealth`).
fn yearly(name: &str) -> String {
    results()["yearly"][name].as_str().unwrap_or_default().to_string()
}

/// #445/AK1: Every field of a year row is explained with its unit and basis: monthly averages, sums of the year, the
/// fields that stay nominal, the two withdrawal rates, assessed against paid taxes.
#[test]
fn issue_445_ak1_year_rows_explained() {
    for name in ["spending", "draw", "receipts"] {
        assert!(yearly(name).starts_with("CHF/month, monthly average"), "{name}");
    }
    assert!(yearly("flows.*").starts_with("CHF/year, sums of the year"));
    for name in ["yearDraw", "rate"] {
        assert!(yearly(name).contains("nominal also with real: true"), "{name}");
    }
    assert!(yearly("rate").contains("total wealth") && yearly("flows.rate").contains("liquid wealth"));
    assert!(yearly("flows.rate").contains("unlike rate"));
    assert!(yearly("taxIncome, taxWealth").contains("assessed") && yearly("taxIncome, taxWealth").contains("paid"));
    assert!(yearly("flows.*").contains("taxes (paid in the year)"));
    assert_eq!(results()["nominalInReal"], json!(["yearDraw", "rate"]));
    every_year_row_field_explained();
}

/// #445/AK1: Every serialized field of a year row has an entry (alone or in a group like `taxIncome, taxWealth`).
fn every_year_row_field_explained() {
    let mut plan = crate::plan_builder::PlanBuilder::example().build();
    plan["returns"]["source"] = json!("fixed");
    plan["scenarios"]["sweeps"] = json!([]);
    let out = engine::api::run(&plan, &library(), Some(&library()));
    let out: Value = serde_json::to_value(&out).unwrap();
    let years = serde_json::to_value(engine::api::yearly(&out["single"]).unwrap()).unwrap();
    let names: Vec<String> = results()["yearly"]
        .as_object()
        .unwrap()
        .keys()
        .flat_map(|k| k.split(", ").map(str::to_string).collect::<Vec<_>>())
        .collect();
    let rows = years["nominal"].as_array().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        for key in row.as_object().unwrap().keys().filter(|k| *k != "flows") {
            assert!(names.contains(key), "year row field {key} not explained");
        }
        for key in row["flows"].as_object().unwrap().keys() {
            let path = format!("flows.{key}");
            assert!(
                names.contains(&path) || yearly("flows.*").contains(key.as_str()),
                "{path}"
            );
        }
    }
}

/// #445/AK2: taxableIncome is converted with the price level of the month of the assessment, flows.income month by
/// month; the two differ slightly in real values.
#[test]
fn issue_445_ak2_real_values_explained() {
    let real = results()["real"].to_string();
    assert!(
        real.contains("taxableIncome") && real.contains("month of the assessment (December)"),
        "{real}"
    );
    assert!(
        real.contains("flows.income month by month") && real.contains("differ slightly"),
        "{real}"
    );
}

/// #445/AK3: The section `experiment` explains `feasible`: in the search with budget.margin × standard error, in the
/// confirmation without.
#[test]
fn issue_445_ak3_feasible_explained() {
    let e = section(Section::Experiment).experiment.expect("experiment");
    assert!(
        e.feasible.contains("budget.margin") && e.feasible.contains("stdError"),
        "{}",
        e.feasible
    );
    assert!(e.feasible.contains("confirm: met without margin"), "{}", e.feasible);
}

/// Errors of the check of the example plan with one change.
fn errors(change: impl Fn(&mut Value)) -> Vec<&'static str> {
    let mut plan = crate::plan_builder::PlanBuilder::example().build();
    change(&mut plan);
    engine::api::validate(&plan)
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| i.section)
        .collect()
}

/// Range of a field in `describe fields`.
fn range(group: &str, name: &str) -> String {
    let f = section(Section::Fields).fields.expect("fields");
    let row = f.groups[group]
        .iter()
        .find(|r| r.starts_with(&format!("{name}:")))
        .expect("row")
        .clone();
    row.split(" – ")
        .next()
        .unwrap()
        .rsplit(", ")
        .next()
        .unwrap()
        .to_string()
}

/// #445/AK4: The ranges of `withdrawal.fixedRate.rate` (>0..1) and `returns.fixed.stocks` (>-1..1) in `describe`
/// match the check at their edges.
#[test]
fn issue_445_ak4_ranges_match_the_check() {
    assert_eq!(range("withdrawal.fixedRate", "rate"), ">0..1");
    assert_eq!(range("returns.fixed", "stocks"), ">-1..1");
    let rate = |r: f64| {
        errors(move |p| {
            p["withdrawal"]["strategy"] = json!("fixed_rate");
            p["withdrawal"]["fixedRate"] = json!({ "rate": r });
        })
        .contains(&"withdrawal")
    };
    assert!(rate(0.0), "0 is excluded");
    assert!(!rate(0.0001) && !rate(1.0), "inside the range");
    assert!(rate(1.0001), "above 1");
    let stocks = |r: f64| {
        errors(move |p| {
            p["returns"]["source"] = json!("fixed");
            p["returns"]["fixed"]["stocks"] = json!(r);
        })
        .contains(&"returns")
    };
    assert!(stocks(-1.0), "-1 is excluded");
    assert!(!stocks(-0.99) && !stocks(1.0), "inside the range");
}

/// #445/AK5: The uncovered spending of the emergency sale and of the cash reserve is named without taxes, in the
/// meanings of the fields and in the section `results`.
#[test]
fn issue_445_ak5_triggers_without_taxes() {
    let f = section(Section::Fields).fields.expect("fields");
    let row = |g: &str, n: &str| f.groups[g].iter().find(|r| r.starts_with(n)).expect("row").clone();
    assert!(row("realestate", "emergencyMonths:").contains("(no taxes)"));
    assert!(row("wealth", "reserveMonths:").contains("(no taxes)"));
    let t = results()["triggers"].to_string();
    assert!(
        t.contains("emergencyMonths") && t.contains("reserveMonths") && t.contains("without taxes"),
        "{t}"
    );
}

/// #445/AK6: The simplifications that shape the results: the taxes of partial years (#430: converted to 12 months for
/// the rate, before only assessed in December), unmarried couples at the rates for single persons on the household
/// income.
#[test]
fn issue_445_ak6_simplifications_named() {
    let s = results()["simplifications"].to_string();
    assert!(
        s.contains("partial year") && s.contains("12 months") && s.contains("m/12"),
        "{s}"
    );
    assert!(
        s.contains("Unmarried couples") && s.contains("household income") && s.contains("single persons"),
        "{s}"
    );
}

/// #445/AK7: Every entry named here has a non-empty text in `describe`, and the whole catalog names the section.
#[test]
fn issue_445_ak7_every_entry_has_a_text() {
    let r = results();
    for (name, text) in r["yearly"].as_object().unwrap() {
        assert!(!text.as_str().unwrap().trim().is_empty(), "{name}");
    }
    for list in ["nominalInReal", "real", "triggers", "simplifications"] {
        let items = r[list].as_array().unwrap();
        assert!(!items.is_empty(), "{list}");
        assert!(items.iter().all(|t| !t.as_str().unwrap().trim().is_empty()), "{list}");
    }
    assert!(!section(Section::Experiment).experiment.unwrap().feasible.is_empty());
    let whole = engine::api::describe(None, None, &library(), Some(&library()), "de");
    assert!(whole.results.is_none(), "only when asked for");
    assert!(whole
        .sections
        .iter()
        .any(|s| s.name == "results" && !s.meaning.is_empty()));
}

/// #429/AK5: describe names the buckets of a year row with the names of the app and their unit.
#[test]
fn issue_429_ak5_buckets_named_as_in_the_app() {
    let text = yearly("cash, bonds, stocks");
    for name in ["Cash", "Obligationen", "Aktien", "CHF", "liquid"] {
        assert!(text.contains(name), "{name}: {text}");
    }
    let real = results()["real"].to_string();
    assert!(real.contains("divides each amount by the price index"), "{real}");
}
