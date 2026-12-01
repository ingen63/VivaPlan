//! #229: Tax value per property for the wealth tax.
//!
//! Made-up plan (`PlanBuilder::new`): start 2030-01, end 2039-12, no income, no spending, cash 100'000 (so no
//! emergency sale when the tax is paid), no returns; wealth tax flat 1 % (multiplier 1). The cash stays 100'000
//! until the first payment of the tax in May 2031, so the wealth tax assessed in December 2030 is 1 % of
//! 100'000 plus the property wealth.

use engine::model::Plan;
use engine::sim::{MonthRecord, SimResult, Simulator};
use engine::time::YearMonth;
use serde_json::{json, Value};

use crate::plan_builder::PlanBuilder;

/// Owned house: market value 1'000'000, price paid 800'000, mortgage 400'000 at 0 % without amortization, no fix
/// costs, never sold; `extra` sets further fields (for example `taxValue`).
fn house(extra: Value) -> Value {
    let mut h = json!({ "id": "h", "name": "Haus", "status": "owned", "price": 800_000, "worth": 1_000_000,
        "fixCosts": 0, "sell": "never",
        "mortgage": { "tranches": [ { "name": "T", "amount": 400_000, "start": "2029-01", "periods": [
            { "type": "fixed", "term": 20, "rate": 0.0, "amort": 0 } ] } ] } });
    for (k, v) in extra.as_object().expect("object") {
        h[k] = v.clone();
    }
    h
}

fn plan(property: Value) -> Value {
    PlanBuilder::new("Steuerwert")
        .property(property)
        .set(
            "taxes",
            json!({ "multiplier": 1.0, "income": [], "wealth": [[0, 0.01], [10_000_000, 0.01]], "capital": [],
                "propertyGain": { "brackets": [[0, 0.2]], "reduction": 0.0 } }),
        )
        .set(
            "wealth",
            json!({ "stocks": 0, "bonds": 0, "cash": 100_000, "stockShare": 1, "reserveMonths": 0 }),
        )
        .build()
}

fn run(v: &Value) -> SimResult {
    let plan: Plan = serde_json::from_value(v.clone()).expect("plan readable");
    let s = Simulator::new(&plan).expect("plan valid");
    let path = engine::market::fixed_path(&s.fixed, s.start, s.months());
    s.run(&path, true)
}

fn rec(r: &SimResult, y: i32, m: u32) -> &MonthRecord {
    r.records
        .iter()
        .find(|x| x.month == YearMonth::new(y, m))
        .expect("month in range")
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-6, "{what}: {a} instead of {b}");
}

fn errors(v: &Value) -> Vec<(String, Option<String>)> {
    engine::api::validate(v)
        .into_iter()
        .filter(|i| i.severity == engine::validate::Severity::Error)
        .map(|i| (i.message.to_string(), i.field))
        .collect()
}

/// #229/AK2, AK8: Market value 1'000'000, tax value 650'000, mortgage 400'000: taxable wealth 250'000 instead of
/// 600'000; with the cash of 100'000 at 1 % a wealth tax of 3'500 instead of 7'000 (hand value).
#[test]
fn issue_229_ak2_tax_value_minus_mortgage() {
    let r = run(&plan(house(
        json!({ "taxValue": { "kind": "amount", "value": 650_000 } }),
    )));
    let dec = rec(&r, 2030, 12);
    close(dec.liquid, 100_000.0, "cash");
    close(dec.assessed_wealth, 3_500.0, "1 % of 100'000 + 250'000");
    let basis = dec.tax_basis.as_ref().expect("tax basis with a tax value");
    close(
        basis.property_tax_value.expect("tax value of the properties"),
        650_000.0,
        "tax value",
    );
    // The same as a share of the market value
    let r = run(&plan(house(json!({ "taxValue": { "kind": "rate", "value": 0.65 } }))));
    close(rec(&r, 2030, 12).assessed_wealth, 3_500.0, "65 % of the market value");
}

/// #229/AK4, AK8: Without a tax value the market value applies as before: 1 % of 700'000, and no tax basis (the
/// plan has no deductions); a rental ignores a tax value.
#[test]
fn issue_229_ak4_without_tax_value_unchanged() {
    let r = run(&plan(house(json!({}))));
    let dec = rec(&r, 2030, 12);
    close(dec.assessed_wealth, 7_000.0, "1 % of 100'000 + 600'000");
    assert!(dec.tax_basis.is_none(), "no tax basis without a tax value");
    let rent = json!({ "name": "Miete", "status": "rent", "from": "start", "rent": 0,
        "taxValue": { "kind": "amount", "value": -1 } });
    let v = PlanBuilder::new("Miete").property(rent).build();
    assert!(errors(&v).is_empty(), "a rental has no tax value: {:?}", errors(&v));
    assert!(
        run(&v).records.iter().all(|x| x.tax_basis.is_none()),
        "no tax basis for a rental"
    );
}

/// #229/AK3: An amount keeps its ratio to the market value: with 2 % inflation the tax value grows like the market
/// value; for a planned purchase the share relates to the purchase price.
#[test]
fn issue_229_ak3_ratio_follows_market_value() {
    let mut v = plan(house(
        json!({ "inflationValue": true, "taxValue": { "kind": "amount", "value": 650_000 } }),
    ));
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    let r = run(&v);
    for y in [2031, 2035] {
        let dec = rec(&r, y, 12);
        assert!(dec.property_value > 1_000_000.0, "market value grows");
        let tv = dec
            .tax_basis
            .as_ref()
            .and_then(|b| b.property_tax_value)
            .expect("tax value");
        close(tv / dec.property_value, 0.65, "ratio stays 65 %");
    }
    // Planned purchase in 2031-01 at 1'000'000 without a mortgage: an amount of 500'000 is 50 % of the price.
    let planned = json!({ "id": "p", "name": "Kauf", "status": "planned", "price": 1_000_000, "buy": "2031-01",
        "sell": "never", "fixCosts": 0, "inflationValue": true, "taxValue": { "kind": "amount", "value": 500_000 } });
    let mut v = PlanBuilder::new("Kauf").property(planned).build();
    v["wealth"]["cash"] = json!(2_000_000);
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    let r = run(&v);
    let dec = rec(&r, 2030, 12);
    close(
        dec.tax_basis
            .as_ref()
            .and_then(|b| b.property_tax_value)
            .expect("basis"),
        0.0,
        "before the purchase",
    );
    let dec = rec(&r, 2032, 12);
    let tv = dec
        .tax_basis
        .as_ref()
        .and_then(|b| b.property_tax_value)
        .expect("tax value");
    close(tv / dec.property_value, 0.5, "50 % of the purchase price");
}

/// #229/AK5: Wealth, results and the property gain tax keep the market value; only the wealth tax changes.
#[test]
fn issue_229_ak5_only_wealth_tax_uses_tax_value() {
    let sold = |extra: Value| {
        let mut h = house(extra);
        h["sell"] = json!("2033-01");
        run(&plan(h))
    };
    let (with, without) = (
        sold(json!({ "taxValue": { "kind": "rate", "value": 0.5 } })),
        sold(json!({})),
    );
    let (a, b) = (rec(&with, 2030, 12), rec(&without, 2030, 12));
    close(a.property_value, 1_000_000.0, "market value");
    close(a.property_value, b.property_value, "property value");
    close(a.property_equity, b.property_equity, "property equity");
    close(a.property_equity, 600_000.0, "equity with the market value");
    close(a.assessed_wealth, 2_000.0, "1 % of 100'000 + 500'000 - 400'000");
    close(b.assessed_wealth, 7_000.0, "1 % of 100'000 + 600'000");
    // Property gain tax at the sale: 20 % of the gain on the market value (1'000'000 - 800'000)
    let (a, b) = (rec(&with, 2033, 1), rec(&without, 2033, 1));
    close(a.tax_gain, 40_000.0, "gain tax with the market value");
    close(a.tax_gain, b.tax_gain, "gain tax unchanged");
}

/// #229/AK6: A negative amount and a share outside 0–100 % are errors at the field of the property; 0 and 100 %
/// are allowed.
#[test]
fn issue_229_ak6_invalid_tax_value_is_error() {
    let field = Some("realestate.properties.0.taxValue.value".to_string());
    let errs = errors(&plan(house(json!({ "taxValue": { "kind": "amount", "value": -1 } }))));
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert_eq!(errs[0].1, field);
    assert!(errs[0].0.contains("negative"), "{errs:?}");
    for bad in [-0.01, 1.01] {
        let errs = errors(&plan(house(json!({ "taxValue": { "kind": "rate", "value": bad } }))));
        assert_eq!(errs.len(), 1, "{bad}: {errs:?}");
        assert_eq!(errs[0].1, field);
        assert!(errs[0].0.contains("100 %"), "{errs:?}");
    }
    for (kind, ok) in [("rate", 0.0), ("rate", 1.0), ("amount", 0.0), ("amount", 2_000_000.0)] {
        let errs = errors(&plan(house(json!({ "taxValue": { "kind": kind, "value": ok } }))));
        assert!(errs.is_empty(), "{kind} {ok}: {errs:?}");
    }
}

/// #229/AK3: The ratio of an amount to the market value; on a base of 0 there is no ratio and the market value applies.
#[test]
fn issue_229_ak3_ratio_of_amount_and_share() {
    use engine::model::{TaxValue, TaxValueKind};
    let amount = TaxValue {
        kind: TaxValueKind::Amount,
        value: 650_000.0,
    };
    close(amount.ratio(1_000_000.0), 0.65, "amount / market value");
    close(amount.ratio(0.0), 1.0, "base 0: market value");
    close(amount.ratio(-1.0), 1.0, "negative base: market value");
    let rate = TaxValue {
        kind: TaxValueKind::Rate,
        value: 0.7,
    };
    close(rate.ratio(0.0), 0.7, "share independent of the base");
}

/// #249/AK2: Plan of AK2: wealth without properties 300'000, tax value 650'000, mortgage 400'000, deduction 50'000.
fn issue_249_plan(tax_value: bool) -> Value {
    let extra = if tax_value {
        json!({ "taxValue": { "kind": "amount", "value": 650_000 } })
    } else {
        json!({})
    };
    let mut v = plan(house(extra));
    v["wealth"]["cash"] = json!(300_000);
    v["taxes"]["wealthDeductions"] = json!([{ "from": "start", "amount": 50_000 }]);
    v
}

/// #249/AK2: The composition of the taxable wealth (preview) adds up to the taxable wealth of the wealth tax:
/// 300'000 + 650'000 − 400'000 − 50'000 = 500'000 (hand value); without a tax value with the market value 850'000.
#[test]
fn issue_249_ak2_composition_matches_taxable_wealth() {
    let out = engine::api::preview(&issue_249_plan(true), std::path::Path::new("."), None);
    assert!(out.error.is_none(), "{:?}", out.error);
    let y = out.wealth_tax.iter().find(|y| y.year == 2030).expect("tax year 2030");
    close(y.liquid, 300_000.0, "wealth without properties");
    assert_eq!(y.properties.len(), 1);
    let p = &y.properties[0];
    assert_eq!((p.index, p.name.as_str(), p.has_tax_value), (0, "Haus", true));
    close(p.worth, 1_000_000.0, "market value");
    close(p.tax_value, 650_000.0, "tax value");
    close(p.mortgage, 400_000.0, "mortgage");
    close(y.ongoing, 50_000.0, "deduction");
    close(y.one_off, 0.0, "one-off");
    close(y.taxable, 500_000.0, "taxable wealth");
    let sum = y.liquid + y.properties.iter().map(|p| p.tax_value - p.mortgage).sum::<f64>() - y.ongoing - y.one_off;
    close(sum, y.taxable, "the rows add up");
    // the same as the basis of the wealth tax: 1 % of 500'000
    let dec = rec(out.result.as_ref().expect("result"), 2030, 12);
    close(dec.assessed_wealth, 5_000.0, "wealth tax on the taxable wealth");
    close(
        dec.tax_basis
            .as_ref()
            .and_then(|b| b.wealth)
            .expect("wealth basis")
            .taxable,
        500_000.0,
        "year table",
    );

    // without a tax value: market value, flagged
    let out = engine::api::preview(&issue_249_plan(false), std::path::Path::new("."), None);
    let y = out.wealth_tax.iter().find(|y| y.year == 2030).expect("tax year 2030");
    assert!(!y.properties[0].has_tax_value);
    close(
        y.properties[0].tax_value,
        1_000_000.0,
        "market value without a tax value",
    );
    close(y.taxable, 850_000.0, "taxable wealth with the market value");
}

/// #379/AK2: Without deductions from wealth the taxable wealth of the preview is never negative: cash 80'000, tax
/// value 300'000, mortgage 400'000 gives −20'000, shown as 0 (no wealth tax).
#[test]
fn issue_379_ak2_preview_taxable_wealth_never_negative() {
    let mut v = plan(house(json!({ "taxValue": { "kind": "amount", "value": 300_000 } })));
    v["wealth"]["cash"] = json!(80_000);
    let out = engine::api::preview(&v, std::path::Path::new("."), None);
    assert!(out.error.is_none(), "{:?}", out.error);
    let y = out.wealth_tax.iter().find(|y| y.year == 2030).expect("tax year 2030");
    close(
        y.liquid + y.properties[0].tax_value - y.properties[0].mortgage,
        -20_000.0,
        "rows below zero",
    );
    close(y.taxable, 0.0, "taxable wealth clamped to 0");
    assert!(out.wealth_tax.iter().all(|y| y.taxable >= 0.0), "never negative");
    close(
        rec(out.result.as_ref().expect("result"), 2030, 12).assessed_wealth,
        0.0,
        "no wealth tax",
    );
}

/// #249/AK4, AK5: Without properties the composition has no property rows; the saved results (run) do not carry it,
/// so the golden files stay the same.
#[test]
fn issue_249_ak4_without_properties_and_not_in_run() {
    let v = PlanBuilder::new("Ohne Immobilie")
        .set(
            "wealth",
            json!({ "stocks": 0, "bonds": 0, "cash": 100_000, "stockShare": 1, "reserveMonths": 0 }),
        )
        .build();
    let out = engine::api::preview(&v, std::path::Path::new("."), None);
    let y = out.wealth_tax.first().expect("first tax year");
    assert!(y.properties.is_empty());
    close(y.liquid, 100_000.0, "wealth");
    close(y.taxable, 100_000.0, "taxable wealth without deductions");
    let run = serde_json::to_value(engine::api::run(&issue_249_plan(true), std::path::Path::new("."), None)).unwrap();
    assert!(!run.to_string().contains("wealthTax"), "not in the saved results");
}

/// #273: Plan of #229 with the flag of new plans (`realestate.defaultTaxValue`).
fn with_default(mut v: Value) -> Value {
    v["realestate"]["defaultTaxValue"] = json!(true);
    v
}

/// #273/AK1: In a plan with the flag every owned or planned property without an own tax value uses the default
/// share of the market value (50 %, the same for all cantons); a property with a canton too. An own tax value
/// replaces the default.
#[test]
fn issue_273_ak1_default_share_for_owned_and_planned() {
    assert_eq!(engine::model::DEFAULT_TAX_VALUE_RATE, 0.5);
    for canton in [None, Some("ZH"), Some("GE")] {
        let mut h = house(json!({}));
        if let Some(c) = canton {
            h["canton"] = json!(c);
        }
        let r = run(&with_default(plan(h)));
        let dec = rec(&r, 2030, 12);
        let tv = dec
            .tax_basis
            .as_ref()
            .and_then(|b| b.property_tax_value)
            .expect("tax value");
        close(tv, 500_000.0, "50 % of the market value");
    }
    // own tax value: 65 %
    let r = run(&with_default(plan(house(
        json!({ "taxValue": { "kind": "rate", "value": 0.65 } }),
    ))));
    close(
        rec(&r, 2030, 12).assessed_wealth,
        3_500.0,
        "own share instead of the default",
    );
    // planned purchase in 2031-01 at 1'000'000 without a mortgage: 50 % of the price, growing with the value
    let planned = json!({ "id": "p", "name": "Kauf", "status": "planned", "price": 1_000_000, "buy": "2031-01",
        "sell": "never", "fixCosts": 0, "inflationValue": true });
    let mut v = with_default(PlanBuilder::new("Kauf").property(planned).build());
    v["wealth"]["cash"] = json!(2_000_000);
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    let r = run(&v);
    let dec = rec(&r, 2032, 12);
    let tv = dec
        .tax_basis
        .as_ref()
        .and_then(|b| b.property_tax_value)
        .expect("tax value");
    close(tv / dec.property_value, 0.5, "50 % of the market value of the purchase");
    // a rental has no tax value, also with the flag
    let rent = json!({ "name": "Miete", "status": "rent", "from": "start", "rent": 0 });
    let v = with_default(PlanBuilder::new("Miete").property(rent).build());
    assert!(
        run(&v).records.iter().all(|x| x.tax_basis.is_none()),
        "no tax basis for a rental"
    );
}

/// #273/AK3: Without the flag (existing plans) the market value applies unchanged; the flag is not written when it
/// is off, so existing files keep their content.
#[test]
fn issue_273_ak3_existing_plans_keep_the_market_value() {
    let v = plan(house(json!({})));
    let r = run(&v);
    close(rec(&r, 2030, 12).assessed_wealth, 7_000.0, "1 % of 100'000 + 600'000");
    let p: Plan = serde_json::from_value(v).expect("plan readable");
    assert!(!p.realestate.default_tax_value);
    let back = serde_json::to_value(&p).expect("plan writable");
    assert!(
        back["realestate"].get("defaultTaxValue").is_none(),
        "{}",
        back["realestate"]
    );
    let p: Plan = serde_json::from_value(with_default(back)).expect("plan readable");
    let back = serde_json::to_value(&p).expect("plan writable");
    assert_eq!(back["realestate"]["defaultTaxValue"], json!(true));
}

/// #273/AK4: Market value 1'000'000, mortgage 400'000: with the default 50 % the property counts 100'000
/// (500'000 − 400'000), with an own share of 70 % 300'000 (700'000 − 400'000); with the cash of 100'000 at 1 % a
/// wealth tax of 2'000 or 4'000 (hand values).
#[test]
fn issue_273_ak4_example_by_hand() {
    let r = run(&with_default(plan(house(json!({})))));
    close(rec(&r, 2030, 12).assessed_wealth, 2_000.0, "1 % of 100'000 + 100'000");
    let r = run(&plan(house(json!({ "taxValue": { "kind": "rate", "value": 0.7 } }))));
    close(rec(&r, 2030, 12).assessed_wealth, 4_000.0, "1 % of 100'000 + 300'000");
}

/// #273/AK5: The composition of the taxable wealth (#249) marks the default as the origin; an own tax value and the
/// market value are not marked.
#[test]
fn issue_273_ak5_composition_names_the_default() {
    let preview = |v: &Value| engine::api::preview(v, std::path::Path::new("."), None);
    let out = preview(&with_default(issue_249_plan(false)));
    let y = out.wealth_tax.iter().find(|y| y.year == 2030).expect("tax year 2030");
    let p = &y.properties[0];
    assert!(p.has_tax_value && p.default_tax_value, "{p:?}");
    close(p.tax_value, 500_000.0, "default 50 %");
    close(y.taxable, 350_000.0, "300'000 + 500'000 − 400'000 − 50'000");
    let json = serde_json::to_value(&out.wealth_tax).expect("serializable");
    assert_eq!(json[0]["properties"][0]["defaultTaxValue"], json!(true));
    for v in [with_default(issue_249_plan(true)), issue_249_plan(false)] {
        let out = preview(&v);
        assert!(!out.wealth_tax[0].properties[0].default_tax_value);
    }
}

/// #360: Plan without properties: cash 100'000, stocks 1'000'000 (stock share 1 without reserve: the cash is invested
/// at the start), no returns except in December 2030 (`december`).
fn issue_360_run(december: f64) -> SimResult {
    let v = PlanBuilder::new("Dezember-Rendite")
        .set(
            "taxes",
            json!({ "multiplier": 1.0, "income": [], "wealth": [[0, 0.01], [10_000_000, 0.01]], "capital": [],
                "propertyGain": { "brackets": [[0, 0.2]], "reduction": 0.0 } }),
        )
        .set(
            "wealth",
            json!({ "stocks": 1_000_000, "bonds": 0, "cash": 100_000, "stockShare": 1, "reserveMonths": 0 }),
        )
        .build();
    let plan: Plan = serde_json::from_value(v).expect("plan readable");
    let s = Simulator::new(&plan).expect("plan valid");
    let mut path = engine::market::fixed_path(&s.fixed, s.start, s.months());
    let k = (0..s.months())
        .find(|&k| s.start.plus(k as i32) == YearMonth::new(2030, 12))
        .expect("December 2030 in range");
    path.stocks[k] = december;
    s.run(&path, true)
}

/// #360/AK1: The taxable wealth contains the liquid wealth after the returns of December (31 December): with +3 % in
/// December 1'100'000 × 1.03 = 1'133'000, wealth tax 1 % = 11'330 (hand value); with −3 % 1'067'000 and 10'670.
/// Before the fix the basis was 1'100'000 (before the December return).
#[test]
fn issue_360_ak1_taxable_wealth_after_december_return() {
    for (december, liquid) in [(0.03, 1_133_000.0), (-0.03, 1_067_000.0)] {
        let r = issue_360_run(december);
        let dec = rec(&r, 2030, 12);
        close(
            dec.assessed_wealth,
            liquid * 0.01,
            "wealth tax on the wealth of 31 December",
        );
    }
}

/// #360/AK2: The composition of the wealth tax (preview #249) shows the same liquid wealth after the December return.
#[test]
fn issue_360_ak2_preview_shows_wealth_after_december_return() {
    for (december, liquid) in [(0.03, 1_133_000.0), (-0.03, 1_067_000.0)] {
        let r = issue_360_run(december);
        let y = r.wealth_tax.iter().find(|y| y.year == 2030).expect("tax year 2030");
        close(y.liquid, liquid, "liquid wealth of 31 December");
        close(y.taxable, liquid, "taxable wealth");
    }
}
