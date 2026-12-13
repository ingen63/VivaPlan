//! #430: Taxes in the part years at the start and at the end of the plan: the taxable income of the plan months is
//! converted to 12 months for the rate, the tax is the share m/12 of the tax of a whole year; the wealth tax is m/12
//! of the tax on the wealth at the end of the part year. A plan ending before December is assessed in its last month.
//!
//! Made-up plans that can be recomputed by hand: one person born 1980-01, no returns, no inflation, no spending, own
//! tables unless noted.

use crate::common::{close, run, run_any_age};
use engine::digest::{yearly, StoredRun, Yearly};
use engine::sim::{MonthRecord, SimResult};
use engine::time::YearMonth;
use serde_json::{json, Value};

/// Table of rates (made up): 5 % at 0 rising to 10 % at 40'000 and above (rate on the whole amount).
const STEPPED: [[f64; 2]; 2] = [[0.0, 0.05], [40_000.0, 0.1]];

/// Plan from `start` to `end`, earned income `income` per year, flat income tax of 10 %.
fn plan(start: &str, end: &str, income: f64) -> Value {
    json!({
        "project": { "name": "Teiljahr" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": start, "fixed": true },
            { "id": "retire", "name": "Bezug Pensionskasse", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "name": "AHV-Bezug", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "name": "Ende", "kind": "date", "date": end, "fixed": true }
        ],
        "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
                     "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": income / 12.0, "spending": 0 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0 } },
        "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [[0, 0.0]],
                   "propertyGain": { "brackets": [[0, 0]], "reduction": 0.0 } }
    })
}

/// [`plan`] in the mode «Wohnort» (Zurich, reformed church: canton, municipality, church and federal tax).
fn location(start: &str, end: &str, income: f64) -> Value {
    let mut v = plan(start, end, income);
    v["taxes"]["mode"] = json!("location");
    v["taxes"]["location"] = json!({ "canton": "ZH", "municipality": 261, "church": "reformed" });
    v
}

fn rec(r: &SimResult, y: i32, m: u32) -> &MonthRecord {
    r.records
        .iter()
        .find(|x| x.month == YearMonth::new(y, m))
        .expect("month of the plan")
}

fn years(r: &SimResult) -> Yearly {
    yearly(&StoredRun {
        summary: r.summary.clone(),
        records: r.records.clone(),
        ..Default::default()
    })
}

/// #430/AK1: the example of the issue: start in October, 3 plan months, taxable 15'000 → rate of 60'000; the tax on
/// 60'000 is 6'000 (flat 10 %), the tax of the start year 1'500.
#[test]
fn issue_430_ak1_example_start_in_october() {
    let r = run(plan("2030-10", "2031-12", 60_000.0));
    let dec = rec(&r, 2030, 12);
    close(dec.assessed_income, 1_500.0, "tax of the start year");
    close(dec.assessed_taxable, 15_000.0, "taxable income of the plan months");
    // the following full year is unchanged
    close(rec(&r, 2031, 12).assessed_income, 6_000.0, "full year");
}

/// #430/AK1: with a table of rising rates the higher rate of the converted income applies: 15'000 × 12/3 = 60'000 →
/// 10 %, tax 6'000 × 3/12 = 1'500 (without the conversion 6.875 % of 15'000 = 1'031.25).
#[test]
fn issue_430_ak1_stepped_table_uses_the_higher_rate() {
    let mut v = plan("2030-10", "2031-12", 60_000.0);
    v["taxes"]["income"] = json!(STEPPED);
    let r = run(&v);
    close(rec(&r, 2030, 12).assessed_income, 1_500.0, "rate of 60'000");
    // a full year with the income of the plan months only (15'000) pays the lower rate
    let mut low = plan("2030-01", "2030-12", 15_000.0);
    low["taxes"]["income"] = json!(STEPPED);
    close(rec(&run(&low), 2030, 12).assessed_income, 1_031.25, "rate of 15'000");
}

/// #430/AK1, AK7: canton, municipality, church and federal tax (mode «Wohnort», Zurich): the start year with 3 months
/// pays 3/12 of the tax of the following full year with the same income, for one person, a married couple with two
/// persons and a married person planned alone. The proposal of the canton counts 3/12 as well.
#[test]
fn issue_430_ak1_ak7_location_households() {
    let single = location("2030-10", "2031-12", 120_000.0);
    let mut couple = single.clone();
    couple["household"]["married"] = json!(true);
    couple["household"]["persons"] = json!([
        { "id": "A", "name": "A", "birth": "1980-01" },
        { "id": "B", "name": "B", "birth": "1982-01" }
    ]);
    couple["partner"] = json!({
        "income": 40_000.0 / 12.0,
        "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": 0, "at": "never" }
    });
    let mut alone = single.clone();
    alone["household"]["married"] = json!(true);
    alone["household"]["marriedNoted"] = json!(true);
    let mut taxes = Vec::new();
    for (name, v) in [("single", single), ("couple", couple), ("alone", alone)] {
        let r = run_any_age(&v);
        let (part, full) = (rec(&r, 2030, 12), rec(&r, 2031, 12));
        assert!(full.assessed_income > 10_000.0, "{name}: {}", full.assessed_income);
        close(part.assessed_income, full.assessed_income * 3.0 / 12.0, name);
        let (bp, bf) = (part.tax_basis.as_ref().unwrap(), full.tax_basis.as_ref().unwrap());
        assert!(bf.proposal_canton > 0.0 && bf.proposal_federal > 0.0, "{name}");
        close(bp.proposal_canton, bf.proposal_canton * 3.0 / 12.0, name);
        close(bp.proposal_federal, bf.proposal_federal * 3.0 / 12.0, name);
        close(bp.taxable_federal, bf.taxable_federal * 3.0 / 12.0, name);
        taxes.push(full.assessed_income);
    }
    // married tariffs: the married person alone pays less than the single person
    assert!(taxes[2] < taxes[0] - 100.0, "{taxes:?}");
}

/// #430/AK2: amounts per year count 3/12 in the part year: 4'000 → 1'000; taxable 14'000, rate of 56'000, tax 1'400.
/// #344: a row starting in a later month of the part year counts its amount per year, then 3/12, not cut twice.
#[test]
fn issue_430_ak2_deductions_per_year_count_in_part() {
    let mut v = plan("2030-10", "2031-12", 60_000.0);
    v["taxes"]["deductions"] = json!([{ "from": "start", "kind": "own", "amount": 4_000 }]);
    let r = run(&v);
    let dec = rec(&r, 2030, 12);
    let b = dec.tax_basis.as_ref().unwrap();
    close(b.own, 1_000.0, "own value 4'000 × 3/12");
    close(b.taxable_canton, 14_000.0, "taxable");
    close(dec.assessed_income, 1_400.0, "tax");
    close(rec(&r, 2031, 12).tax_basis.as_ref().unwrap().own, 4_000.0, "full year");
    v["taxes"]["deductions"] = json!([
        { "from": "start", "kind": "own", "amount": 0 },
        { "from": "2030-11", "kind": "own", "amount": 4_000 }
    ]);
    let r = run(&v);
    close(
        rec(&r, 2030, 12).tax_basis.as_ref().unwrap().own,
        1_000.0,
        "row from November",
    );
}

/// #430/AK3: the plan ends in June: the six months (taxable 30'000, rate of 60'000, tax 6'000) are assessed in June
/// and paid at once: tax of the last year 3'000.
#[test]
fn issue_430_ak3_end_in_june() {
    let r = run(plan("2030-01", "2031-06", 60_000.0));
    let june = rec(&r, 2031, 6);
    close(june.assessed_income, 3_000.0, "assessed in the last month");
    close(june.tax_income, 3_000.0, "paid in the last month");
    close(june.assessed_taxable, 30_000.0, "taxable of six months");
    let y = years(&r);
    let last = y.nominal.last().unwrap();
    assert_eq!(last.year, 2031);
    close(last.tax_income, 3_000.0, "taxIncome of the last year");
    // the tax of 2030 was paid in May
    close(rec(&r, 2031, 5).tax_income, 6_000.0, "previous year in May");
}

/// #430/AK3: the plan ends in March: the open tax of the previous year (6'000) and the tax of the three months (1'500)
/// are paid in the last month.
#[test]
fn issue_430_ak3_end_in_march_pays_with_the_previous_year() {
    let r = run(plan("2030-01", "2031-03", 60_000.0));
    let march = rec(&r, 2031, 3);
    close(march.assessed_income, 1_500.0, "part year");
    close(march.tax_income, 7_500.0, "previous year and part year");
    close(r.summary.taxes_total, 7_500.0, "all taxes");
}

/// #430/AK4: wealth 500'000, rate 0.2 %, 3 months: 250 at the end of December of the start year; in the end year
/// (3 months) 3/12 of the tax on the wealth at the end of the plan.
#[test]
fn issue_430_ak4_wealth_tax_in_part_years() {
    let mut v = plan("2030-10", "2032-03", 0.0);
    v["wealth"]["cash"] = json!(500_000);
    v["taxes"]["wealth"] = json!([[0, 0.002]]);
    let r = run(&v);
    close(rec(&r, 2030, 12).assessed_wealth, 250.0, "start year");
    // 2031 full year on 499'750 (after paying 250 in May); the end year on the same wealth (2031 paid at the end)
    close(rec(&r, 2031, 12).assessed_wealth, 999.5, "full year");
    close(rec(&r, 2032, 3).assessed_wealth, 249.875, "end year");
}

/// #430/AK5: lump sums of the pension fund and of the pillar 3a with their own tax are not converted: capital tax
/// 5 % of 250'000 = 12'500 in November of the start year; the income tax only on the earned income (15'000 → 1'500).
#[test]
fn issue_430_ak5_capital_payouts_not_converted() {
    let mut v = plan("2030-10", "2031-12", 60_000.0);
    v["household"]["persons"][0]["birth"] = json!("1966-01");
    v["milestones"][1] = json!({ "id": "retire", "name": "Bezug Pensionskasse", "kind": "date", "date": "2030-11" });
    v["pension"]["pk"] = json!({ "capital": 200_000, "at": "retire", "lumpsum": 1.0, "conversion": 0 });
    v["pillar3a"] = json!([{ "person": "A", "balance": 50_000, "rate": 0, "payouts": [ { "date": "2030-11" } ] }]);
    v["taxes"]["capital"] = json!([[0, 0.05]]);
    let r = run_any_age(&v);
    let capital: f64 = r.records.iter().map(|m| m.tax_capital).sum();
    close(capital, 12_500.0, "capital tax");
    close(
        rec(&r, 2030, 12).assessed_income,
        1_500.0,
        "income tax without the lump sums",
    );
}

/// #430/AK6: no income in the part year: tax 0, no NaN; start in December (m = 1): factor 12, finite: 5'000 → 60'000
/// → 10 % → 6'000 × 1/12 = 500.
#[test]
fn issue_430_ak6_zero_income_and_start_in_december() {
    let r = run(plan("2030-10", "2031-12", 0.0));
    let dec = rec(&r, 2030, 12);
    assert_eq!(dec.assessed_income, 0.0);
    assert_eq!(dec.assessed_taxable, 0.0);
    let mut v = plan("2030-12", "2031-12", 60_000.0);
    v["taxes"]["income"] = json!(STEPPED);
    let r = run(&v);
    let dec = rec(&r, 2030, 12);
    assert!(dec.assessed_income.is_finite());
    close(dec.assessed_income, 500.0, "start in December");
    close(dec.assessed_taxable, 5_000.0, "taxable of one month");
}

/// #430/AK8: a plan from January to December computes as before: the tax of a whole year on the income of the year.
#[test]
fn issue_430_ak8_full_years_unchanged() {
    let mut v = plan("2030-01", "2031-12", 60_000.0);
    v["taxes"]["income"] = json!(STEPPED);
    v["taxes"]["deductions"] = json!([{ "from": "start", "kind": "own", "amount": 4_000 }]);
    let r = run(&v);
    for y in [2030, 2031] {
        let dec = rec(&r, y, 12);
        close(dec.assessed_income, 5_600.0, "10 % of 56'000");
        close(dec.tax_basis.as_ref().unwrap().own, 4_000.0, "own value");
    }
    // the only assessments are those of December
    let assessed: Vec<_> = r
        .records
        .iter()
        .filter(|m| m.assessed_income > 0.0)
        .map(|m| m.month)
        .collect();
    assert_eq!(assessed, vec![YearMonth::new(2030, 12), YearMonth::new(2031, 12)]);
}
