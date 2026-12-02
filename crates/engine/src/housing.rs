//! Housing share of the living costs (#53).
//!
//! The entered living costs include rent or the monthly property costs. For the simulation the
//! housing share contained in them is deducted and replaced by the simulated housing costs. The housing share is the
//! housing costs in the start month as a monthly average: rent, fix costs and mortgage interest (debt × rate / 12).
//! #264: amortization (direct or indirect) builds wealth and is not part of the housing share; it stays an expense of
//! the simulation. SARON is the plan's fixed value in the start month.

use crate::model::{AfterLast, Plan, PropertyStatus, RateKind};
use crate::resolve::{Curve, Resolver};
use crate::time::YearMonth;

/// Housing costs in the start month in prices of the start month (0 without property and rent).
pub fn start_housing(plan: &Plan, r: &Resolver) -> f64 {
    start_costs(plan, r).0
}

/// #264: Amortization in the start month as a monthly average (quarterly amount / 3), direct and indirect. Before #264
/// it was part of the housing share; [`crate::upgrade`] lowers the living costs of older plans by it.
pub fn start_amortization(plan: &Plan, r: &Resolver) -> f64 {
    start_costs(plan, r).1
}

/// Housing share and amortization in the start month.
fn start_costs(plan: &Plan, r: &Resolver) -> (f64, f64) {
    let Ok(start) = r.milestone("start") else {
        return (0.0, 0.0);
    };
    let saron = Curve::compile(&plan.returns.fixed.saron, r)
        .map_or(0.0, |c| c.at(start))
        .max(0.0);
    let mut sum = 0.0;
    let mut amort = 0.0;
    for p in &plan.realestate.properties {
        let resolve = |t: &Option<crate::time::TimeRef>| t.as_ref().and_then(|t| r.resolve(t).ok().flatten());
        match p.status {
            PropertyStatus::Rent => {
                // Rent «nach Verkauf» is not yet known at the start and does not count.
                let from = resolve(&p.from);
                let until = resolve(&p.until);
                if from.is_some_and(|f| f <= start) && until.is_none_or(|u| start < u) {
                    sum += p.rent.unwrap_or(0.0);
                }
            }
            PropertyStatus::Owned | PropertyStatus::Planned => {
                let first = match p.status {
                    PropertyStatus::Owned => None,
                    _ => match resolve(&p.buy) {
                        Some(b) if b == start => Some(b),
                        _ => continue,
                    },
                };
                if p.status == PropertyStatus::Owned && resolve(&p.sell).is_some_and(|s| s <= start) {
                    continue;
                }
                sum += p.fix_costs;
                let Some(mg) = &p.mortgage else { continue };
                for t in &mg.tranches {
                    let Some(mut m) = first.or(t.start) else { continue };
                    let mut i = 0usize;
                    // Period that contains the start month
                    while !t.periods.is_empty() && i < 1000 {
                        if i >= t.periods.len() && t.after == AfterLast::Repay {
                            break;
                        }
                        let d = &t.periods[i.min(t.periods.len() - 1)];
                        let end: YearMonth = m.plus(((d.term * 12.0).round() as i32).max(1));
                        if m <= start && start < end {
                            let rate = match d.kind {
                                RateKind::Fixed | RateKind::Market => d.rate,
                                RateKind::Saron => saron + d.margin,
                            };
                            sum += t.amount * rate / 12.0;
                            amort += d.amort / 3.0;
                            break;
                        }
                        if m > start {
                            break;
                        }
                        m = end;
                        i += 1;
                    }
                }
            }
        }
    }
    (sum, amort)
}

/// #396: Housing share contained in the entered living costs (card «Ausgaben»): living costs of the first month of the
/// run times the factor of the variation minus the planned spending of that month (without housing). 0 if the living
/// costs do not include the housing costs or without a month.
pub fn spending_housing_share(plan: &Plan, records: &[crate::sim::MonthRecord]) -> f64 {
    let (Some(first), true) = (records.first(), plan.flows.spending_includes_housing) else {
        return 0.0;
    };
    let entered = Resolver::new(plan)
        .and_then(|r| Curve::compile(&plan.flows.spending, &r))
        .map_or(0.0, |c| c.at(first.month));
    entered * plan.flows.spending_factor.unwrap_or(1.0) - first.planned_spending
}

#[cfg(test)]
mod tests;
