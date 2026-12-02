//! #396: Amortization plan of the mortgages for the card «Hypothek» of the editor (preview): periods of every tranche
//! with rate, amortization and debt, and per property the interest per month at the start. The periods come from
//! [`schedule`], the same function the simulation compiles the tranches with; the amounts follow the plan as
//! entered (SARON of the start month, no affordability check, no emergency sale).

use super::compile_property::schedule;
use super::*;

/// One period of a tranche as the editor shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodView {
    /// Row of the period in the plan; from the number of periods on a renewal of the last one.
    pub index: usize,
    pub start: YearMonth,
    pub end: YearMonth,
    /// First month of the period within the plan (the start of the plan for a period already running).
    pub from: YearMonth,
    /// SARON period (rate = SARON + margin, at least 0).
    pub saron: bool,
    /// Interest p.a. of the period.
    pub rate: f64,
    /// Amortization per quarter.
    pub amort: f64,
    /// Direct amortization: entered as direct, or the period starts at the end of the pillar 3a or later.
    pub direct: bool,
    /// Indirect amortization that switches to direct at the end of the pillar 3a within the period.
    pub to_pillar3a_end: bool,
    /// The period starts at the end of the pillar 3a or later (only direct amortization possible, #50).
    pub after_pillar3a_end: bool,
    /// Debt at the start and at the end of the period (`None` for a period that ended before the plan starts).
    pub before: Option<f64>,
    pub after: Option<f64>,
    /// The period ended before the plan starts.
    pub past: bool,
    /// Renewal of the last period of the plan.
    pub renewal: bool,
}

/// Amortization plan of one property.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MortgageView {
    /// Periods per tranche, in the order of the tranches of the plan (empty: no periods, e.g. purchase not fixed).
    pub tranches: Vec<Vec<PeriodView>>,
    /// Interest per month of the current (owned) or first (planned) period of all tranches.
    pub interest_monthly: f64,
    /// Direct and indirect amortization per quarter of these periods.
    pub direct_quarterly: f64,
    pub indirect_quarterly: f64,
}

/// Number of quarter ends (March, June, September, December) in the months `a` to `b` − 1.
fn quarter_ends(a: YearMonth, b: YearMonth) -> i32 {
    if b <= a {
        return 0;
    }
    b.0.div_euclid(3) - a.0.div_euclid(3)
}

/// End of the pillar 3a per person (`ends`, from the preview); without it the AHV payout of the person (milestone
/// `ahv` for the first, `ahv2` for the second person). `None`: unknown, the amortization stays indirect.
fn pillar3a_end(
    plan: &Plan,
    r: &Resolver,
    ends: &[(String, Option<YearMonth>)],
    person: Option<&str>,
) -> Option<YearMonth> {
    let first = plan.household.persons.first().map(|p| p.id.as_str());
    let id = person.filter(|p| !p.is_empty()).or(first)?;
    if let Some(end) = ends.iter().find(|(p, _)| p == id).and_then(|(_, e)| *e) {
        return Some(end);
    }
    let second = person.is_some_and(|p| plan.household.persons.iter().position(|q| q.id == p) == Some(1));
    r.milestone(if second { "ahv2" } else { "ahv" }).ok()
}

/// SARON of the plan in the start month, as for the housing share ([`crate::housing`]).
fn saron(plan: &Plan, r: &Resolver, start: YearMonth) -> f64 {
    Curve::compile(&plan.returns.fixed.saron, r).map_or(0.0, |c| c.at(start))
}

/// Months of the plan in which a tranche of property `p` runs: first month and limit (exclusive).
fn tranche_span(
    p: &Property,
    t: &Tranche,
    plan: &Plan,
    r: &Resolver,
    end: YearMonth,
) -> Option<(YearMonth, YearMonth)> {
    let res = |x: &Option<crate::time::TimeRef>| x.as_ref().and_then(|x| r.resolve(x).ok().flatten());
    match p.status {
        PropertyStatus::Rent => None,
        PropertyStatus::Owned => {
            let sell = if plan.realestate.never_sell { None } else { res(&p.sell) };
            Some((t.start?, sell.map_or(end.plus(1), |s| s.min(end.plus(1)))))
        }
        PropertyStatus::Planned => Some((res(&p.buy)?, end.plus(1))),
    }
}

/// Periods of one tranche with the debt before and after each period.
fn tranche_view(
    t: &Tranche,
    first: YearMonth,
    limit: YearMonth,
    ctx: (YearMonth, bool, Option<YearMonth>, f64),
) -> Vec<PeriodView> {
    let (start, planned, p3a_end, saron) = ctx;
    let mut amount = t.amount;
    let ahv_reached = |m: YearMonth| p3a_end.is_some_and(|e| m >= e);
    schedule(t, first, limit)
        .periods
        .into_iter()
        .map(|d| {
            let from = if planned { d.start } else { d.start.max(start) };
            let past = d.end <= from;
            let direct = d.direct || ahv_reached(d.start);
            let direct_from = if direct {
                Some(from)
            } else {
                p3a_end.map(|e| e.max(from))
            };
            let paid = direct_from
                .filter(|f| *f < d.end)
                .map_or(0.0, |f| d.amort_q * f64::from(quarter_ends(f, d.end)));
            let (before, after) = if past {
                (None, None)
            } else {
                (Some(amount), Some((amount - paid).max(0.0)))
            };
            if let Some(a) = after {
                amount = a;
            }
            let is_saron = d.kind == RateKind::Saron;
            PeriodView {
                index: d.index,
                start: d.start,
                end: d.end,
                from,
                saron: is_saron,
                rate: if is_saron { (saron + d.margin).max(0.0) } else { d.rate },
                amort: d.amort_q,
                direct,
                to_pillar3a_end: !d.direct && !direct && p3a_end.is_some_and(|e| e < d.end),
                after_pillar3a_end: ahv_reached(d.start),
                before,
                after,
                past,
                renewal: d.index >= t.periods.len(),
            }
        })
        .collect()
}

/// Amortization plan per property of the plan (same order); `ends`: end of the pillar 3a per person from the preview.
/// Without start or end of the plan (or with the end before the start) every tranche is empty.
pub fn mortgage_views(plan: &Plan, ends: &[(String, Option<YearMonth>)]) -> Vec<MortgageView> {
    let r = Resolver::new(plan).ok();
    let span = r
        .as_ref()
        .and_then(|r| Some((r.milestone("start").ok()?, r.milestone("end").ok()?)));
    plan.realestate
        .properties
        .iter()
        .map(|p| {
            let mut v = MortgageView::default();
            for t in p.mortgage.as_ref().map_or(&[][..], |m| &m.tranches[..]) {
                let periods = match (&r, span) {
                    (Some(r), Some((start, end))) if end > start => {
                        tranche_span(p, t, plan, r, end).map_or(vec![], |(first, limit)| {
                            let ctx = (
                                start,
                                p.status == PropertyStatus::Planned,
                                pillar3a_end(plan, r, ends, t.pillar3a.as_deref()),
                                saron(plan, r, start),
                            );
                            tranche_view(t, first, limit, ctx)
                        })
                    }
                    _ => vec![],
                };
                if let Some(cur) = periods.iter().find(|x| !x.past) {
                    v.interest_monthly += cur.before.unwrap_or(0.0) * cur.rate / 12.0;
                    if cur.direct {
                        v.direct_quarterly += cur.amort;
                    } else {
                        v.indirect_quarterly += cur.amort;
                    }
                }
                v.tranches.push(periods);
            }
            v
        })
        .collect()
}

#[cfg(test)]
mod tests;
