//! #409: Pension fund contributions run at most until the pension fund payout. The simulation books none from the month
//! of the payout on; the validation warns about contributions above 0 from that month on.
//!
//! Made-up plans that can be recomputed by hand: no returns, no inflation; contributions per month.

use crate::common::{close, plan, run};
use engine::validate::{validate, Issue, Severity};
use serde_json::{json, Value};

/// One person «A», born 1980-01, start 2040-01, «Bezug Pensionskasse» and AHV payout at 65 (2045-01), end 2047-12,
/// pension fund capital 100'000, half as lump sum, conversion rate 5 %, contributions `contribution`, no income and no
/// taxes.
fn base(contribution: Value) -> Value {
    json!({
        "project": { "name": "Beiträge nach Bezug" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "kind": "date", "date": "2040-01", "fixed": true },
            { "id": "retire", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "kind": "date", "date": "2047-12", "fixed": true }
        ],
        "pension": { "pk": { "capital": 100_000, "at": "retire", "lumpsum": 0.5, "conversion": 0.05,
                             "contribution": contribution, "interest": 0 },
                     "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": 0, "spending": 4000 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 500_000, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0 } },
        "taxes": { "income": [], "wealth": [], "capital": [] }
    })
}

/// Contributions of 1'000 per month from the start, `after` per month from the month `from` on.
fn rows(from: &str, after: f64) -> Value {
    json!({ "mode": "timed", "rows": [ { "from": "start", "value": 1000 }, { "from": from, "value": after } ] })
}

/// [`base`] with the contributions `first` of «A» and a second person «B», born 1981-01 («Bezug Pensionskasse» at 65 =
/// 2046-01), with the contributions `second`.
fn couple(first: Value, second: Value) -> Value {
    let mut v = base(first);
    v["household"]["persons"] =
        json!([ { "id": "A", "name": "A", "birth": "1980-01" }, { "id": "B", "name": "B", "birth": "1981-01" } ]);
    v["milestones"].as_array_mut().unwrap().extend([
        json!({ "id": "retire2", "kind": "age", "person": "B", "years": 65 }),
        json!({ "id": "ahv2", "kind": "age", "person": "B", "years": 65 }),
    ]);
    v["partner"] = json!({ "income": 0,
        "pk": { "capital": 0, "at": "retire2", "lumpsum": 0, "conversion": 0, "contribution": second },
        "ahv": { "monthly": 0, "at": "ahv2" } });
    v
}

/// The warnings «contributions after the pension fund payout» (both messages, also inside `labeled`).
fn warnings(v: &Value) -> Vec<Issue> {
    validate(&plan(v))
        .into_iter()
        .filter(|i| {
            let j = serde_json::to_value(&i.message).unwrap();
            let code = j["params"]["problem"]["code"].as_str().unwrap_or(i.message.code());
            code.starts_with("pk_contribution_after_pk")
        })
        .collect()
}

/// #409/AK1, AK2: contributions of 1'500 from the payout month 2045-01 on: one warning in the section «Vorsorge» with
/// the payout month and the first amount; the payout month itself counts.
#[test]
fn issue_409_ak1_ak2_warning_with_month_and_amount() {
    let w = warnings(&base(rows("retire", 1500.0)));
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(w[0].severity, Severity::Warning);
    assert_eq!(w[0].section, "pension");
    assert_eq!(w[0].message.code(), "pk_contribution_after_pk");
    assert_eq!(
        w[0].message.to_string(),
        "After the pension fund payout (01.2045), pension fund contributions are still 1'500 per month; they are not computed."
    );
}

/// #409/AK1: the first amount above the threshold, not the highest: 0 in the payout month, 200 from 2046-01, 900 from
/// 2047-01 → 200; an amount of 0.005 is not above the threshold.
#[test]
fn issue_409_ak1_first_amount_and_threshold() {
    let c = json!({ "mode": "timed", "rows": [ { "from": "start", "value": 1000 }, { "from": "retire", "value": 0 },
        { "from": "2046-01", "value": 200 }, { "from": "2047-01", "value": 900 } ] });
    let w = warnings(&base(c));
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(
        w[0].message.to_string().contains("still 200 per month"),
        "{}",
        w[0].message
    );
    assert!(warnings(&base(rows("retire", 0.005))).is_empty());
}

/// #409/AK1: with indexed contributions the message in prices of the simulation start.
#[test]
fn issue_409_ak1_indexed_message() {
    let mut v = base(rows("retire", 1500.0));
    v["pension"]["pk"]["contributionIndexed"] = json!(true);
    let w = warnings(&v);
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(w[0].message.code(), "pk_contribution_after_pk_indexed");
    assert!(w[0]
        .message
        .to_string()
        .contains("1'500 per month in prices at the simulation start"));
}

/// #409/AK2: contributions ending with 2044-12 (the month before the payout) give no warning, nor a constant
/// contribution when the payout lies after the simulation end.
#[test]
fn issue_409_ak2_no_warning_before_payout_or_after_end() {
    assert!(warnings(&base(rows("retire", 0.0))).is_empty());
    let before = json!({ "mode": "timed", "rows": [ { "from": "start", "value": 0 }, { "from": "2044-12", "value": 1500 },
        { "from": "2045-01", "value": 0 } ] });
    assert!(warnings(&base(before)).is_empty());
    let mut v = base(json!(1000));
    v["milestones"][3]["date"] = json!("2044-06");
    assert!(warnings(&v).is_empty());
    v["milestones"][3]["date"] = json!("2045-01");
    assert_eq!(warnings(&v).len(), 1, "payout month = last month");
}

/// #409/AK3: two persons, each with their own payout (A 2045-01, B 2046-01); only B has contributions after their
/// payout → exactly one warning, with the name of B in front.
#[test]
fn issue_409_ak3_per_person_with_name() {
    let w = warnings(&couple(rows("retire", 0.0), rows("retire2", 800.0)));
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(w[0].message.code(), "labeled");
    assert_eq!(
        w[0].message.to_string(),
        "B: After the pension fund payout (01.2046), pension fund contributions are still 800 per month; they are not computed."
    );
    // A with contributions until 2045-12 (after A's payout, before B's): a warning for A only.
    let w = warnings(&couple(rows("2046-01", 0.0), rows("retire2", 0.0)));
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(
        w[0].message
            .to_string()
            .starts_with("A: After the pension fund payout (01.2045)"),
        "{}",
        w[0].message
    );
}

/// #409/AK4: contributions and earned income after the payout: two separate warnings.
#[test]
fn issue_409_ak4_separate_from_income_warning() {
    let mut v = base(rows("retire", 1500.0));
    v["flows"]["income"] = json!(8000);
    let codes: Vec<&str> = validate(&plan(&v))
        .iter()
        .filter(|i| i.severity == Severity::Warning)
        .map(|i| i.message.code())
        .collect();
    assert!(codes.contains(&"income_after_pk"), "{codes:?}");
    assert!(codes.contains(&"pk_contribution_after_pk"), "{codes:?}");
}

/// #409/AK5: «Ohne Pensionskasse (grosse Säule 3a)»: no warning, also with contributions after the payout.
#[test]
fn issue_409_ak5_no_warning_without_pension_fund() {
    let mut v = base(rows("retire", 1500.0));
    v["household"]["persons"][0]["noPensionFund"] = json!(true);
    assert!(warnings(&v).is_empty());
    let mut c = couple(rows("retire", 0.0), rows("retire2", 800.0));
    c["household"]["persons"][1]["noPensionFund"] = json!(true);
    assert!(warnings(&c).is_empty());
}

/// #409/AK6: the computation is unchanged: contributions after the payout change no month of the result.
/// Contributions 1'000 for the 60 months until 2044-12: capital 160'000, pension 80'000 × 5 % / 12 = 333.33.
#[test]
fn issue_409_ak6_contributions_after_payout_not_computed() {
    let (with, without) = (run(base(rows("retire", 1500.0))), run(base(rows("retire", 0.0))));
    let sum = |r: &engine::sim::SimResult| r.records.iter().map(|x| x.ledger.pk_contributions).sum::<f64>();
    close(sum(&with), 60_000.0, "contributions with");
    close(sum(&without), 60_000.0, "contributions without");
    close(with.summary.pension_fund_monthly, 80_000.0 * 0.05 / 12.0, "pension");
    assert_eq!(with.summary.pension_fund_monthly, without.summary.pension_fund_monthly);
    assert_eq!(with.records.len(), without.records.len());
    for (a, b) in with.records.iter().zip(&without.records) {
        assert_eq!((a.month, a.total, a.pension_fund), (b.month, b.total, b.pension_fund));
    }
}
