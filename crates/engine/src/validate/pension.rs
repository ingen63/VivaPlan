//! Pension fund and AHV per person; fixed milestones within the limits, AHV payout age, earned income after the pension
//! fund payout.

use super::{flows, negative, person_name, term, Ctx, Issues};
use crate::message::arg;
use crate::model::{fixed_milestone_message, person_milestones, Person};
use crate::resolve::Curve;
use crate::time::YearMonth;

/// Pension fund and AHV of both persons (with the amounts of the wealth in between, order of the messages); the
/// pension fund payout per person.
pub(super) fn check(cx: &Ctx, v: &mut Issues) -> [Option<YearMonth>; 2] {
    let plan = cx.plan;
    let pk = &plan.pension.pk;
    let retire = cx.resolve(v, "pension", term(msg!(term_pk_payout)), &pk.at);
    cx.resolve(v, "pension", term(msg!(term_ahv_payout)), &plan.pension.ahv.at);
    if !(0.0..=1.0).contains(&pk.lumpsum) {
        v.err("pension", msg!(pk_lumpsum_range));
    }
    if pk.conversion > 0.08 {
        v.warn("pension", msg!(pk_conversion_high, rate = pk.conversion));
    }
    negative(v, "pension", "pension.pk.capital", msg!(term_pk_capital), pk.capital);
    negative(
        v,
        "pension",
        "pension.pk.conversion",
        msg!(term_pk_conversion),
        pk.conversion,
    );
    negative(
        v,
        "pension",
        "pension.ahv.monthly",
        msg!(term_ahv_monthly),
        plan.pension.ahv.monthly,
    );
    flows::check_wealth_amounts(plan, v);
    cx.series(v, "pension", term(msg!(term_pk_contribution)), &pk.contribution, None);
    cx.series(
        v,
        "pension",
        term(msg!(term_pk_interest)),
        &pk.interest,
        Some((-0.5, 1.0)),
    );
    [retire, check_partner(cx, v)]
}

/// Pension fund, AHV and earned income of the partner; the pension fund payout.
fn check_partner(cx: &Ctx, v: &mut Issues) -> Option<YearMonth> {
    let q = cx.plan.partner.as_ref()?;
    let retire = cx.resolve(v, "pension", term(msg!(term_pk_payout_2)), &q.pk.at);
    cx.resolve(v, "pension", term(msg!(term_ahv_payout_2)), &q.ahv.at);
    if !(0.0..=1.0).contains(&q.pk.lumpsum) {
        v.err("pension", msg!(pk_lumpsum_range_2));
    }
    if q.pk.conversion > 0.08 {
        v.warn("pension", msg!(pk_conversion_high_2, rate = q.pk.conversion));
    }
    negative(
        v,
        "pension",
        "partner.pk.capital",
        msg!(term_pk_capital_2),
        q.pk.capital,
    );
    negative(
        v,
        "pension",
        "partner.pk.conversion",
        msg!(term_pk_conversion_2),
        q.pk.conversion,
    );
    negative(
        v,
        "pension",
        "partner.ahv.monthly",
        msg!(term_ahv_monthly_2),
        q.ahv.monthly,
    );
    cx.series(
        v,
        "pension",
        term(msg!(term_pk_contribution_2)),
        &q.pk.contribution,
        None,
    );
    cx.series(
        v,
        "pension",
        term(msg!(term_pk_interest_2)),
        &q.pk.interest,
        Some((-0.5, 1.0)),
    );
    cx.series(
        v,
        "flows",
        term(msg!(term_income_2)),
        &q.income,
        Some((0.0, f64::INFINITY)),
    );
    retire
}

/// #51: Fixed milestones per person within the limits from the settings (#25), AHV payout age and earned income after
/// the pension fund payout.
pub(super) fn check_ages(cx: &Ctx, v: &mut Issues) {
    for problem in cx.plan.limits.problems() {
        v.err("general", msg!(settings_problem, problem = problem));
    }
    for (i, p) in cx.plan.household.persons.iter().take(2).enumerate() {
        check_milestone_limits(cx, v, i, p);
        check_ahv_age(cx, v, i, p);
        check_income_after_pk(cx, v, i);
    }
}

/// Pension fund and AHV milestones of person `i` within the limits of the settings.
fn check_milestone_limits(cx: &Ctx, v: &mut Issues, i: usize, p: &Person) {
    let lim = cx.plan.limits;
    let (pk_id, ahv_id) = person_milestones(i);
    for (id, lo, hi) in [(pk_id, lim.pk_min, lim.pk_max), (ahv_id, lim.ahv_min, lim.ahv_max)] {
        let Ok(m) = cx.r.milestone(id) else { continue };
        let age = f64::from(p.birth.until(m)) / 12.0;
        if age < lo - 1e-9 || age > hi + 1e-9 {
            let name = fixed_milestone_message(id).map(|m| arg(&m));
            let msg = msg!(
                milestone_age_limits,
                name = name,
                age = (age * 10.0).round() / 10.0,
                lo = lo,
                hi = hi
            );
            match cx.plan.milestones.iter().position(|x| x.id == id) {
                Some(k) => v.err_at("milestones", format!("milestones.{k}.years"), msg),
                None => v.err("milestones", msg),
            }
        }
    }
}

/// #191/AK19, AK20: AHV payout by the person's own age (leaflet 3.04: early payout from 63, deferral 1 to 5 years).
fn check_ahv_age(cx: &Ctx, v: &mut Issues, i: usize, p: &Person) {
    let plan = cx.plan;
    let ahv = if i == 0 {
        Some(&plan.pension.ahv)
    } else {
        plan.partner.as_ref().map(|q| &q.ahv)
    };
    let Some(at) = ahv.and_then(|a| cx.r.resolve(&a.at).ok().flatten()) else {
        return;
    };
    let person = crate::ahv::Person::new(p.birth, 0.0, Some(at), false);
    let offset = person.offset();
    let who = if plan.partner.is_some() {
        arg(&msg!(suffix_person, n = i + 1))
    } else {
        crate::message::Arg::Null
    };
    if !(-24..=60).contains(&offset) {
        let age = f64::from(p.birth.until(at)) / 12.0;
        v.warn(
            "pension",
            msg!(ahv_payout_age_law, who = who, age = (age * 10.0).round() / 10.0),
        );
    } else if (1..crate::ahv::MIN_DEFERRAL_MONTHS).contains(&offset) {
        v.warn("pension", msg!(ahv_deferral_short, who = who, months = offset));
    }
}

/// #51: Earned income after the pension fund payout (warning). #236: not if the income ends there anyway.
fn check_income_after_pk(cx: &Ctx, v: &mut Issues, i: usize) {
    let plan = cx.plan;
    let (income, indexed, ends) = if i == 0 {
        (
            Some(&plan.flows.income),
            crate::indexation::Indexation::of(plan).income[0],
            plan.flows.income_ends_at_retirement,
        )
    } else {
        (
            plan.partner.as_ref().map(|q| &q.income),
            crate::indexation::Indexation::of(plan).income[1],
            plan.partner.as_ref().is_some_and(|q| q.income_ends_at_retirement),
        )
    };
    let income = income.filter(|_| !ends);
    // #58: Indexed to inflation, the amount is in prices of the start (inflation depends on the path).
    // #171: Indexed and nominal are two messages.
    let (Some(income), Ok(pk_at)) = (income, cx.r.milestone(person_milestones(i).0)) else {
        return;
    };
    let Ok(c) = Curve::compile(income, &cx.r) else { return };
    if let Some(x) = c.first_above(pk_at.max(cx.start), cx.end, 0.005) {
        let text = if indexed {
            msg!(income_after_pk_indexed, at = pk_at, amount = x)
        } else {
            msg!(income_after_pk, at = pk_at, amount = x)
        };
        v.warn(
            "flows",
            if plan.household.persons.len() > 1 {
                msg!(labeled, what = person_name(plan, i), problem = text)
            } else {
                text
            },
        );
    }
}
