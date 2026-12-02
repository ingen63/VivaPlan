//! Taxes: multiplier, taxable yield, own rate tables or place of residence, deductions, property gain tax.

use super::{term, Ctx, Issues};
use crate::message::{arg, Code, Message};
use crate::model::{GainModel, OneOffDeduction, Plan, PropertyStatus, TaxLocation, Taxes};
use crate::tax;

/// Key in the path, name in the message, brackets [(amount, rate)].
type Table<'a> = (&'a str, Message, &'a [(f64, f64)]);

/// #143/AK5: In the mode «Wohnort» a warning if the calendar year `year` is later than the tax year of the data + 1:
/// tariffs, deductions and multipliers may have changed since.
pub(super) fn check_data_age(plan: &Plan, data_year: i32, year: i32, v: &mut Issues) {
    if !plan.taxes.mode.is_own() && year > data_year + 1 {
        v.warn("taxes", msg!(tax_data_outdated, year = data_year, current = year));
    }
}

/// #98: Tax multiplier and rate tables (income, wealth, lump sum, also married). Without the check a rate of −10¹⁵
/// produced invalid numbers in the simulation.
pub(super) fn check(cx: &Ctx, v: &mut Issues) {
    let t = &cx.plan.taxes;
    // #65: in the mode «Wohnort» the multiplier only applies to own rules of the property gain tax (hidden otherwise)
    let multiplier_used = t.mode == crate::model::TaxMode::Own || t.property_gain_own;
    if multiplier_used && !(0.0..=10.0).contains(&t.multiplier) {
        v.err_at("taxes", "taxes.multiplier", msg!(tax_multiplier_range));
    }
    // #149/AK8: taxable yield of the wealth per asset class between 0 and 100 %
    let y = t.investment_yield;
    if !(0.0..=1.0).contains(&y.stocks) {
        v.err_at(
            "taxes",
            "taxes.investmentYield.stocks",
            msg!(investment_yield_stocks_range),
        );
    }
    if !(0.0..=1.0).contains(&y.bonds) {
        v.err_at(
            "taxes",
            "taxes.investmentYield.bonds",
            msg!(investment_yield_bonds_range),
        );
    }
    // #63, #64: In the mode «Wohnort» the own tables for income, wealth and lump sums do not apply (hidden, kept in
    // the file).
    let own = t.mode.is_own();
    let tables = if own { own_tables(t) } else { Vec::new() };
    if !own {
        check_places(cx, v);
    }
    check_income_deductions(cx, v, own);
    check_one_off_deductions(cx, v);
    check_wealth_deductions(cx, v);
    for (key, name, rows) in tables {
        check_table(v, key, &name, rows);
    }
}

fn own_tables(t: &Taxes) -> Vec<Table<'_>> {
    let mut tables: Vec<Table> = vec![
        ("capital", msg!(term_capital_tax), &t.capital),
        ("income", msg!(term_income_tax), &t.income),
        ("wealth", msg!(term_wealth_tax), &t.wealth),
    ];
    if let Some(c) = &t.couple {
        tables.push(("couple.income", msg!(term_income_tax_married), &c.income));
        tables.push(("couple.wealth", msg!(term_wealth_tax_married), &c.wealth));
        tables.push(("couple.capital", msg!(term_capital_tax_married), &c.capital));
    }
    tables
}

/// Place of residence; #151/AK6: further places of residence: each row checked, the rows in the order of time (the
/// first row applies from the start; the same month as the previous row is allowed, the later row then applies).
fn check_places(cx: &Ctx, v: &mut Issues) {
    let t = &cx.plan.taxes;
    check_location(v, t.location.as_ref(), None);
    let mut previous = cx.start;
    for (i, row) in t.relocations.iter().enumerate() {
        check_location(v, Some(&row.place), Some(i));
        if let Some(m) = cx.resolve(v, "taxes", term(msg!(term_residence)), &row.from) {
            if m < previous {
                v.err_at(
                    "taxes",
                    format!("taxes.relocations.{i}.from"),
                    msg!(relocation_before_previous, row = i + 2, month = m, previous = previous),
                );
            }
            previous = previous.max(m);
        }
    }
}

/// #63/AK8: Mode «Wohnort»: the canton must be in the tax data and the municipality must belong to it. #151: `row`
/// is the index in `taxes.relocations` for the further places of residence (`None`: `taxes.location`, first row).
fn check_location(v: &mut Issues, loc: Option<&TaxLocation>, row: Option<usize>) {
    let data = crate::taxdata::builtin();
    let path = |field: &str| match row {
        None => format!("taxes.location.{field}"),
        Some(i) => format!("taxes.relocations.{i}.{field}"),
    };
    // Row number as in the user interface: the first row is `taxes.location`.
    let n = row.map_or(1, |i| i + 2);
    check_location_multipliers(v, loc, &path);
    let canton = loc.map(|l| l.canton.as_str()).unwrap_or("");
    let municipality = loc.and_then(|l| l.municipality);
    let missing_municipality = || match row {
        None => msg!(tax_municipality_missing),
        Some(_) => msg!(relocation_municipality_missing, row = n),
    };
    // #272/AK1, AK4: the canton follows from the municipality; without both the municipality is missing (new plans)
    if canton.is_empty() && municipality.is_none() {
        v.err_at("taxes", path("municipality"), missing_municipality());
        return;
    }
    if canton.is_empty() {
        let m = match row {
            None => msg!(tax_canton_missing),
            Some(_) => msg!(relocation_canton_missing, row = n),
        };
        v.err_at("taxes", path("canton"), m);
        return;
    }
    if data.canton(canton).is_none() {
        let m = match row {
            None => msg!(tax_canton_unknown, canton = canton),
            Some(_) => msg!(relocation_canton_unknown, row = n, canton = canton),
        };
        v.err_at("taxes", path("canton"), m);
        return;
    }
    match municipality {
        None => v.err_at("taxes", path("municipality"), missing_municipality()),
        Some(bfs) if data.municipality(bfs).is_none_or(|m| m.2 != canton) => {
            let m = match row {
                None => msg!(tax_municipality_not_in_canton, bfs = bfs, canton = canton),
                Some(_) => msg!(
                    relocation_municipality_not_in_canton,
                    row = n,
                    bfs = bfs,
                    canton = canton
                ),
            };
            v.err_at("taxes", path("municipality"), m);
        }
        Some(_) => {}
    }
}

/// #285 (b1): multipliers entered by hand between 0 and 10, like the multipliers of the own tables.
fn check_location_multipliers(v: &mut Issues, loc: Option<&TaxLocation>, path: &dyn Fn(&str) -> String) {
    let Some(h) = loc.and_then(|l| l.multipliers.as_ref()) else {
        return;
    };
    for (field, value) in [("canton", h.canton), ("municipal", h.municipal), ("church", h.church)] {
        if value.is_some_and(|v| !(v.is_finite() && (0.0..=10.0).contains(&v))) {
            v.err_at(
                "taxes",
                path(&format!("multipliers.{field}")),
                msg!(tax_multiplier_range),
            );
        }
    }
}

fn amount_ok(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}

/// #131: Deductions from income: amount not negative, share of the income between 0 and 100 %, valid point in time.
fn check_income_deductions(cx: &Ctx, v: &mut Issues, own: bool) {
    for (i, d) in cx.plan.taxes.deductions.iter().flatten().enumerate() {
        cx.resolve(v, "taxes", term(msg!(term_income_deductions)), &d.from);
        if d.kind == crate::model::DeductionKind::Canton && own {
            continue;
        }
        if !amount_ok(d.amount) {
            v.err_at(
                "taxes",
                format!("taxes.deductions.{i}.amount"),
                msg!(deduction_amount_negative, row = i + 1),
            );
        }
        if !(0.0..=1.0).contains(&d.rate) {
            v.err_at(
                "taxes",
                format!("taxes.deductions.{i}.rate"),
                msg!(deduction_rate_range, row = i + 1),
            );
        }
        // #230/AK6: additional amount to the proposal of the canton not negative
        if !amount_ok(d.extra) {
            v.err_at(
                "taxes",
                format!("taxes.deductions.{i}.extra"),
                msg!(deduction_extra_negative, row = i + 1),
            );
        }
    }
}

/// #230/AK6: one-off deductions: amount not negative, tax year within the simulation.
fn check_one_off_deductions(cx: &Ctx, v: &mut Issues) {
    let rows = &cx.plan.taxes.one_off_deductions;
    let codes = (Code::one_off_deduction_negative, Code::one_off_deduction_year);
    check_one_off(cx, v, "oneOffDeductions", rows, codes);
}

/// #393: One-off deductions from the income or the wealth (field `key` of the taxes): amount not negative, tax year
/// within the simulation; `codes`: messages of a negative amount and of a year outside.
fn check_one_off(cx: &Ctx, v: &mut Issues, key: &str, rows: &[OneOffDeduction], codes: (Code, Code)) {
    let (from, to) = (cx.start.year(), cx.end.year());
    for (i, d) in rows.iter().enumerate() {
        if !amount_ok(d.amount) {
            let params = vec![("row", arg(&(i + 1)))];
            v.err_at(
                "taxes",
                format!("taxes.{key}.{i}.amount"),
                Message::new(codes.0, params),
            );
        }
        if !(from..=to).contains(&d.year) {
            let params = vec![
                ("row", arg(&(i + 1))),
                ("year", arg(&d.year)),
                ("from", arg(&from)),
                ("to", arg(&to)),
            ];
            v.err_at("taxes", format!("taxes.{key}.{i}.year"), Message::new(codes.1, params));
        }
    }
}

/// #231/AK6: deductions from wealth: amount not negative, valid point in time; one-off: amount not negative, tax year
/// within the simulation.
fn check_wealth_deductions(cx: &Ctx, v: &mut Issues) {
    let t = &cx.plan.taxes;
    for (i, d) in t.wealth_deductions.iter().enumerate() {
        cx.resolve(v, "taxes", term(msg!(term_wealth_deductions)), &d.from);
        if !amount_ok(d.amount) {
            v.err_at(
                "taxes",
                format!("taxes.wealthDeductions.{i}.amount"),
                msg!(wealth_deduction_negative, row = i + 1),
            );
        }
    }
    let codes = (
        Code::one_off_wealth_deduction_negative,
        Code::one_off_wealth_deduction_year,
    );
    check_one_off(cx, v, "oneOffWealthDeductions", &t.one_off_wealth_deductions, codes);
}

/// Rows of an own rate table: amount not negative, rate between 0 and 100 %.
fn check_table(v: &mut Issues, key: &str, name: &Message, rows: &[(f64, f64)]) {
    // #134: The tax (amount × rate) must not fall with a rising amount; only a warning, the computation runs.
    if rows
        .iter()
        .all(|&(from, rate)| from.is_finite() && from >= 0.0 && (0.0..=1.0).contains(&rate))
    {
        if let Some(i) = tax::falling_row(rows) {
            v.warn_at(
                "taxes",
                format!("taxes.{key}.{i}.1"),
                msg!(tax_rate_falling, table = name, row = i + 1),
            );
        }
    }
    for (i, &(from, rate)) in rows.iter().enumerate() {
        if !amount_ok(from) {
            v.err_at(
                "taxes",
                format!("taxes.{key}.{i}.0"),
                msg!(tax_amount_negative, table = name, row = i + 1),
            );
        }
        if !(0.0..=1.0).contains(&rate) {
            v.err_at(
                "taxes",
                format!("taxes.{key}.{i}.1"),
                msg!(tax_rate_range, table = name, row = i + 1),
            );
        }
    }
}

/// The property gain tax is required as soon as a property with status «Besitz» or «Kauf geplant» occurs (rented
/// properties do not trigger it). Rules with a rate of 0 % count as set. #65/AK6: in the mode «Wohnort» the rule set
/// of the canton of the property applies; own rules only with `taxes.propertyGainOwn`.
pub(super) fn check_property_gain(plan: &Plan, v: &mut Issues) {
    let canton_rules = plan.taxes.mode == crate::model::TaxMode::Location && !plan.taxes.property_gain_own;
    let owns = plan
        .realestate
        .properties
        .iter()
        .any(|p| p.status != PropertyStatus::Rent);
    if !canton_rules && plan.taxes.property_gain.is_none() && owns {
        v.err("taxes", msg!(gain_tax_missing));
    }
    if canton_rules {
        check_property_cantons(plan, v);
    } else {
        check_own_gain_rules(plan, v);
    }
}

/// #65/AK6: the canton of every owned or planned property in the tax data.
fn check_property_cantons(plan: &Plan, v: &mut Issues) {
    let data = crate::taxdata::builtin();
    for (i, p) in plan.realestate.properties.iter().enumerate() {
        if p.status == PropertyStatus::Rent {
            continue;
        }
        if let Some(c) = p.canton.as_deref().filter(|c| !c.is_empty()) {
            if data.canton(c).is_none() {
                v.err_at(
                    "realestate",
                    format!("realestate.properties.{i}.canton"),
                    msg!(property_canton_unknown, name = p.name, canton = c),
                );
            }
        }
        if p.status == PropertyStatus::Owned && p.bought.is_none() {
            v.warn("realestate", msg!(property_bought_missing_canton, name = p.name));
        }
    }
}

/// Property gain tax: surcharges and reductions by holding period need the purchase date. #65: own rules that do not
/// apply (mode «Wohnort» without `propertyGainOwn`) are not checked.
fn check_own_gain_rules(plan: &Plan, v: &mut Issues) {
    let Some(g) = plan.taxes.property_gain.as_ref() else {
        return;
    };
    if g.duration
        .iter()
        .any(|&(y, c)| !y.is_finite() || y < 0.0 || !c.is_finite() || c <= -1.0)
    {
        v.err("taxes", msg!(gain_tax_duration_invalid));
    }
    if g.model == GainModel::Aargau {
        if g.duration_rates.is_empty() {
            v.err("taxes", msg!(gain_tax_aargau_empty));
        }
        if g.duration_rates
            .iter()
            .any(|&(y, r)| !y.is_finite() || y < 0.0 || !r.is_finite() || !(0.0..=1.0).contains(&r))
        {
            v.err("taxes", msg!(gain_tax_aargau_invalid));
        }
    }
    if !g.duration.is_empty() || (g.model == GainModel::Aargau && !g.duration_rates.is_empty()) {
        for p in plan
            .realestate
            .properties
            .iter()
            .filter(|p| p.status == PropertyStatus::Owned && p.bought.is_none())
        {
            v.warn("realestate", msg!(property_bought_missing, name = p.name));
        }
    }
}
