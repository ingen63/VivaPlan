//! #444: The event of the pension fund payout without pension fund assets only names the retirement. The plans are
//! made up.

use crate::sim::*;
use serde_json::{json, Value};

/// One person (born 1960-01), 2024-01 to 2026-12, payout 2025-01, wealth 100'000.
fn plan(capital: f64, lumpsum: f64) -> Value {
    json!({
        "project": { "name": "M" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1960-01" } ] },
        "milestones": [
            { "id": "start", "kind": "date", "date": "2024-01" },
            { "id": "retire", "kind": "date", "date": "2025-01" },
            { "id": "end", "kind": "date", "date": "2026-12" }
        ],
        "pension": {
            "pk": { "capital": capital, "at": "retire", "lumpsum": lumpsum, "conversion": 0.06 },
            "ahv": { "monthly": 0, "at": "start" }
        },
        "flows": { "income": 0, "spending": 3_000 },
        "wealth": { "stocks": 100_000, "bonds": 0, "cash": 0, "stockShare": 1.0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
        "taxes": { "multiplier": 1.0, "income": [], "wealth": [], "capital": [[0, 0.1]], "propertyGain": { "brackets": [[0, 0]] } },
        "limits": { "pillar3aMax": 7000 }
    })
}

fn run(v: &Value) -> SimResult {
    let s = Simulator::new(&serde_json::from_value(v.clone()).unwrap()).unwrap();
    s.run(&crate::market::fixed_path(&s.fixed, s.start, s.months()), true)
}

fn retirements(r: &SimResult) -> Vec<&Event> {
    r.events.iter().filter(|e| e.kind == EventKind::Retirement).collect()
}

/// #444/AK1: Without pension fund assets the retirement event stays (kind and month), its text names only the
/// retirement, and the retirement still starts the withdrawal phase.
#[test]
fn issue_444_ak1_no_assets_names_only_the_retirement() {
    let mut v = plan(0.0, 0.0);
    v["withdrawal"] = json!({ "strategy": "fixed_rate", "fixedRate": { "rate": 0.04 } });
    let r = run(&v);
    let ret = retirements(&r);
    assert_eq!(ret.len(), 1);
    assert_eq!(ret[0].month, YearMonth::new(2025, 1));
    assert_eq!(ret[0].text.text(), "Retirement");
    assert_eq!(ret[0].text.code(), "event_retirement");
    assert!(r
        .events
        .iter()
        .any(|e| e.text.code() == "event_withdrawal_start" && e.month == ret[0].month));
    assert_eq!(r.summary.pension_fund_monthly, 0.0);
    assert_eq!(r.summary.lumpsum_net, 0.0);
}

/// #444/AK1: With two persons the text names the person.
#[test]
fn issue_444_ak1_couple_names_the_person() {
    let mut v = plan(100_000.0, 0.0);
    v["household"]["persons"] = json!([
        { "id": "A", "name": "Anna", "birth": "1960-01" },
        { "id": "B", "name": "Beat", "birth": "1962-01" }
    ]);
    v["partner"] = json!({
        "income": 0,
        "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": 0, "at": "start" }
    });
    let r = run(&v);
    let texts: Vec<_> = retirements(&r).iter().map(|e| e.text.text().to_string()).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(
        texts.iter().any(|t| t.starts_with("Pension fund payout (person 1):")),
        "{texts:?}"
    );
    assert!(texts.contains(&"Retirement (person 2)".to_string()), "{texts:?}");
}

/// #444/AK2: With assets the event shows the amounts as before, also with a lump sum of 0 % and a pension above 0.
#[test]
fn issue_444_ak2_assets_show_the_amounts() {
    let r = run(&plan(200_000.0, 0.0));
    let ret = retirements(&r);
    assert_eq!(ret.len(), 1);
    assert_eq!(ret[0].text.code(), "event_pk_payout");
    assert_eq!(
        ret[0].text.text(),
        "Pension fund payout: lump sum 0 CHF (tax 0 CHF), pension 1'000 CHF / month"
    );
    let r = run(&plan(200_000.0, 0.5));
    assert_eq!(
        retirements(&r)[0].text.text(),
        "Pension fund payout: lump sum 100'000 CHF (tax 10'000 CHF), pension 500 CHF / month"
    );
}
