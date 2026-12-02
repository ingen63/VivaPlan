//! #131: Deductions from income: pillar 3a from the plan, proposal of the canton and own value, time-dependent.
//!
//! Made-up plan that can be recomputed by hand: start 2030-01, end 2031-12, no returns, no inflation, earned income
//! 100'000 per year, own tables with a flat income tax of 10 % (tax = 10 % of the taxable income), no wealth tax.

use engine::model::Plan;
use engine::sim::{MonthRecord, SimResult, Simulator, TaxBasis};
use engine::taxdata;
use engine::time::YearMonth;
use engine::validate::{validate, Severity};
use serde_json::{json, Value};

fn base() -> Value {
    json!({
        "project": { "name": "Abzüge" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01", "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2031-12", "fixed": true }
        ],
        "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
                     "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": 100_000.0 / 12.0, "spending": 1000 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0 } },
        "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [[0, 0.0]],
                   "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } }
    })
}

/// [`base`] in the mode «Wohnort» (Zurich, no church), with income `income` per year.
fn location(canton: &str, bfs: u32, income: f64) -> Value {
    let mut v = base();
    v["flows"]["income"] = json!(income / 12.0);
    v["taxes"]["mode"] = json!("location");
    v["taxes"]["location"] = json!({ "canton": canton, "municipality": bfs, "church": "none" });
    v
}

fn run(v: &Value) -> SimResult {
    let plan: Plan = serde_json::from_value(v.clone()).expect("plan readable");
    let s = Simulator::new(&plan).expect("plan valid");
    let path = engine::market::fixed_path(&s.fixed, s.start, s.months());
    s.run(&path, true)
}

fn december(r: &SimResult, y: i32) -> &MonthRecord {
    r.records.iter().find(|x| x.month == YearMonth::new(y, 12)).unwrap()
}

/// Assessed income tax of year `y`.
fn tax(r: &SimResult, y: i32) -> f64 {
    december(r, y).assessed_income
}

fn basis(r: &SimResult, y: i32) -> &TaxBasis {
    december(r, y).tax_basis.as_ref().expect("basis of the income tax")
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{what}: {a} instead of {b}");
}

fn own(amount: f64, rate: f64) -> Value {
    json!([{ "from": "start", "kind": "own", "amount": amount, "rate": rate }])
}

fn errors(v: &Value) -> Vec<(String, String)> {
    let plan: Plan = serde_json::from_value(v.clone()).expect("plan readable");
    validate(&plan)
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| (i.section.to_string(), i.field.clone().unwrap_or_default()))
        .collect()
}

/// #131/AK1, AK16: Income 100'000, other deductions 0, contribution 7'000 → tax as on 93'000 (10 % = 9'300).
#[test]
fn issue_131_ak1_pillar3a_contribution_is_deducted() {
    let mut v = base();
    v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 7000 }]);
    v["taxes"]["deductPillar3a"] = json!(true);
    let r = run(&v);
    close(tax(&r, 2030), 9300.0, "tax on 93'000");
    close(basis(&r, 2030).pillar3a, 7000.0, "deduction pillar 3a");
    close(basis(&r, 2030).taxable_canton, 93_000.0, "taxable");
}

/// #131/AK1: Two persons: each person's contribution counts (7'000 + 5'000); in the mode «Wohnort» for canton
/// and federal tax.
#[test]
fn issue_131_ak1_pillar3a_per_person_and_for_canton_and_federal() {
    let mut v = location("ZH", 261, 100_000.0);
    v["household"]["persons"] = json!([
        { "id": "A", "name": "A", "birth": "1980-01" }, { "id": "B", "name": "B", "birth": "1980-01" } ]);
    v["household"]["married"] = json!(true);
    v["partner"] = json!({ "income": 0, "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
                           "ahv": { "monthly": 0, "at": "ahv" } });
    v["pillar3a"] = json!([
        { "person": "A", "balance": 0, "rate": 0, "contribution": 7000 },
        { "person": "B", "balance": 0, "rate": 0, "contribution": 5000 } ]);
    let without = run(&v);
    v["taxes"]["deductPillar3a"] = json!(true);
    let with = run(&v);
    let (a, b) = (basis(&without, 2030), basis(&with, 2030));
    close(b.pillar3a, 12_000.0, "7'000 + 5'000");
    close(a.taxable_canton - b.taxable_canton, 12_000.0, "canton");
    close(a.taxable_federal - b.taxable_federal, 12_000.0, "federal");
    assert!(tax(&with, 2030) < tax(&without, 2030));
}

/// #131/AK1: The indirect amortization is a pillar 3a contribution too (4 × 750 + 3'000 = 6'000).
#[test]
fn issue_131_ak1_indirect_amortization_counts_as_pillar3a() {
    let mut v = base();
    v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 3000 }]);
    v["taxes"]["deductPillar3a"] = json!(true);
    v["realestate"] = json!({ "properties": [ { "name": "Haus", "status": "owned", "price": 500_000, "worth": 800_000,
        "sell": "never", "fixCosts": 0, "mortgage": { "tranches": [ { "name": "T", "amount": 400_000, "start": "2030-01",
        "periods": [ { "type": "fixed", "term": 20, "rate": 0, "amort": 750, "amortMode": "indirect" } ] } ] } } ] });
    let r = run(&v);
    close(
        basis(&r, 2030).pillar3a,
        6000.0,
        "contribution and indirect amortization",
    );
    close(tax(&r, 2030), 9400.0, "tax on 94'000");
}

/// #131/AK2: Without `deductPillar3a` the contribution is not deducted (tax on 100'000).
#[test]
fn issue_131_ak2_pillar3a_deduction_can_be_switched_off() {
    let mut v = base();
    v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 7000 }]);
    close(tax(&run(&v), 2030), 10_000.0, "missing: no deduction");
    v["taxes"]["deductPillar3a"] = json!(false);
    close(tax(&run(&v), 2030), 10_000.0, "switched off");
}

/// #131/AK3, AK16: Time-dependent rows: own value 10'000 from the start, 20'000 from 2031 → taxable 90'000 and
/// 80'000; #344: a row from July counts its whole amount per year in its first year (12'000).
#[test]
fn issue_131_ak3_rows_apply_from_their_point_in_time() {
    let mut v = base();
    v["taxes"]["deductions"] = json!([
        { "from": "start", "kind": "own", "amount": 10_000 },
        { "from": "2031-01", "kind": "own", "amount": 20_000 } ]);
    let r = run(&v);
    close(tax(&r, 2030), 9000.0, "2030 on 90'000");
    close(tax(&r, 2031), 8000.0, "2031 on 80'000");
    v["taxes"]["deductions"] = json!([
        { "from": "start", "kind": "own", "amount": 0 },
        { "from": "2030-07", "kind": "own", "amount": 12_000 } ]);
    let r = run(&v);
    close(basis(&r, 2030).own, 12_000.0, "first year in full (#344)");
    close(basis(&r, 2031).own, 12_000.0, "whole year");
}

/// #131/AK4, AK5: A row «Vorschlag des Kantons» computes with the rules of the tax data file: the deduction for
/// canton and federal tax and its parts (insurance premiums, professional expenses) as in the file.
#[test]
fn issue_131_ak5_proposal_of_the_canton_with_parts() {
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = json!([{ "from": "start", "kind": "canton" }]);
    let r = run(&v);
    let b = basis(&r, 2030);
    assert_eq!(b.proposal_share, 1.0, "whole year with the proposal");
    let resolved = taxdata::builtin()
        .resolve(&serde_json::from_value(v["taxes"]["location"].clone()).unwrap(), false)
        .unwrap();
    let income = b.income;
    let (pc, pf) = resolved.proposal(income, &[income], 1.0);
    close(b.proposal_canton, pc, "canton");
    close(b.proposal_federal, pf, "federal");
    // ZH, single, working: insurance 2'900 + professional expenses 3 % of 100'000 = 3'000 (2'000 to 4'000)
    close(pc, 2900.0 + 3000.0, "ZH by hand");
    let part = |parts: &[(String, f64)], k: &str| parts.iter().find(|p| p.0 == k).map_or(0.0, |p| p.1);
    close(part(&b.parts_canton, "insurance"), 2900.0, "insurance canton");
    close(part(&b.parts_canton, "professional"), 3000.0, "professional canton");
    // federal: insurance 1'800 + 3'000
    close(part(&b.parts_federal, "insurance"), 1800.0, "insurance federal");
    close(b.parts_federal.iter().map(|p| p.1).sum::<f64>(), pf, "parts federal");
    close(
        tax(&r, 2030),
        resolved.income_tax_on(income - pc, income - pf, 1.0),
        "tax",
    );
}

/// #131/AK6, AK16: Own value 40'000 with income 120'000 → tax as on 80'000, for canton and federal tax; with a share of
/// the income (25 % of 120'000 = 30'000).
#[test]
fn issue_131_ak6_own_value_for_canton_and_federal() {
    let mut v = base();
    v["flows"]["income"] = json!(10_000);
    v["taxes"]["deductions"] = own(40_000.0, 0.0);
    close(tax(&run(&v), 2030), 8000.0, "own tables: tax on 80'000");
    v["taxes"]["deductions"] = own(0.0, 0.25);
    close(tax(&run(&v), 2030), 9000.0, "25 %: tax on 90'000");

    let mut v = location("ZH", 261, 120_000.0);
    v["taxes"]["deductions"] = own(40_000.0, 0.0);
    let r = run(&v);
    let b = basis(&r, 2030);
    close(b.taxable_canton, 80_000.0, "canton");
    close(b.taxable_federal, 80_000.0, "federal");
    assert_eq!(b.proposal_canton, 0.0);
    assert!(b.parts_canton.is_empty() && b.parts_federal.is_empty() && b.proposal_share == 0.0);
    let resolved = taxdata::builtin()
        .resolve(&serde_json::from_value(v["taxes"]["location"].clone()).unwrap(), false)
        .unwrap();
    close(tax(&r, 2030), resolved.income_tax_on(80_000.0, 80_000.0, 1.0), "tax");
}

/// #131/AK6: With «Tarife mit der Teuerung» the own value grows with the price index (prices of the start).
#[test]
fn issue_131_ak6_own_value_grows_with_indexed_tariffs() {
    let mut v = base();
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    v["taxes"]["deductions"] = own(10_000.0, 0.0);
    close(basis(&run(&v), 2031).own, 10_000.0, "nominal without the check box");
    v["taxes"]["indexed"] = json!(true);
    let r = run(&v);
    let idx = december(&r, 2031).price_index;
    assert!(idx > 1.03);
    close(basis(&r, 2031).own, 10_000.0 * idx, "indexed");
}

/// #131/AK8: An own value stays when canton or marital status change; a proposal is computed anew.
#[test]
fn issue_131_ak8_own_value_stays_proposal_changes() {
    let taxable = |canton: &str, bfs: u32, kind: &str| {
        let mut v = location(canton, bfs, 100_000.0);
        v["taxes"]["deductions"] = json!([{ "from": "start", "kind": kind, "amount": 15_000 }]);
        basis(&run(&v), 2030).taxable_canton
    };
    close(taxable("ZH", 261, "own"), 85_000.0, "ZH own");
    close(taxable("TI", 5192, "own"), 85_000.0, "TI own");
    assert_ne!(taxable("ZH", 261, "canton"), taxable("TI", 5192, "canton"));
}

/// #131/AK10: Mortgage interest is not deducted automatically (rate 2 % on 400'000, taxable stays the income).
#[test]
fn issue_131_ak10_no_automatic_mortgage_interest() {
    let mut v = base();
    v["taxes"]["deductPillar3a"] = json!(true);
    v["realestate"] = json!({ "properties": [ { "name": "Haus", "status": "owned", "price": 500_000, "worth": 800_000,
        "sell": "never", "fixCosts": 0, "mortgage": { "tranches": [ { "name": "T", "amount": 400_000, "start": "2030-01",
        "periods": [ { "type": "fixed", "term": 20, "rate": 0.02 } ] } ] } } ] });
    let r = run(&v);
    close(basis(&r, 2030).taxable_canton, 100_000.0, "without interest");
    close(tax(&r, 2030), 10_000.0, "tax");
}

/// #131/AK11: With own tables there is no proposal: a row «canton» deducts nothing.
#[test]
fn issue_131_ak11_no_proposal_with_own_tables() {
    let mut v = base();
    v["taxes"]["deductions"] = json!([{ "from": "start", "kind": "canton" }]);
    let r = run(&v);
    assert_eq!(basis(&r, 2030).proposal_canton, 0.0);
    close(tax(&r, 2030), 10_000.0, "no deduction");
    assert!(errors(&v).is_empty());
}

/// #131/AK12: The taxable income never becomes negative (own value 200'000 on 100'000).
#[test]
fn issue_131_ak12_taxable_income_not_negative() {
    let mut v = base();
    v["taxes"]["deductions"] = own(200_000.0, 0.0);
    let r = run(&v);
    assert_eq!(basis(&r, 2030).taxable_canton, 0.0);
    assert_eq!(tax(&r, 2030), 0.0);
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = own(200_000.0, 0.0);
    let b = basis(&run(&v), 2030).clone();
    assert_eq!((b.taxable_canton, b.taxable_federal), (0.0, 0.0));
}

/// #131/AK13: Existing plans compute as before: mode «Wohnort» without rows = proposal of the canton throughout (bit
/// for bit as #63), own tables without rows = no deductions and no basis in the result; the file stays without the new
/// fields.
#[test]
fn issue_131_ak13_existing_plans_unchanged() {
    let v = location("BE", 351, 90_000.0);
    let before = run(&v);
    let resolved = taxdata::builtin()
        .resolve(&serde_json::from_value(v["taxes"]["location"].clone()).unwrap(), false)
        .unwrap();
    let income = basis(&before, 2030).income;
    assert_eq!(tax(&before, 2030), resolved.income_tax(income, &[income], 1.0));
    let mut explicit = v.clone();
    explicit["taxes"]["deductions"] = json!([{ "from": "start", "kind": "canton" }]);
    let after = run(&explicit);
    for (a, b) in before.records.iter().zip(&after.records) {
        assert_eq!(a.assessed_income, b.assessed_income, "{}", a.month);
    }

    let r = run(&base());
    assert!(r.records.iter().all(|x| x.tax_basis.is_none()));
    let plan: Plan = serde_json::from_value(base()).unwrap();
    let out = serde_json::to_value(&plan).unwrap();
    assert!(out["taxes"].get("deductions").is_none() && out["taxes"].get("deductPillar3a").is_none());
}

/// #131/AK14: Negative amount, negative share or share above 100 % are errors in the section «Steuern».
#[test]
fn issue_131_ak14_invalid_values_are_errors() {
    for (row, field) in [
        (json!({ "from": "start", "kind": "own", "amount": -1 }), "amount"),
        (json!({ "from": "start", "kind": "own", "rate": -0.1 }), "rate"),
        (json!({ "from": "start", "kind": "own", "rate": 1.5 }), "rate"),
    ] {
        let mut v = base();
        v["taxes"]["deductions"] = json!([{ "from": "start", "kind": "own", "amount": 0 }, row]);
        assert_eq!(
            errors(&v),
            vec![("taxes".to_string(), format!("taxes.deductions.1.{field}"))]
        );
    }
    let mut v = base();
    v["taxes"]["deductions"] = json!([{ "from": "nirgends", "kind": "own" }]);
    assert!(errors(&v).iter().any(|e| e.0 == "taxes"));
}

/// #131/AK15: The basis shows income, deductions by origin and taxable income (own tables: same for both).
#[test]
fn issue_131_ak15_basis_by_origin() {
    let mut v = base();
    v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 7000 }]);
    v["taxes"]["deductPillar3a"] = json!(true);
    v["taxes"]["deductions"] = own(10_000.0, 0.0);
    let r = run(&v);
    let b = basis(&r, 2030);
    close(b.income, 100_000.0, "income");
    close(b.own, 10_000.0, "own value");
    close(b.pillar3a, 7000.0, "pillar 3a");
    close(b.taxable_canton, 83_000.0, "taxable");
    close(b.taxable_federal, 83_000.0, "taxable federal");
    // only in December
    assert!(r
        .records
        .iter()
        .filter(|x| x.month.month() != 12)
        .all(|x| x.tax_basis.is_none()));
    let json = serde_json::to_value(b).unwrap();
    for k in [
        "income",
        "proposalCanton",
        "own",
        "pillar3a",
        "taxableCanton",
        "taxableFederal",
    ] {
        assert!(json.get(k).is_some(), "{k}");
    }
}

/// #131: The net need of the 3-bucket strategy uses the same deductions (own value 10'000: income tax 4000/84000 on
/// 86'500 − 10'000).
#[test]
#[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
fn issue_131_net_need_uses_the_same_deductions() {
    let mut v = json!({
        "project": { "name": "3-Topf" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1965-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01" },
            { "id": "retire", "name": "Pensionierung", "kind": "date", "date": "2030-01" },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2033-12" }
        ],
        "pension": { "pk": { "capital": 1_000_000, "at": "retire", "lumpsum": 0, "conversion": 0.054 }, "ahv": { "monthly": 2_500, "at": "start" } },
        "flows": { "income": 0, "spending": 100_000.0 / 12.0 },
        "wealth": { "stocks": 600_000, "bonds": 200_000, "cash": 700_000, "stockShare": 0.6, "reserveMonths": 6 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0.06, "bonds": 0.01, "inflation": 0 } },
        "taxes": { "income": [[0, 4000.0 / 84000.0]], "wealth": [], "capital": [], "propertyGain": { "brackets": [], "reduction": 0.0 },
                   "deductions": [ { "from": "start", "kind": "own", "amount": 10_000 } ] },
        "withdrawal": { "strategy": "three_buckets", "buckets": { "cashYears": 2, "bondYears": 1, "refillThreshold": -1 } }
    });
    let need = |v: &Value, y: i32, m: u32| {
        let r = run(&crate::any_age(v.clone()));
        r.bucket_refills
            .iter()
            .find(|x| x.month == YearMonth::new(y, m))
            .unwrap()
            .basis
            .clone()
    };
    let rate = 4000.0 / 84000.0;
    close(need(&v, 2031, 1).income_tax, rate * 76_500.0, "income tax on 76'500");
    // the income tax of the need is rounded to centimes
    let less = |a: f64, b: f64, by: f64, what: &str| {
        assert!(
            (a - b - rate * by).abs() < 0.01,
            "{what}: {} instead of {}",
            a - b,
            rate * by
        );
    };
    // #131/AK1: planned pillar 3a contributions until before the person's milestone «AHV-Bezug» (65 in July 2031):
    // January to June = 6 × 500
    v["household"]["persons"][0]["birth"] = json!("1966-07");
    v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0, "contribution": 6000 }]);
    let without = need(&v, 2031, 1).income_tax;
    v["taxes"]["deductPillar3a"] = json!(true);
    less(
        without,
        need(&v, 2031, 1).income_tax,
        3000.0,
        "pillar 3a until the AHV payout",
    );
    // share of the income: 10 % of AHV (with the 13th pension), PK pension and earned income (12 × 2'000)
    v["flows"]["income"] = json!(2000);
    let b = need(&v, 2031, 1);
    close(b.earned, 24_000.0, "earned income");
    v["taxes"]["deductions"][0]["rate"] = json!(0.1);
    less(
        b.income_tax,
        need(&v, 2031, 1).income_tax,
        0.1 * (b.ahv + b.pk + b.earned),
        "10 % of the income",
    );
    // part of a year from the start in July: extrapolated to 12 months (6 × 500 × 2 = 6'000)
    v["milestones"][0]["date"] = json!("2030-07");
    v["milestones"][1]["date"] = json!("2030-07");
    v["household"]["persons"][0]["birth"] = json!("1970-01");
    v["taxes"]["deductions"][0]["rate"] = json!(0);
    let b = need(&v, 2030, 7);
    assert_eq!(b.months, 6);
    v["taxes"]["deductPillar3a"] = json!(false);
    less(
        need(&v, 2030, 7).income_tax,
        b.income_tax,
        6000.0,
        "pillar 3a extrapolated",
    );
    v["taxes"]["deductions"][0]["rate"] = json!(0.1);
    let c = need(&v, 2030, 7);
    v["taxes"]["deductions"][0]["rate"] = json!(0);
    let d = need(&v, 2030, 7);
    less(
        d.income_tax,
        c.income_tax,
        0.1 * (c.ahv + c.pk + c.earned),
        "share extrapolated",
    );
}

/// [`base`] from 2026-01 to 2028-12 with income 120'000 per year and own value 30'000 (#230/AK2).
fn three_years() -> Value {
    let mut v = base();
    v["milestones"][0]["date"] = json!("2026-01");
    v["milestones"][3]["date"] = json!("2028-12");
    v["flows"]["income"] = json!(10_000);
    v["taxes"]["deductions"] = own(30_000.0, 0.0);
    v
}

fn canton_row(extra: f64) -> Value {
    json!([{ "from": "start", "kind": "canton", "extra": extra }])
}

/// #230/AK1: «zusätzlich» is added to the proposal of the canton, for canton and federal tax (proposal + 3'000).
#[test]
fn issue_230_ak1_extra_added_to_proposal() {
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = canton_row(0.0);
    let r0 = run(&v);
    let b0 = basis(&r0, 2030);
    assert!(b0.proposal_canton > 0.0 && b0.extra == 0.0);
    v["taxes"]["deductions"] = canton_row(3000.0);
    let r1 = run(&v);
    let b1 = basis(&r1, 2030);
    close(b1.extra, 3000.0, "extra");
    close(b1.proposal_canton, b0.proposal_canton, "proposal unchanged");
    close(
        b1.proposal_canton + b1.extra,
        b0.proposal_canton + 3000.0,
        "deduction = proposal + 3'000",
    );
    close(b1.taxable_canton, b0.taxable_canton - 3000.0, "canton");
    close(b1.taxable_federal, b0.taxable_federal - 3000.0, "federal");
    assert!(tax(&r1, 2030) < tax(&r0, 2030));
}

/// #230/AK1: «zusätzlich» is in prices of the start and grows with «Tarife mit der Teuerung».
#[test]
fn issue_230_ak1_extra_grows_with_indexed_tariffs() {
    let mut v = location("ZH", 261, 100_000.0);
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    v["taxes"]["deductions"] = canton_row(3000.0);
    close(basis(&run(&v), 2031).extra, 3000.0, "nominal without the check box");
    v["taxes"]["indexed"] = json!(true);
    let r = run(&v);
    let idx = december(&r, 2031).price_index;
    assert!(idx > 1.03);
    close(basis(&r, 2031).extra, 3000.0 * idx, "indexed");
}

/// #230/AK1: A row «canton» with own tables has no proposal and no extra (as #131/AK11); the extra counts only for
/// the months of the row (#344: in its first year the whole amount per year).
#[test]
fn issue_230_ak1_extra_only_with_proposal_months() {
    let mut v = base();
    v["taxes"]["deductions"] = canton_row(3000.0);
    let b = basis(&run(&v), 2030).clone();
    assert_eq!(b.extra, 0.0);
    close(b.taxable_canton, 100_000.0, "own tables");
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = json!([
        { "from": "start", "kind": "own", "amount": 0 },
        { "from": "2030-07", "kind": "canton", "extra": 3000 }
    ]);
    close(basis(&run(&v), 2030).extra, 3000.0, "first year in full (#344)");
}

/// #230/AK2: Income 120'000, own value 30'000, one-off 50'000 in 2027 → taxable 40'000 in 2027, 90'000 otherwise.
#[test]
fn issue_230_ak2_one_off_in_its_tax_year() {
    let mut v = three_years();
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2027, "label": "PK-Einkauf", "amount": 50_000 }]);
    let r = run(&v);
    close(basis(&r, 2026).taxable_canton, 90_000.0, "2026");
    close(basis(&r, 2027).taxable_canton, 40_000.0, "2027");
    close(basis(&r, 2027).taxable_federal, 40_000.0, "2027 federal");
    close(basis(&r, 2027).one_off, 50_000.0, "one-off");
    close(basis(&r, 2028).taxable_canton, 90_000.0, "2028");
    assert_eq!(basis(&r, 2028).one_off, 0.0);
    close(tax(&r, 2027), 4000.0, "10 % of 40'000");
    close(tax(&r, 2026), 9000.0, "10 % of 90'000");
    // several in the same year are added; nominal (no growth with indexed tariffs)
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    v["taxes"]["indexed"] = json!(true);
    v["taxes"]["oneOffDeductions"] = json!([
        { "year": 2027, "label": "a", "amount": 20_000 },
        { "year": 2027, "label": "b", "amount": 30_000 }
    ]);
    close(basis(&run(&v), 2027).one_off, 50_000.0, "added, nominal");
}

/// #230/AK2: The one-off deduction also counts with a row «Vorschlag des Kantons» (mode «Wohnort»), for canton and
/// federal tax, and alone with own tables (the basis is then recorded).
#[test]
fn issue_230_ak2_one_off_with_proposal_and_without_rows() {
    let mut v = location("ZH", 261, 120_000.0);
    v["taxes"]["deductions"] = canton_row(0.0);
    let b0 = basis(&run(&v), 2030).clone();
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2030, "label": "Sanierung", "amount": 50_000 }]);
    let b1 = basis(&run(&v), 2030).clone();
    close(b1.taxable_canton, b0.taxable_canton - 50_000.0, "canton");
    close(b1.taxable_federal, b0.taxable_federal - 50_000.0, "federal");
    let mut v = base();
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2031, "label": "", "amount": 50_000 }]);
    let r = run(&v);
    close(basis(&r, 2030).taxable_canton, 100_000.0, "2030");
    close(basis(&r, 2031).taxable_canton, 50_000.0, "2031");
}

/// #230/AK3: The taxable income does not become negative (one-off above the income), in both modes.
#[test]
fn issue_230_ak3_taxable_income_not_negative() {
    let mut v = three_years();
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2027, "label": "", "amount": 500_000 }]);
    let r = run(&v);
    assert_eq!(basis(&r, 2027).taxable_canton, 0.0);
    assert_eq!(tax(&r, 2027), 0.0);
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = canton_row(500_000.0);
    let b = basis(&run(&v), 2030).clone();
    assert_eq!((b.taxable_canton, b.taxable_federal), (0.0, 0.0));
}

/// #230/AK4: The basis has «zusätzlich» and «einmalig» as own values, also in the result (JSON `extra`, `oneOff`).
#[test]
fn issue_230_ak4_basis_shows_extra_and_one_off() {
    let mut v = location("ZH", 261, 120_000.0);
    v["taxes"]["deductions"] = canton_row(3000.0);
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2030, "label": "Krankheitskosten", "amount": 8000 }]);
    let r = run(&v);
    let j = serde_json::to_value(basis(&r, 2030)).unwrap();
    assert_eq!(j["extra"], json!(3000.0));
    assert_eq!(j["oneOff"], json!(8000.0));
    let b = basis(&r, 2030);
    close(
        b.income - b.taxable_canton,
        b.proposal_canton + b.extra + b.one_off,
        "deductions = proposal + extra + one-off",
    );
}

/// #230/AK5: The estimate of the net need (3 buckets) uses the extra of the ongoing rows; a one-off deduction of the
/// year does not change it.
#[test]
fn issue_230_ak5_net_need_ongoing_only() {
    let mut v = json!({
        "project": { "name": "3-Topf" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1965-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01" },
            { "id": "retire", "name": "Pensionierung", "kind": "date", "date": "2030-01" },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2033-12" }
        ],
        "pension": { "pk": { "capital": 1_000_000, "at": "retire", "lumpsum": 0, "conversion": 0.054 }, "ahv": { "monthly": 2_500, "at": "start" } },
        "flows": { "income": 0, "spending": 100_000.0 / 12.0 },
        "wealth": { "stocks": 600_000, "bonds": 200_000, "cash": 700_000, "stockShare": 0.6, "reserveMonths": 6 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0.06, "bonds": 0.01, "inflation": 0 } },
        "taxes": { "income": [[0, 4000.0 / 84000.0]], "wealth": [], "capital": [], "propertyGain": { "brackets": [], "reduction": 0.0 },
                   "mode": "location", "location": { "canton": "ZH", "municipality": 261, "church": "none" },
                   "deductions": [ { "from": "start", "kind": "canton" } ] },
        "withdrawal": { "strategy": "three_buckets", "buckets": { "cashYears": 2, "bondYears": 1, "refillThreshold": -1 } }
    });
    let need = |v: &Value| {
        let r = run(&crate::any_age(v.clone()));
        r.bucket_refills
            .iter()
            .find(|x| x.month == YearMonth::new(2031, 1))
            .unwrap()
            .basis
            .income_tax
    };
    let without = need(&v);
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2031, "label": "", "amount": 50_000 }]);
    assert_eq!(need(&v), without, "one-off: not in the estimate");
    // the one-off counts in the assessment of its tax year
    let r = run(&crate::any_age(v.clone()));
    close(basis(&r, 2031).one_off, 50_000.0, "assessment 2031");
    v["taxes"]["deductions"][0]["extra"] = json!(10_000);
    assert!(need(&v) < without - 1.0, "extra lowers the estimated income tax");
}

/// #230/AK6: Negative amounts and a tax year outside the simulation are errors at the field.
#[test]
fn issue_230_ak6_invalid_values_are_errors() {
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = canton_row(-1.0);
    assert_eq!(
        errors(&v),
        vec![("taxes".to_string(), "taxes.deductions.0.extra".to_string())]
    );
    for (row, field) in [
        (json!({ "year": 2030, "label": "", "amount": -1 }), "amount"),
        (json!({ "year": 2029, "label": "", "amount": 1 }), "year"),
        (json!({ "year": 2032, "label": "", "amount": 1 }), "year"),
    ] {
        let mut v = base();
        v["taxes"]["oneOffDeductions"] = json!([{ "year": 2031, "label": "", "amount": 0 }, row]);
        assert_eq!(
            errors(&v),
            vec![("taxes".to_string(), format!("taxes.oneOffDeductions.1.{field}"))]
        );
    }
    let mut v = base();
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2030, "amount": 1 }, { "year": 2031, "amount": 1 }]);
    assert!(errors(&v).is_empty(), "first and last year of the simulation");
}

/// #230/AK7: Plans without the new fields keep them out of the file (no `extra`, no `oneOffDeductions`).
#[test]
fn issue_230_ak7_existing_plans_unchanged() {
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = canton_row(0.0);
    let plan: Plan = serde_json::from_value(v).unwrap();
    let out = serde_json::to_value(&plan).unwrap();
    assert!(out["taxes"].get("oneOffDeductions").is_none());
    assert!(out["taxes"]["deductions"][0].get("extra").is_none());
}

/// #344/AK2: Start 01.2026, own value 50'000 per year from 11.2026, next row from 01.2027 with 0: the deduction counts
/// 50'000 in 2026 and nothing in 2027 (also for the federal tax); without the next row 50'000 in 2027 as well.
#[test]
fn issue_344_ak2_row_from_a_month_counts_in_its_tax_year() {
    let mut v = three_years();
    v["taxes"]["deductions"] = json!([
        { "from": "2026-11", "kind": "own", "amount": 50_000 },
        { "from": "2027-01", "kind": "own", "amount": 0 } ]);
    let r = run(&v);
    close(basis(&r, 2026).own, 50_000.0, "2026");
    close(basis(&r, 2026).taxable_canton, 70_000.0, "2026 canton");
    close(basis(&r, 2026).taxable_federal, 70_000.0, "2026 federal");
    assert_eq!(basis(&r, 2027).own, 0.0);
    close(basis(&r, 2027).taxable_canton, 120_000.0, "2027");
    close(tax(&r, 2026), 7000.0, "10 % of 70'000");
    v["taxes"]["deductions"] = json!([{ "from": "2026-11", "kind": "own", "amount": 50_000 }]);
    let r = run(&v);
    close(basis(&r, 2026).own, 50_000.0, "2026 without next row");
    close(basis(&r, 2027).own, 50_000.0, "2027 whole year");
    close(basis(&r, 2028).own, 50_000.0, "2028 whole year");
}

/// #344/AK2: In a following year the amount per year counts up to the next row (3 of 12 months of 12'000), the next
/// row counts in full in its first year; two rows starting in the same year both count in full.
#[test]
fn issue_344_ak2_following_year_up_to_the_next_row() {
    let mut v = three_years();
    v["taxes"]["deductions"] = json!([
        { "from": "2026-07", "kind": "own", "amount": 12_000 },
        { "from": "2027-04", "kind": "own", "amount": 24_000 },
        { "from": "2028-03", "kind": "own", "amount": 6000 },
        { "from": "2028-09", "kind": "own", "amount": 1200 } ]);
    let r = run(&v);
    close(basis(&r, 2026).own, 12_000.0, "2026");
    close(basis(&r, 2027).own, 3000.0 + 24_000.0, "2027");
    close(basis(&r, 2028).own, 24_000.0 * 2.0 / 12.0 + 6000.0 + 1200.0, "2028");
}

/// #344/AK2: The additional amount to the proposal of the canton from a month counts in full in its tax year.
#[test]
fn issue_344_ak2_extra_from_a_month_in_its_tax_year() {
    let mut v = location("ZH", 261, 100_000.0);
    v["taxes"]["deductions"] = json!([
        { "from": "start", "kind": "canton" },
        { "from": "2030-11", "kind": "canton", "extra": 50_000 },
        { "from": "2031-01", "kind": "canton" } ]);
    let r = run(&v);
    close(basis(&r, 2030).extra, 50_000.0, "2030");
    assert_eq!(basis(&r, 2031).extra, 0.0);
    assert_eq!(basis(&r, 2030).proposal_share, 1.0);
}

/// #344/AK3: A one-off deduction with tax year 2026 counts in 2026 and not in 2027.
#[test]
fn issue_344_ak3_one_off_counts_in_its_tax_year() {
    let mut v = three_years();
    v["taxes"]["deductions"] = json!([]);
    v["taxes"]["oneOffDeductions"] = json!([{ "year": 2026, "label": "", "amount": 50_000 }]);
    let r = run(&v);
    close(basis(&r, 2026).one_off, 50_000.0, "2026");
    close(basis(&r, 2026).taxable_canton, 70_000.0, "2026 taxable");
    assert_eq!(basis(&r, 2027).one_off, 0.0);
    close(basis(&r, 2027).taxable_canton, 120_000.0, "2027 taxable");
}
