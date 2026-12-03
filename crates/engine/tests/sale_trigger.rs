//! #407: Every sale that is not the planned one names its trigger with the values, in the event text and in the
//! property event: emergency sale threshold undercut, affordability at the renewal of the mortgage (wealth too small
//! for the lump sum, or the threshold undercut after it), buckets 1–3 insufficient, entry into the care home.
//!
//! Base plan (made up, as in `never_sell.rs`): start 2026-11, retirement and AHV January 2027; without taxes,
//! inflation and returns; income 10'000 + PK pension 1'000 + AHV 1'500 per month; wealth as cash.

use crate::common::run_any_age as run;
use engine::message::{Arg, Message};
use engine::sim::{EventKind, PropertyEventKind, SimResult};
use serde_json::{json, Value};

fn base() -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../assets/new.vplan")).unwrap();
    v["returns"]["fixed"] = json!({"stocks": 0, "bonds": 0, "inflation": 0, "saron": 0});
    v["taxes"] = json!({"multiplier": 1, "income": [[0, 0]], "wealth": [[0, 0]], "capital": [[0, 0]],
        "propertyGain": {"brackets": [[0, 0]]}});
    v["flows"]["spending"] = json!(1000);
    v["flows"]["spendingIncludesHousing"] = json!(false);
    v["flows"]["incomeIndexed"] = json!(false);
    v["flows"]["income"] = json!(10_000);
    v["wealth"] = json!({"stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0.5, "reserveMonths": 0});
    v["milestones"][1] = json!({"id": "retire", "kind": "date", "name": "Pensionierung", "date": "2027-01"});
    v["milestones"][2] = json!({"id": "ahv", "kind": "date", "name": "AHV", "date": "2027-01"});
    v["household"]["persons"][0]["birth"] = json!("1962-01");
    v["pension"]["pk"] = json!({"capital": 240_000, "at": "retire", "lumpsum": 0, "conversion": 0.05});
    v["pension"]["ahv"] = json!({"monthly": 1500, "at": "ahv", "indexed": true});
    v["realestate"]["emergencyMonths"] = json!(0);
    v["realestate"]["affordability"] = json!({"sustainability": 0.25, "imputedRate": 0.0625, "fixCosts": 0.01,
        "wealthContribution": 0.03, "maxLoanToValue": 0.8});
    v
}

/// Owned house «Haus» (worth 900'000) with a mortgage of `debt` at 2 % (new period 2027-11 at 3 %, then 4 %).
fn house(sell: &str, debt: f64) -> Value {
    json!({"id": "alt", "name": "Haus", "status": "owned", "price": 600_000, "worth": 900_000, "sell": sell,
        "fixCosts": 100, "inflation": false,
        "mortgage": {"tranches": [{"name": "T1", "amount": debt, "start": "2025-11", "periods": [
            {"type": "fixed", "term": 2, "rate": 0.02}, {"type": "fixed", "term": 1, "rate": 0.03},
            {"type": "fixed", "term": 10, "rate": 0.04}]}]}})
}

fn with_house(sell: &str, debt: f64) -> Value {
    let mut v = base();
    v["realestate"]["properties"] = json!([house(sell, debt)]);
    v
}

/// The one sale of the run: its event text and the reason of its property event.
fn sale(r: &SimResult) -> (&Message, Option<&Message>) {
    let events: Vec<_> = r
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Sale | EventKind::EmergencySale))
        .collect();
    assert_eq!(events.len(), 1, "one sale");
    let pe = r
        .property_events
        .iter()
        .find(|p| matches!(p.kind, PropertyEventKind::Sale | PropertyEventKind::EmergencySale))
        .expect("property event of the sale");
    (&events[0].text, pe.reason.as_ref())
}

/// The trigger in the event text: the nested message `reason`; it is the reason of the property event too.
fn trigger<'r>(text: &'r Message, reason: Option<&Message>) -> &'r Message {
    let Some(Arg::Msg(t)) = text.param("reason") else {
        panic!("no trigger in {text}");
    };
    assert_eq!(Some(&**t), reason, "same trigger in the property event");
    assert!(text.to_string().ends_with(&format!("; trigger: {t}")), "{text}");
    t
}

fn num(m: &Message, name: &str) -> f64 {
    match m.param(name) {
        Some(Arg::Num(x)) => *x,
        Some(Arg::Int(i)) => *i as f64,
        other => panic!("{name}: {other:?} in {m}"),
    }
}

// #407/AK1, AK3: emergency sale by the monthly check: threshold in months and the months the liquid wealth covers.
#[test]
fn issue_407_ak1_emergency_threshold_names_months() {
    let mut v = with_house("never", 300_000.0);
    v["realestate"]["emergencyMonths"] = json!(24);
    v["wealth"]["cash"] = json!(60_000);
    v["flows"]["income"] = json!(0);
    v["flows"]["spending"] = json!(5_000);
    let r = run(&v);
    let (text, reason) = sale(&r);
    assert_eq!(text.code(), "event_emergency_sale");
    let t = trigger(text, reason);
    assert_eq!(t.code(), "reason_emergency_reserve");
    assert_eq!(num(t, "months"), 24.0);
    let (liquid, gap, available) = (num(t, "liquid"), num(t, "gap"), num(t, "available"));
    assert!(liquid > 0.0 && gap > 0.0, "{t}");
    assert!((available - liquid / gap).abs() < 1e-9, "{t}");
    assert!(available < 24.0, "{t}");
    assert!(
        t.to_string()
            .starts_with("Emergency sale threshold of 24 months undercut"),
        "{t}"
    );
}

// #407/AK1, AK3: not affordable at the renewal, the lump sum exceeds the liquid wealth: the emergency sale names the
// renewal with the lump sum and the wealth; the renewal record carries the same trigger.
#[test]
fn issue_407_ak1_renewal_lump_sum_exceeds_wealth() {
    let mut v = with_house("never", 680_800.0);
    v["wealth"]["cash"] = json!(30_000);
    v["flows"]["spending"] = json!(11_000);
    let r = run(&v);
    let (text, reason) = sale(&r);
    assert_eq!(text.code(), "event_emergency_sale");
    let t = trigger(text, reason);
    assert_eq!(t.code(), "reason_renewal_wealth");
    assert!(num(t, "lump") > num(t, "wealth"), "{t}");
    assert_eq!(r.renewals[0].emergency_sale.as_ref(), Some(t));
    assert!(t.to_string().contains("renewal of mortgage Haus"), "{t}");
}

// #407/AK1, AK3: the lump sum can be paid, but afterwards the emergency sale threshold would be undercut: the
// trigger names the lump sum, the threshold and the months covered after the payment.
#[test]
fn issue_407_ak1_renewal_threshold_after_lump_sum() {
    let mut v = with_house("never", 680_800.0);
    v["wealth"]["cash"] = json!(400_000);
    v["flows"]["spending"] = json!(20_000);
    v["realestate"]["emergencyMonths"] = json!(24);
    let r = run(&v);
    let (text, reason) = sale(&r);
    let t = trigger(text, reason);
    assert_eq!(t.code(), "reason_renewal_reserve");
    assert_eq!(num(t, "months"), 24.0);
    assert!(num(t, "available") < 24.0 && num(t, "lump") > 0.0, "{t}");
    // Months covered after the payment = (liquid wealth - lump sum) / monthly gap (21.14 months, lump sum 99'970 for
    // the mortgage 680'800 at the renewal, pinned from the run); a wrong operator gives a value near 0 or far above 24.
    assert!((num(t, "available") - 21.14).abs() < 0.01, "{t}");
    assert!((num(t, "lump") - 99_970.06).abs() < 0.1, "{t}");
    assert_eq!(r.renewals[0].emergency_sale.as_ref(), Some(t));
}

// #407/AK1, AK3: 3-bucket strategy: buckets 1–3 do not cover the spending.
#[test]
fn issue_407_ak1_buckets_insufficient() {
    let mut v = with_house("never", 300_000.0);
    v["withdrawal"]["strategy"] = json!("three_buckets");
    v["withdrawal"]["buckets"] = json!({"cashYears": 1, "bondYears": 2, "refillThreshold": 0});
    v["wealth"]["cash"] = json!(50_000);
    v["flows"]["income"] = json!(0);
    v["flows"]["spending"] = json!(8_000);
    let r = run(&v);
    let (text, reason) = sale(&r);
    assert_eq!(text.code(), "event_emergency_sale");
    assert_eq!(trigger(text, reason).code(), "reason_pots_insufficient");
}

// #407/AK1, AK3: sale although the property's own sale is «never»: the entry into the care home with «sell at the
// entry» sells the property; the event names it. A planned sale names no trigger.
#[test]
fn issue_407_ak1_care_home_sale_despite_never() {
    let mut v = with_house("never", 300_000.0);
    v["household"]["persons"][0]["careHome"] = json!({"at": "2030-01", "monthly": 8000, "sell": true});
    let r = run(&v);
    let (text, reason) = sale(&r);
    assert_eq!(text.code(), "event_sale_triggered");
    let t = trigger(text, reason);
    assert_eq!(t.code(), "reason_care_home_sale");
    assert_eq!(r.summary.emergency_sales, 0);
    let planned = run(with_house("2030-01", 300_000.0));
    let (text, reason) = sale(&planned);
    assert_eq!((text.code(), reason), ("event_sale", None));
    assert_eq!(text.param("reason"), None);
}
