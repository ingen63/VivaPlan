//! #334: Floor and ceiling of the living costs refer to the entered spending including housing.
//!
//! Made-up plan: start 2034-07, retired from the start (the strategy applies at once), rent 1'100 per month, no
//! returns, no inflation, no taxes.

use engine::model::Plan;
use engine::sim::{MonthRecord, SimResult, Simulator};
use engine::time::YearMonth;
use serde_json::{json, Value};

fn base(rent: f64, wealth: f64) -> Value {
    json!({
        "project": { "name": "Grenzen" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1969-07" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2034-07", "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "date", "date": "2034-07", "fixed": true },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "date", "date": "2034-07", "fixed": true },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2036-12", "fixed": true }
        ],
        "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": 0, "spending": 7200, "spendingIncludesHousing": true },
        "wealth": { "stocks": 0, "bonds": 0, "cash": wealth, "stockShare": 0.0, "reserveMonths": 0 },
        "realestate": { "properties": [ { "name": "Miete", "status": "rent", "from": "start", "rent": rent } ] },
        "withdrawal": { "strategy": "fixed_rate", "fixedRate": { "rate": 0.04 }, "floor": 0.95 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0 } },
        "taxes": { "income": [], "wealth": [], "capital": [], "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } }
    })
}

fn run(v: &Value) -> SimResult {
    let plan: Plan = serde_json::from_value(v.clone()).expect("Planung lesbar");
    let sim = Simulator::new(&plan).expect("Planung gültig");
    let path = engine::market::fixed_path(&sim.fixed, sim.start, sim.months());
    sim.run(&path, true)
}

fn rec(r: &SimResult, y: i32, m: u32) -> &MonthRecord {
    r.records.iter().find(|x| x.month == YearMonth::new(y, m)).unwrap()
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} statt {b}");
}

/// #334/AK1, AK2: 7'200 including housing 1'100, floor 95 %, little wealth: spending in total (living + housing)
/// 0.95 × 7'200 = 6'840 per month, not 0.95 × 6'100 + 1'100 = 6'895.
#[test]
fn issue_334_ak1_ak2_floor_refers_to_spending_including_housing() {
    let r = run(&base(1100.0, 100_000.0));
    close(
        rec(&r, 2035, 3).spending,
        6840.0,
        "Ausgaben insgesamt an der Untergrenze",
    );
    close(rec(&r, 2035, 3).housing, 1100.0, "Wohnkosten");
    // AK5: the month counts as «Auf Untergrenze» (#205)
    assert!(rec(&r, 2035, 3).at_floor);
}

/// #334/AK1: The ceiling also limits living plus housing: much wealth, ceiling 100 % → 7'200 in total.
#[test]
fn issue_334_ak1_ceiling_refers_to_spending_including_housing() {
    let mut v = base(1100.0, 10_000_000.0);
    v["withdrawal"]["ceiling"] = json!(1.0);
    let r = run(&v);
    close(
        rec(&r, 2035, 3).spending,
        7200.0,
        "Ausgaben insgesamt an der Obergrenze",
    );
}

/// #334/AK3: Housing above floor × spending: living costs 0, never negative; the ceiling never cuts housing.
#[test]
fn issue_334_ak3_housing_above_the_limits_leaves_no_living_costs() {
    let r = run(&base(7000.0, 100_000.0));
    close(rec(&r, 2035, 3).spending, 7000.0, "nur Wohnkosten");
    let mut v = base(7000.0, 10_000_000.0);
    v["withdrawal"]["floor"] = json!(0.4);
    v["withdrawal"]["ceiling"] = json!(0.5);
    let r = run(&v);
    close(
        rec(&r, 2035, 3).spending,
        7000.0,
        "Obergrenze kürzt die Wohnkosten nicht",
    );
}

/// #334/AK4: Without «Ausgaben inkl. Wohnen» the floor applies to the entered spending as before: 0.95 × 7'200
/// living plus 1'100 rent.
#[test]
fn issue_334_ak4_without_housing_in_spending_unchanged() {
    let mut v = base(1100.0, 100_000.0);
    v["flows"]["spendingIncludesHousing"] = json!(false);
    let r = run(&v);
    close(rec(&r, 2035, 3).spending, 6840.0 + 1100.0, "wie bisher");
}

/// #334/AK6: `describe` says that floor and ceiling are shares of the spending as entered, including housing.
#[test]
fn issue_334_ak6_describe_names_spending_including_housing() {
    for path in ["withdrawal.floor", "withdrawal.ceiling"] {
        let m = engine::describe::MEANINGS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, m)| *m);
        assert!(
            m.is_some_and(|m| m.contains("as entered, incl. housing")),
            "{path}: {m:?}"
        );
    }
}

/// #370: Own home instead of the rent: fix costs 1'100, mortgage at 0 %, amortization `amort` per quarter in `mode`
/// (paid at quarter end; indirect into the pillar 3a of a younger person). Housing share 1'100 (without amortization,
/// #264).
fn home(amort: f64, mode: &str) -> Value {
    let mut v = base(0.0, 100_000.0);
    v["realestate"]["properties"] = json!([ { "name": "Haus", "status": "owned", "price": 800_000, "worth": 800_000,
        "sell": "never", "fixCosts": 1100,
        "mortgage": { "tranches": [ { "amount": 400_000, "start": "2034-07", "periods": [
            { "type": "fixed", "term": 10, "rate": 0.0, "amort": amort, "amortMode": mode } ] } ] } } ]);
    if mode == "indirect" {
        v["household"]["persons"][0]["birth"] = json!("1971-07");
        v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 0 }]);
    }
    v
}

/// #370/AK2: The floor counts the housing costs without amortization: 7'200 including housing 1'100, floor 95 %,
/// amortization 2'500 per quarter → living plus housing without amortization 6'840 in every month of the quarter
/// (17'220 living per quarter, not 14'720); the amortization is paid in addition at quarter end, direct or indirect.
#[test]
fn issue_370_ak2_floor_counts_housing_without_amortization() {
    for mode in ["direct", "indirect"] {
        let with = run(&home(2500.0, mode));
        let without = run(&home(0.0, mode));
        for m in 1..=3 {
            let (a, b) = (rec(&with, 2035, m), rec(&without, 2035, m));
            assert!(a.at_floor && b.at_floor, "{mode}: Monat {m} auf Untergrenze");
            let amort = if m == 3 { 2500.0 } else { 0.0 };
            close(
                a.spending,
                b.spending + amort,
                &format!("{mode}: Ausgaben {m}.2035 mit Amortisation"),
            );
        }
        close(
            rec(&without, 2035, 3).spending,
            6840.0,
            &format!("{mode}: Ausgaben ohne Amortisation an der Untergrenze"),
        );
    }
}
