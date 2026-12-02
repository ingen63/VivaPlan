//! Properties: references between properties, purchase and sale, tax value, rent, mortgage with tranches and periods.

use super::{pillar3a::pillar3a_end_of, term, Ctx, Issues};
use crate::message::arg;
use crate::model::{AmortMode, AmountMode, Mortgage, Plan, Property, PropertyStatus, RateKind, TaxValueKind, Tranche};
use crate::resolve::Resolver;
use crate::time::{TimeRef, YearMonth};

/// #301/AK5: Whether the plan has an owner-occupied property in month `m`: owned at the start or bought in `m` at the
/// latest, and not sold before or in `m`. A point in time known only during the simulation («after sale») counts as
/// fulfilled.
pub(super) fn owns_home_in(plan: &Plan, r: &Resolver, m: YearMonth) -> bool {
    let at = |t: &TimeRef| r.resolve(t).ok().flatten();
    plan.realestate.properties.iter().any(|p| {
        let bought = match (p.status, &p.buy) {
            (PropertyStatus::Owned, _) => true,
            (PropertyStatus::Planned, Some(b)) => b.is_dynamic() || at(b).is_some_and(|d| d <= m),
            _ => false,
        };
        let sold = p.sell.as_ref().and_then(at).is_some_and(|d| d <= m);
        bought && !sold
    })
}

/// #271/AK6: Warning if after the last planned sale neither a rent nor the care home follows.
pub(super) fn check_housing_after_sale(cx: &Ctx, v: &mut Issues) {
    if let Some(m) = housing_gap_after_sale(cx.plan, &cx.r, cx.end) {
        v.warn("realestate", msg!(housing_missing_after_sale, month = m));
    }
}

/// #271/AK6: Month of the last planned sale of a property if afterwards neither a rent nor the care home of every
/// person follows; `None` if a property stays, nothing is sold or the housing goes on. A sale because of the care home
/// needs every person in the care home, so the care home always follows it. Emergency sales are not known before the
/// simulation.
fn housing_gap_after_sale(plan: &Plan, r: &Resolver, end: YearMonth) -> Option<YearMonth> {
    if plan.realestate.never_sell {
        return None;
    }
    let resolve = |t: &Option<TimeRef>| t.as_ref().and_then(|t| r.resolve(t).ok().flatten());
    let owned: Vec<_> = plan
        .realestate
        .properties
        .iter()
        .filter(|p| match p.status {
            PropertyStatus::Rent => false,
            PropertyStatus::Owned => true,
            PropertyStatus::Planned => !p.buy.as_ref().is_some_and(|b| b.is_never()),
        })
        .collect();
    // The last planned sale; `None` without a property or as soon as a property is never sold.
    let sold = owned
        .iter()
        .map(|p| resolve(&p.sell))
        .try_fold(None, |a: Option<YearMonth>, s| s.map(|s| a.max(Some(s))))??;
    if sold > end {
        return None;
    }
    let rent = plan.realestate.properties.iter().any(|p| {
        p.status == PropertyStatus::Rent
            && (p.from.as_ref().is_some_and(|f| f.is_dynamic())
                || (resolve(&p.from).is_some_and(|f| f <= sold.plus(1)) && resolve(&p.until).is_none_or(|u| u > sold)))
    });
    let people = if plan.partner.is_some() { 2 } else { 1 };
    let entries: Vec<YearMonth> = plan
        .household
        .persons
        .iter()
        .take(people)
        .filter_map(|p| p.care_home.as_ref()?.entry(p.birth, r).ok().flatten())
        .collect();
    let care = entries.len() == people && entries.iter().all(|&e| e <= sold.plus(1));
    (!rent && !care).then_some(sold)
}

/// All properties; returns the indirect amortization per person and year (#52), for the maximum of the pillar 3a.
pub(super) fn check(cx: &Ctx, v: &mut Issues) -> [f64; 2] {
    let plan = cx.plan;
    let mut indirect_per_person = [0.0f64; 2];
    cx.series(
        v,
        "realestate",
        term(msg!(term_emergency_months)),
        &plan.realestate.emergency_months,
        None,
    );
    check_references(plan, v);
    if plan.realestate.never_sell {
        check_never_sell(plan, v);
    }
    for (i, p) in plan.realestate.properties.iter().enumerate() {
        let buy = p
            .buy
            .as_ref()
            .and_then(|t| cx.resolve(v, "realestate", arg(&p.name), t));
        check_sale(cx, v, i, p, buy);
        check_tax_value(v, i, p);
        if !check_status(cx, v, p, buy) {
            continue;
        }
        let Some(mg) = &p.mortgage else { continue };
        check_mortgage(v, p, mg);
        for t in &mg.tranches {
            if let Some((i, q)) = check_tranche(cx, v, p, mg, t, buy) {
                indirect_per_person[i.min(1)] += q;
            }
        }
    }
    indirect_per_person
}

/// Unique ids and references «nach Verkauf von …».
fn check_references(plan: &Plan, v: &mut Issues) {
    let mut ids = std::collections::HashSet::new();
    for p in &plan.realestate.properties {
        if let Some(id) = &p.id {
            if !ids.insert(id.as_str()) {
                v.err("realestate", msg!(property_id_duplicate, name = p.name, id = id));
            }
        }
    }
    for p in &plan.realestate.properties {
        for t in [&p.buy, &p.from].into_iter().flatten() {
            let Some(id) = t.sale_of() else { continue };
            match plan.realestate.properties.iter().find(|q| q.id.as_deref() == Some(id)) {
                None => v.err("realestate", msg!(property_after_sale_missing, name = p.name)),
                Some(q) if std::ptr::eq(q, p) => v.err("realestate", msg!(property_after_own_sale, name = p.name)),
                Some(q) if q.status == PropertyStatus::Rent => v.err(
                    "realestate",
                    msg!(property_after_rent_sale, name = p.name, other = q.name),
                ),
                _ => {}
            }
        }
    }
}

/// #196: With «Immobilien nie verkaufen» planned sales and purchases or rents «nach Verkauf» are not carried out.
fn check_never_sell(plan: &Plan, v: &mut Issues) {
    for (i, p) in plan.realestate.properties.iter().enumerate() {
        let sells = p.status != PropertyStatus::Rent && p.sell.as_ref().is_some_and(|t| !t.is_never());
        if sells {
            let field = format!("realestate.properties.{i}.sell");
            v.warn_at("realestate", field, msg!(property_never_sell_sale, name = p.name));
        }
        let trigger = match p.status {
            PropertyStatus::Planned => p.buy.as_ref(),
            PropertyStatus::Rent => p.from.as_ref(),
            PropertyStatus::Owned => None,
        };
        if trigger.is_some_and(|t| t.is_dynamic()) {
            v.warn("realestate", msg!(property_never_sell_after_sale, name = p.name));
        }
    }
}

/// Sale within the period and after the purchase.
fn check_sale(cx: &Ctx, v: &mut Issues, i: usize, p: &Property, buy: Option<YearMonth>) {
    let n = &p.name;
    let Some(t) = &p.sell else { return };
    let sell = cx.resolve(v, "realestate", arg(n), t);
    if sell.is_some_and(|sell| sell < cx.start) {
        v.warn("realestate", msg!(property_sale_before_start, name = n));
    }
    // The sale must come after the purchase (owned: purchase date, purchase planned: «Kauf ab»).
    // A purchase «nach Verkauf von …» cannot be determined at entry (`buy` is then missing); the check is skipped there.
    let bought = match p.status {
        PropertyStatus::Owned => p.bought,
        PropertyStatus::Planned => buy,
        PropertyStatus::Rent => None,
    };
    if let (Some(sell), Some(bought)) = (sell, bought) {
        if sell <= bought {
            let text = if p.status == PropertyStatus::Owned {
                msg!(property_sale_before_bought, name = n)
            } else {
                msg!(property_sale_before_buy, name = n)
            };
            v.err_at("realestate", format!("realestate.properties.{i}.sell"), text);
        }
    }
}

/// #229/AK6: tax value as a non-negative amount or a share from 0 to 100 %; rentals have no tax value.
fn check_tax_value(v: &mut Issues, i: usize, p: &Property) {
    let Some(tv) = p.tax_value.filter(|_| p.status != PropertyStatus::Rent) else {
        return;
    };
    let field = format!("realestate.properties.{i}.taxValue.value");
    match tv.kind {
        TaxValueKind::Amount if !(0.0..).contains(&tv.value) => {
            v.err_at("realestate", field, msg!(property_tax_value_negative, name = p.name));
        }
        TaxValueKind::Rate if !(0.0..=1.0).contains(&tv.value) => {
            v.err_at("realestate", field, msg!(property_tax_value_rate_range, name = p.name));
        }
        _ => {}
    }
}

/// Rent period and rent, planned purchase; `false` for a rental (no mortgage).
fn check_status(cx: &Ctx, v: &mut Issues, p: &Property, buy: Option<YearMonth>) -> bool {
    let n = &p.name;
    match p.status {
        PropertyStatus::Rent => {
            match &p.from {
                Some(t) => {
                    cx.resolve(v, "realestate", arg(n), t);
                }
                None => v.err("realestate", msg!(property_rent_from_missing, name = n)),
            }
            if let Some(t) = &p.until {
                cx.resolve(v, "realestate", arg(n), t);
            }
            if p.rent.is_none() {
                v.err("realestate", msg!(property_rent_missing, name = n));
            }
            return false;
        }
        PropertyStatus::Planned if buy.is_some_and(|b| b < cx.start) => {
            v.warn("realestate", msg!(property_buy_before_start, name = n));
        }
        PropertyStatus::Planned if buy.is_none() && !p.buy.as_ref().is_some_and(TimeRef::is_dynamic) => {
            v.warn("realestate", msg!(property_buy_missing, name = n));
        }
        _ => {}
    }
    true
}

/// Amount of the mortgage compared with the price.
fn check_mortgage(v: &mut Issues, p: &Property, mg: &Mortgage) {
    let n = &p.name;
    let total: f64 = mg.tranches.iter().map(|t| t.amount).sum();
    let max_loan = mg.amount_mode == AmountMode::MaxLoan;
    if max_loan && p.status != PropertyStatus::Planned {
        v.warn("realestate", msg!(mortgage_max_loan_not_planned, name = n));
    }
    // #371: «80 % des Kaufpreises» needs a tranche that carries the debt.
    if max_loan && p.status == PropertyStatus::Planned && mg.tranches.is_empty() {
        v.err("realestate", msg!(mortgage_no_tranche, name = n));
    }
    // With «80 % des Kaufpreises» the amounts are only shares and are not compared with the price.
    if !max_loan && p.status == PropertyStatus::Planned {
        if total > p.price {
            v.err("realestate", msg!(mortgage_above_price, name = n));
        }
        if total > p.price * 0.8 {
            v.warn("realestate", msg!(mortgage_above_80, name = n));
        }
    }
}

/// Tranche `t` with its periods; returns the person of the indirect amortization and its yearly amount.
fn check_tranche(
    cx: &Ctx,
    v: &mut Issues,
    p: &Property,
    mg: &Mortgage,
    t: &Tranche,
    buy: Option<YearMonth>,
) -> Option<(usize, f64)> {
    let tn = if mg.tranches.len() > 1 {
        format!("{}, {}", p.name, t.name)
    } else {
        p.name.clone()
    };
    if t.periods.is_empty() {
        v.err("realestate", msg!(tranche_no_period, name = tn));
    }
    if t.amount < 0.0 {
        v.err("realestate", msg!(amount_negative, what = arg(&tn)));
    }
    if p.status == PropertyStatus::Owned {
        match t.start {
            None => v.err("realestate", msg!(tranche_start_missing, name = tn)),
            Some(s) if s > cx.start => v.warn("realestate", msg!(tranche_start_after_start, name = tn)),
            _ => {}
        }
    }
    let first = if p.status == PropertyStatus::Owned {
        t.start
    } else {
        buy
    };
    // #52: Account of the indirect amortization; #50: indirect only until before this person's AHV payout.
    let account = match &t.pillar3a {
        None => Some(0),
        Some(id) => {
            let i = cx.plan.household.persons.iter().position(|q| &q.id == id);
            if i.is_none() {
                v.err("realestate", msg!(tranche_pillar3a_person_missing, name = tn, id = id));
            }
            i
        }
    };
    let pillar3a_end = account.and_then(|i| pillar3a_end_of(cx.plan, &cx.r, i));
    let max_q = check_periods(cx, v, &tn, t, first, pillar3a_end);
    account.map(|i| (i, max_q * 4.0))
}

/// Periods of a tranche from `first`; returns the highest indirect amortization per quarter before `pillar3a_end`.
fn check_periods(
    cx: &Ctx,
    v: &mut Issues,
    tn: &str,
    t: &Tranche,
    first: Option<YearMonth>,
    pillar3a_end: Option<YearMonth>,
) -> f64 {
    let mut m = first;
    let mut max_q: f64 = 0.0;
    for (k, d) in t.periods.iter().enumerate() {
        if d.term > 100.0 {
            v.err("realestate", msg!(period_term_too_long, name = tn, period = k + 1));
        }
        if d.term <= 0.0 {
            v.err("realestate", msg!(period_term_not_positive, name = tn, period = k + 1));
        }
        if matches!(d.kind, RateKind::Fixed | RateKind::Market) && d.rate > 0.1 {
            v.warn(
                "realestate",
                msg!(period_rate_high, name = tn, period = k + 1, rate = d.rate),
            );
        }
        if d.kind == RateKind::Saron && d.margin > 0.03 {
            v.warn(
                "realestate",
                msg!(period_margin_high, name = tn, period = k + 1, margin = d.margin),
            );
        }
        let period_end = m.map(|s| s.plus(((d.term * 12.0).round() as i32).max(1)));
        if d.amort_mode == AmortMode::Indirect
            && d.amort > 0.0
            && period_end.is_some_and(|e| e > cx.start)
            && !(m.is_some() && pillar3a_end.is_some() && m >= pillar3a_end)
        {
            max_q = max_q.max(d.amort);
        }
        m = period_end;
    }
    max_q
}
