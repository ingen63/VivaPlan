//! Household, simulation period and milestones; care home per person.

use super::{person_name, term, Ctx, Issues, MAX_PATH_MONTHS};
use crate::model::{MilestoneKind, Plan, PropertyStatus, ReturnSource};
use crate::resolve::Resolver;

/// Highest allowed age at the end of the simulation.
const MAX_AGE: i32 = 120;

/// Longest allowed person name.
const MAX_NAME: usize = 60;

/// Persons, partner and names; `false` without a person (no further checks).
pub(super) fn check_persons(plan: &Plan, v: &mut Issues) -> bool {
    if plan.household.persons.is_empty() {
        v.err("general", msg!(persons_none));
        return false;
    }
    match (plan.household.persons.len(), &plan.partner) {
        (n, _) if n > 2 => v.err("general", msg!(persons_too_many)),
        (1, Some(_)) => v.err("general", msg!(partner_without_person)),
        (2, None) => v.warn("general", msg!(partner_missing)),
        _ => {}
    }
    for (i, p) in plan.household.persons.iter().enumerate() {
        let len = p.name.trim().chars().count();
        if len == 0 {
            v.err_at(
                "general",
                format!("household.persons.{i}.name"),
                msg!(person_name_missing, n = i + 1),
            );
        } else if len > MAX_NAME {
            v.err_at(
                "general",
                format!("household.persons.{i}.name"),
                msg!(person_name_too_long, n = i + 1, max = MAX_NAME),
            );
        }
    }
    if plan.household.ahv_couple_cap <= 0.0 {
        v.err("pension", msg!(ahv_cap_not_positive));
    }
    true
}

/// Resolves the milestones; `None` (no further checks) without start and end or with the end not after the start.
pub(super) fn context<'a>(plan: &'a Plan, v: &mut Issues) -> Option<Ctx<'a>> {
    let r = match Resolver::new(plan) {
        Ok(r) => r,
        Err(e) => {
            v.err("milestones", e.message());
            return None;
        }
    };
    let (start, end) = match (r.milestone("start"), r.milestone("end")) {
        (Ok(s), Ok(e)) => (s, e),
        _ => {
            v.err("milestones", msg!(milestones_start_end_missing));
            return None;
        }
    };
    if end <= start {
        v.err("milestones", msg!(end_before_start));
        return None;
    }
    Some(Ctx { plan, r, start, end })
}

/// Length of the period, memory of Monte Carlo, births and milestones within the period.
pub(super) fn check_period(cx: &Ctx, v: &mut Issues) {
    if cx.start.until(cx.end) > 12 * 100 {
        v.err("milestones", msg!(period_too_long));
    }
    check_paths_memory(cx, v);
    check_births(cx, v);
    check_milestones(cx, v);
}

/// #139: Limit the memory of the Monte Carlo computation (paths × months).
fn check_paths_memory(cx: &Ctx, v: &mut Issues) {
    let plan = cx.plan;
    let months = u64::try_from(cx.start.until(cx.end) + 1).unwrap_or(0);
    let mc = match plan.returns.source {
        ReturnSource::Bootstrap => Some((
            "returns.bootstrap.paths",
            plan.returns.bootstrap.clone().unwrap_or_default().paths,
        )),
        ReturnSource::Parametric => Some((
            "returns.parametric.paths",
            plan.returns.parametric.clone().unwrap_or_default().paths,
        )),
        _ => None,
    };
    if let Some((field, paths)) = mc {
        let paths = paths as u64;
        if months > 0 && paths.saturating_mul(months) > MAX_PATH_MONTHS {
            let max = MAX_PATH_MONTHS / months;
            v.err_at(
                "returns",
                field,
                msg!(paths_memory, paths = paths, months = months, max = max),
            );
        }
    }
}

fn check_births(cx: &Ctx, v: &mut Issues) {
    for (i, p) in cx.plan.household.persons.iter().enumerate() {
        let who = person_name(cx.plan, i);
        if p.birth > cx.start {
            v.err_at(
                "general",
                format!("household.persons.{i}.birth"),
                msg!(birth_after_start, who = who, birth = p.birth, start = cx.start),
            );
        } else if p.birth.until(cx.end) > 12 * MAX_AGE {
            v.err_at(
                "general",
                format!("household.persons.{i}.birth"),
                msg!(person_too_old, who = who, max = MAX_AGE),
            );
        }
    }
}

fn check_milestones(cx: &Ctx, v: &mut Issues) {
    for ms in &cx.plan.milestones {
        if let MilestoneKind::Age { years, .. } = &ms.kind {
            if !(0.0..=130.0).contains(years) {
                v.err(
                    "milestones",
                    msg!(milestone_age_invalid, name = ms.name_arg(), years = years),
                );
            }
        }
        // Start and end themselves never lie before or after.
        let Ok(m) = cx.r.milestone(&ms.id) else { continue };
        if m < cx.start {
            v.warn(
                "milestones",
                msg!(milestone_before_start, name = ms.name_arg(), month = m),
            );
        } else if m > cx.end {
            v.warn("milestones", msg!(milestone_after_end, name = ms.name_arg(), month = m));
        }
    }
}

/// #271: care home per person.
pub(super) fn check_care_home(cx: &Ctx, v: &mut Issues) {
    let plan = cx.plan;
    let people = if plan.partner.is_some() { 2 } else { 1 };
    for (i, p) in plan.household.persons.iter().enumerate().take(people) {
        let Some(c) = &p.care_home else { continue };
        let base = format!("household.persons.{i}.careHome");
        match (&c.at, c.age) {
            (Some(t), _) => {
                cx.resolve(v, "pension", term(msg!(term_care_home, n = i + 1)), t);
            }
            (None, Some(a)) if !(0.0..=crate::resolve::MAX_POINT_AGE).contains(&a) => {
                v.err_at("pension", format!("{base}.age"), msg!(care_home_age_invalid, n = i + 1));
            }
            (None, None) => v.err_at("pension", base.clone(), msg!(care_home_entry_missing, n = i + 1)),
            _ => {}
        }
        if !(c.monthly >= 0.0 && c.monthly.is_finite()) {
            v.err_at(
                "pension",
                format!("{base}.monthly"),
                msg!(care_home_costs_invalid, n = i + 1),
            );
        }
        // #271/AK7: «Immobilien nie verkaufen» has priority over «verkaufen»
        if c.sell
            && plan.realestate.never_sell
            && plan
                .realestate
                .properties
                .iter()
                .any(|q| q.status != PropertyStatus::Rent)
        {
            v.warn_at("pension", format!("{base}.sell"), msg!(care_home_never_sell, n = i + 1));
        }
    }
}
