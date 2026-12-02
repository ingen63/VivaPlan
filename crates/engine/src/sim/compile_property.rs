//! Compiling the properties into the simulator (#319, #394).

use super::*;

/// Properties of the plan; #373: indirect amortization and the pillar 3a payout use the same account, so the index of
/// the account is clamped to the existing ones (`accounts`).
pub(super) fn compile_properties(
    plan: &Plan,
    r: &Resolver,
    ix: &Indexation,
    end: YearMonth,
    accounts: usize,
) -> Result<Vec<CProp>> {
    let mut props = plan
        .realestate
        .properties
        .iter()
        .zip(&ix.properties)
        .map(|(p, pi)| compile_property(p, pi, plan, r, end))
        .collect::<Result<Vec<_>>>()?;
    let last = accounts.saturating_sub(1);
    for t in props.iter_mut().flat_map(|p| p.tranches.iter_mut()) {
        t.account = t.account.min(last);
    }
    Ok(props)
}

#[allow(
    clippy::too_many_lines,
    reason = "compiles one property: purchase, mortgages, sale and costs in the order the simulation needs them"
)]
fn compile_property(p: &Property, ix: &PropertyIndexation, plan: &Plan, r: &Resolver, end: YearMonth) -> Result<CProp> {
    // #273: the default share of the market value for properties without an own tax value (new plans)
    let default_tax_value =
        plan.realestate.default_tax_value && p.tax_value.is_none() && p.status != PropertyStatus::Rent;
    let res = |t: &Option<crate::time::TimeRef>| -> Result<Option<YearMonth>> {
        Ok(match t {
            Some(t) => r.resolve(t)?,
            None => None,
        })
    };
    let buy = res(&p.buy)?;
    // #196: With «Immobilien nie verkaufen» the planned sale is dropped; the mortgage runs until the end.
    let sell = if plan.realestate.never_sell {
        None
    } else {
        res(&p.sell)?
    };
    let mut tranches = vec![];
    if p.status != PropertyStatus::Rent {
        if let Some(mg) = &p.mortgage {
            let limit = match p.status {
                PropertyStatus::Owned => sell.map_or(end.plus(1), |s| s.min(end.plus(1))),
                _ => end.plus(1),
            };
            for t in &mg.tranches {
                let first = match p.status {
                    PropertyStatus::Owned => t
                        .start
                        .ok_or_else(|| Error::Invalid(msg!(tranche_period_start_missing, name = p.name)))?,
                    _ => match buy {
                        Some(b) => b,
                        None => continue,
                    },
                };
                let mut c = schedule(t, first, limit);
                c.account = account_of(t, plan);
                tranches.push(c);
            }
        }
    }
    let trigger = |t: &Option<crate::time::TimeRef>| -> Result<Trigger> {
        let Some(t) = t else { return Ok(Trigger::None) };
        if t.is_after_sale() {
            return Ok(Trigger::LastSale);
        }
        match t.sale_of() {
            None => Ok(Trigger::None),
            Some(id) => plan
                .realestate
                .properties
                .iter()
                .position(|q| q.id.as_deref() == Some(id))
                .map(Trigger::SaleOf)
                .ok_or_else(|| Error::Invalid(msg!(property_reference_missing, name = p.name, id = id))),
        }
    };
    Ok(CProp {
        buy_trigger: if p.status == PropertyStatus::Planned {
            trigger(&p.buy)?
        } else {
            Trigger::None
        },
        rent_trigger: if p.status == PropertyStatus::Rent {
            trigger(&p.from)?
        } else {
            Trigger::None
        },
        max_loan: p
            .mortgage
            .as_ref()
            .is_some_and(|m| m.amount_mode == AmountMode::MaxLoan),
        tranche_defs: p.mortgage.as_ref().map_or(vec![], |m| m.tranches.clone()),
        name: p.name.clone(),
        status: p.status,
        price: p.price,
        bought: p.bought,
        worth: p.worth.unwrap_or(p.price),
        tax_ratio: match (p.status, p.tax_value) {
            (PropertyStatus::Owned, Some(t)) => t.ratio(p.worth.unwrap_or(p.price)),
            (PropertyStatus::Planned, Some(t)) => t.ratio(p.price),
            (_, None) if default_tax_value => DEFAULT_TAX_VALUE_RATE,
            _ => 1.0,
        },
        has_tax_value: p.status != PropertyStatus::Rent && (p.tax_value.is_some() || default_tax_value),
        default_tax_value,
        infl_value: ix.value,
        infl_fix_costs: ix.fix_costs,
        infl_rent: ix.rent,
        fix_costs: p.fix_costs,
        buy,
        sell,
        rent_from: res(&p.from)?,
        rent_until: res(&p.until)?,
        rent: p.rent.unwrap_or(0.0),
        tranches,
    })
}

/// Person (index) whose pillar 3a receives a tranche's indirect amortization; if not given, the first person.
fn account_of(t: &Tranche, plan: &Plan) -> usize {
    t.pillar3a
        .as_deref()
        .and_then(|id| plan.household.persons.iter().position(|p| p.id == id))
        .unwrap_or(0)
        .min(1)
}

/// Periods of a tranche from `first` until before `limit`; after the last defined period the mortgage is
/// renewed (`renew`) or the remaining debt is repaid at the end (`repay`).
pub(super) fn schedule(t: &crate::model::Tranche, first: YearMonth, limit: YearMonth) -> CTranche {
    let mut periods = vec![];
    let mut m = first;
    let mut i = 0;
    while m < limit && !t.periods.is_empty() && i < 1000 {
        if i >= t.periods.len() && t.after == AfterLast::Repay {
            break;
        }
        let d = &t.periods[i.min(t.periods.len() - 1)];
        let end = m.plus(((d.term * 12.0).round() as i32).max(1));
        periods.push(SPeriod {
            start: m,
            end,
            index: i,
            kind: d.kind,
            rate: d.rate,
            margin: d.margin,
            amort_q: d.amort,
            direct: d.amort_mode == AmortMode::Direct,
        });
        m = end;
        i += 1;
    }
    let repay_at = match (t.after, periods.last()) {
        (AfterLast::Repay, Some(last)) if last.end < limit => Some(last.end),
        _ => None,
    };
    CTranche {
        name: t.name.clone(),
        amount: t.amount,
        periods,
        repay_at,
        account: 0,
    }
}
