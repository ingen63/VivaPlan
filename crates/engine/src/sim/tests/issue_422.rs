//! #422/AK1: Compiling the plan, the withdrawal, the mortgage estimate and the 13th AHV pension – cases the mutation
//! test of 6.12.2026 found untested. The plans are made up.

use crate::sim::*;
use serde_json::{json, Value};

fn simulator(v: &Value) -> Simulator {
    Simulator::new(&serde_json::from_value(v.clone()).unwrap()).unwrap()
}

fn ym(y: i32, m: u32) -> YearMonth {
    YearMonth::new(y, m)
}

/// One person (born 1980-01), 2030-01 to 2032-12, own tables with 10 % income tax, no wealth.
fn plan() -> Value {
    json!({
        "project": { "name": "M" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "kind": "date", "date": "2030-01" },
            { "id": "end", "kind": "date", "date": "2032-12" }
        ],
        "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "start" } },
        "flows": { "income": 0, "spending": 0 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
        "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [], "propertyGain": { "brackets": [[0, 0]] } },
        "limits": { "pillar3aMax": 7000 }
    })
}

/// The plan for a couple A and B (B born 1982-01) without pillar 3a accounts in the plan.
fn couple() -> Value {
    let mut v = plan();
    v["household"]["persons"] = json!([
        { "id": "A", "name": "Anna", "birth": "1980-01" },
        { "id": "B", "name": "Beat", "birth": "1982-01" }
    ]);
    v["partner"] = json!({
        "income": 0,
        "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": 0, "at": "start" }
    });
    v
}

/// Owned house without fix costs, tranche of 100'000 from 2031-01 with two periods at 0 %: 300 per quarter for one
/// year, then 600; `pillar3a`: person of the indirect amortization (empty: not given).
fn house(v: &mut Value, mode: &str, pillar3a: &str) {
    let mut t = json!({ "name": "T", "amount": 100_000, "start": "2031-01", "periods": [
        { "type": "fixed", "term": 1, "rate": 0.0, "amort": 300, "amortMode": mode },
        { "type": "fixed", "term": 10, "rate": 0.0, "amort": 600, "amortMode": mode } ] });
    if !pillar3a.is_empty() {
        t["pillar3a"] = json!(pillar3a);
    }
    v["realestate"] = json!({ "properties": [ { "id": "h", "name": "H", "status": "owned", "price": 500_000,
        "fixCosts": 0, "sell": "never", "mortgage": { "tranches": [t] } } ] });
}

fn path(s: &Simulator) -> crate::market::MarketPath {
    crate::market::fixed_path(&s.fixed, s.start, s.months())
}

/// The factor of a variation scales floor and ceiling of a withdrawal rate.
#[test]
fn issue_422_ak1_factor_scales_floor_and_ceiling() {
    let mut v = plan();
    v["withdrawal"] = json!({ "strategy": "fixed_rate", "fixedRate": { "rate": 0.04 }, "floor": 0.9, "ceiling": 1.2 });
    v["flows"]["spendingFactor"] = json!(0.8);
    let d = simulator(&v).dynamic.expect("withdrawal rate");
    assert!((d.floor.unwrap() - 0.72).abs() < 1e-12);
    assert!((d.ceiling.unwrap() - 0.96).abs() < 1e-12);
}

/// With own tables and without deduction rows there is no deduction row (the empty row of the canton only exists with
/// a place of residence).
#[test]
fn issue_422_ak1_own_tables_have_no_deduction_row() {
    assert!(simulator(&plan()).tax.deductions.is_empty());
}

/// A couple without pillar 3a in the plan still has one account per person: name for the event texts, maximum and
/// person; a single person has no name suffix.
#[test]
fn issue_422_ak1_accounts_without_pillar3a_in_the_plan() {
    let s = simulator(&couple());
    assert_eq!(s.accounts.len(), 2);
    for (a, id) in s.accounts.iter().zip(["A", "B"]) {
        assert_ne!(a.who, crate::message::Arg::Null, "{id}");
        assert_eq!((a.max, a.person.as_str()), (7000.0, id));
        assert!(a.end.is_some());
    }
    assert_eq!(simulator(&plan()).accounts[0].who, crate::message::Arg::Null);
}

/// A tranche without a pillar 3a person amortizes into the pillar 3a of the first person.
#[test]
fn issue_422_ak1_tranche_without_person_goes_to_the_first() {
    let mut v = couple();
    house(&mut v, "indirect", "");
    assert_eq!(simulator(&v).props[0].tranches[0].account, 0);
    house(&mut v, "indirect", "B");
    assert_eq!(simulator(&v).props[0].tranches[0].account, 1);
}

/// With spending including housing the housing share grows with the price index like the indexed spending: the
/// reference is the entered 5'000 (living 4'000 + housing share 1'000) times 1.1.
#[test]
fn issue_422_ak1_bound_base_indexes_the_housing_share() {
    let mut v = plan();
    v["flows"]["spending"] = json!(5_000);
    let mut s = simulator(&v);
    s.spending_includes_housing = true;
    s.spending_indexed = true;
    s.housing_share = 1_000.0;
    let (base, housing) = s.bound_base(ym(2030, 6), 1.1, 50.0);
    assert!((base - 5_500.0).abs() < 1e-9, "{base}");
    assert_eq!(housing, 50.0);
}

/// The 13th AHV pension: nothing without a pension in December, even with shares accrued earlier in the year.
#[test]
fn issue_422_ak1_no_thirteenth_pension_without_pension_in_december() {
    let s = simulator(&plan());
    let p = path(&s);
    let mut r = Run::new(&s, &p, false);
    for m in 1..=11 {
        assert_eq!(r.thirteenth_ahv(ym(2030, m), 1_200.0), 0.0);
    }
    assert_eq!(r.thirteenth_ahv(ym(2030, 12), 0.0), 0.0);
    for m in 1..=11 {
        r.thirteenth_ahv(ym(2031, m), 1_200.0);
    }
    assert_eq!(r.thirteenth_ahv(ym(2031, 12), 1_200.0), 1_200.0);
}

/// The payout plan of a pillar 3a account carries the end of the pillar 3a.
#[test]
fn issue_422_ak1_pillar3a_view_has_the_end() {
    let s = simulator(&plan());
    let res = s.run(&path(&s), true);
    assert!(res.pillar3a[0].end.is_some());
    assert_eq!(res.pillar3a[0].end, s.accounts[0].end);
}

/// The estimate of the running housing costs counts the amortization of the running period: none before the first
/// one, a third of 300 in the first year, a third of 600 from its end.
#[test]
fn issue_422_ak1_running_estimate_takes_the_running_period() {
    let mut v = plan();
    house(&mut v, "direct", "");
    let s = simulator(&v);
    let p = path(&s);
    let mut r = Run::new(&s, &p, false);
    r.props[0].active = true;
    r.props[0].balances = vec![100_000.0];
    let at = |m| r.running_estimate(m, 0, usize::MAX, &[], 1.0);
    assert_eq!(at(ym(2030, 6)), 0.0);
    assert!((at(ym(2031, 6)) - 100.0).abs() < 1e-9);
    assert!((at(ym(2031, 12)) - 100.0).abs() < 1e-9);
    assert!((at(ym(2032, 1)) - 200.0).abs() < 1e-9);
}

/// Indirect amortization as a pillar 3a contribution: the running period, nothing on a repaid balance.
#[test]
fn issue_422_ak1_indirect_amortization_of_the_running_period() {
    let mut v = plan();
    house(&mut v, "indirect", "");
    let s = simulator(&v);
    let p = path(&s);
    let mut r = Run::new(&s, &p, false);
    r.props[0].active = true;
    r.props[0].balances = vec![100_000.0];
    let at = |r: &Run, m| {
        let mut d = YearDeductions::default();
        r.add_indirect_amortization(&mut d, m);
        d.pillar3a[0]
    };
    assert!((at(&r, ym(2031, 12)) - 100.0).abs() < 1e-9);
    assert!((at(&r, ym(2032, 1)) - 200.0).abs() < 1e-9);
    r.props[0].balances = vec![0.0];
    assert_eq!(at(&r, ym(2032, 1)), 0.0);
}

/// The estimate of the income tax caps the pillar 3a deduction with the index of the pillar 3a maximum, not with the
/// index of the tax tables: indirect amortization of 2'400 a year over the maximum of 7'000.
#[test]
fn issue_422_ak1_need_basis_caps_pillar3a_with_its_own_index() {
    let mut v = plan();
    v["flows"]["income"] = json!(10_000);
    v["taxes"]["deductPillar3a"] = json!(true);
    house(&mut v, "indirect", "");
    v["realestate"]["properties"][0]["mortgage"]["tranches"][0]["periods"][0]["amort"] = json!(3_000);
    let tax = |tax_indexed: bool| {
        let mut s = simulator(&v);
        s.pillar3a_max_indexed = false;
        s.tax_indexed = tax_indexed;
        let p = path(&s);
        let mut r = Run::new(&s, &p, false);
        r.props[0].active = true;
        r.props[0].balances = vec![100_000.0];
        r.infl_idx = 1.1;
        r.plan_basis(ym(2031, 1), 0.0, msg!(why_reservation_surplus)).income_tax
    };
    let (a, b) = (tax(false), tax(true));
    assert!(a > 0.0);
    assert!((a - b).abs() < 1e-9, "{a} {b}");
}

/// The floor does not set the living costs when it is exactly as high as the living costs (here both 0).
#[test]
fn issue_422_ak1_floor_equal_to_the_living_costs_does_not_set_them() {
    let mut v = plan();
    v["withdrawal"] = json!({ "strategy": "fixed_rate", "fixedRate": { "rate": 0.04 }, "floor": 0.9 });
    let s = simulator(&v);
    let d = s.dynamic.unwrap();
    let p = path(&s);
    let mut r = Run::new(&s, &p, false);
    r.budget = 0.0;
    assert_eq!(r.rule_living_bound(&d, ym(2030, 6), 0.0, 0.0, 0.0), (0.0, false));
}

/// No warning about negative liquid wealth while it stays exactly at 0 (owned house, income = spending).
#[test]
fn issue_422_ak1_no_warning_at_liquid_wealth_of_zero() {
    let mut v = plan();
    v["flows"] = json!({ "income": 3_000, "spending": 3_000 });
    v["taxes"]["income"] = json!([[0, 0]]);
    house(&mut v, "direct", "");
    v["realestate"]["properties"][0]["mortgage"]["tranches"] = json!([]);
    let s = simulator(&v);
    let res = s.run(&path(&s), true);
    assert!(res.records.iter().all(|r| r.liquid.abs() < 1e-9));
    assert!(!res.events.iter().any(|e| e.kind == EventKind::LiquidNegative));
}

/// A planned house bought in 2030-06 with 2'000'000 in cash: maximal mortgage, one tranche from the purchase with
/// indirect amortization of 900 per quarter into the pillar 3a of `pillar3a`.
fn planned_house(v: &mut Value, pillar3a: &str) {
    v["wealth"]["cash"] = json!(2_000_000);
    v["flows"]["income"] = json!(10_000);
    v["realestate"] = json!({
        "emergencyMonths": 0,
        "affordability": { "sustainability": 1, "imputedRate": 0.05, "fixCosts": 0, "wealthContribution": 0, "maxLoanToValue": 0.8 },
        "properties": [ { "id": "neu", "name": "Neu", "status": "planned", "price": 500_000, "buy": "2030-06",
            "fixCosts": 0, "inflation": false, "mortgage": { "amountMode": "maxLoan", "tranches": [
                { "name": "T", "amount": 0, "pillar3a": pillar3a, "periods": [
                    { "type": "fixed", "term": 10, "rate": 0.0, "amort": 900, "amortMode": "indirect" } ] } ] } } ] });
}

/// The tranches of a purchase amortize into the pillar 3a of the person they name.
#[test]
fn issue_422_ak1_purchase_amortizes_into_the_named_pillar3a() {
    let mut v = couple();
    planned_house(&mut v, "B");
    let s = simulator(&v);
    let res = s.run(&path(&s), true);
    let e = res
        .property_events
        .iter()
        .find(|e| e.price.is_some())
        .expect("purchase");
    assert!(e.mortgage.unwrap() > 0.0);
    let last = |a: usize| *res.pillar3a[a].balances.last().unwrap();
    assert_eq!(last(0), 0.0);
    assert!(last(1) > 0.0, "{}", last(1));
}

/// A planned property is bought in its month only: not before, not once it is active.
#[test]
fn issue_422_ak1_buys_in_only_the_month_of_a_planned_purchase() {
    let mut v = plan();
    planned_house(&mut v, "A");
    let s = simulator(&v);
    let p = path(&s);
    let mut r = Run::new(&s, &p, false);
    assert!(r.buys_in(0, ym(2030, 6)));
    assert!(!r.buys_in(0, ym(2030, 5)));
    r.props[0].active = true;
    assert!(!r.buys_in(0, ym(2030, 6)));
    r.props[0].active = false;
    r.props[0].done = true;
    assert!(!r.buys_in(0, ym(2030, 6)));
    let mut v = plan();
    house(&mut v, "direct", "");
    let s = simulator(&v);
    let p = path(&s);
    let r = Run::new(&s, &p, false);
    assert!(!r.props[0].active || !r.buys_in(0, ym(2031, 1)));
    assert!(!r.buys_in(0, ym(2031, 1)));
}
