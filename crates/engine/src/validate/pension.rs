//! Pension fund and AHV per person; fixed milestones within the limits, AHV payout age, earned income and pension fund
//! contributions after the pension fund payout.

use super::{flows, negative, person_name, term, Ctx, Issues};
use crate::message::{arg, Code, Message};
use crate::model::{fixed_milestone_message, person_milestones, Person, Plan};
use crate::resolve::Curve;
use crate::time::YearMonth;

/// Pension fund and AHV of both persons (with the amounts of the wealth in between, order of the messages); the
/// pension fund payout per person.
pub(super) fn check(cx: &Ctx, v: &mut Issues) -> [Option<YearMonth>; 2] {
    let first = check_person(cx, v, 0, &FIRST);
    [first, check_person(cx, v, 1, &SECOND)]
}

/// #393: Message keys and field prefix of the pension fund and AHV of one person.
struct PersonKeys {
    /// Prefix of the fields (`pension`, `partner`).
    prefix: &'static str,
    pk_payout: Code,
    ahv_payout: Code,
    lumpsum_range: Code,
    conversion_high: Code,
    pk_capital: Code,
    pk_conversion: Code,
    ahv_monthly: Code,
    pk_contribution: Code,
    pk_interest: Code,
    /// Checks after the amounts (the first person: the amounts of the wealth, order of the messages).
    after_amounts: fn(&Plan, &mut Issues),
    /// Earned income (the second person; the first one's is checked with the flows).
    income: Option<Code>,
}

const FIRST: PersonKeys = PersonKeys {
    prefix: "pension",
    pk_payout: Code::term_pk_payout,
    ahv_payout: Code::term_ahv_payout,
    lumpsum_range: Code::pk_lumpsum_range,
    conversion_high: Code::pk_conversion_high,
    pk_capital: Code::term_pk_capital,
    pk_conversion: Code::term_pk_conversion,
    ahv_monthly: Code::term_ahv_monthly,
    pk_contribution: Code::term_pk_contribution,
    pk_interest: Code::term_pk_interest,
    after_amounts: flows::check_wealth_amounts,
    income: None,
};

const SECOND: PersonKeys = PersonKeys {
    prefix: "partner",
    pk_payout: Code::term_pk_payout_2,
    ahv_payout: Code::term_ahv_payout_2,
    lumpsum_range: Code::pk_lumpsum_range_2,
    conversion_high: Code::pk_conversion_high_2,
    pk_capital: Code::term_pk_capital_2,
    pk_conversion: Code::term_pk_conversion_2,
    ahv_monthly: Code::term_ahv_monthly_2,
    pk_contribution: Code::term_pk_contribution_2,
    pk_interest: Code::term_pk_interest_2,
    after_amounts: |_, _| {},
    income: Some(Code::term_income_2),
};

/// A message without parameters.
fn bare(code: Code) -> Message {
    Message::new(code, Vec::new())
}

/// Pension fund and AHV of person `i` (`None` without the person); the pension fund payout.
fn check_person(cx: &Ctx, v: &mut Issues, i: usize, k: &PersonKeys) -> Option<YearMonth> {
    let input = cx.plan.person_inputs(i)?;
    let (pk, ahv) = (input.pk, input.ahv);
    let retire = cx.resolve(v, "pension", term(bare(k.pk_payout)), &pk.at);
    let ahv_at = cx.resolve(v, "pension", term(bare(k.ahv_payout)), &ahv.at);
    if !(0.0..=1.0).contains(&pk.lumpsum) {
        v.err("pension", bare(k.lumpsum_range));
    }
    if pk.conversion > 0.08 {
        let params = vec![("rate", arg(&pk.conversion))];
        v.warn("pension", Message::new(k.conversion_high, params));
    }
    let field = |name: &str| format!("{}.{name}", k.prefix);
    negative(v, "pension", &field("pk.capital"), bare(k.pk_capital), pk.capital);
    negative(
        v,
        "pension",
        &field("pk.conversion"),
        bare(k.pk_conversion),
        pk.conversion,
    );
    negative(v, "pension", &field("ahv.monthly"), bare(k.ahv_monthly), ahv.monthly);
    check_ahv_max(cx.plan, v, &field("ahv.monthly"), k.ahv_monthly, ahv.monthly);
    check_ahv_zero(cx, v, &field("ahv.monthly"), k.ahv_monthly, ahv.monthly, ahv_at);
    (k.after_amounts)(cx.plan, v);
    cx.series(v, "pension", term(bare(k.pk_contribution)), &pk.contribution, None);
    cx.series(v, "pension", term(bare(k.pk_interest)), &pk.interest, Some((-0.5, 1.0)));
    if let Some(income) = k.income {
        cx.series(v, "flows", term(bare(income)), input.income, Some((0.0, f64::INFINITY)));
    }
    retire
}

/// #431: The entered AHV pension (with 65, before reduction or supplement) above the maximum pension: the cap for
/// married couples divided by 1.5. A warning, the computation stays the same (no capping).
fn check_ahv_max(plan: &Plan, v: &mut Issues, field: &str, what: Code, monthly: f64) {
    let max = plan.household.ahv_couple_cap / 1.5;
    if max > 0.0 && monthly > max {
        let msg = msg!(ahv_above_max, what = term(bare(what)), amount = monthly, max = max);
        v.warn_at("pension", field, msg);
    }
}

/// #488: An AHV pension of 0 whose payout starts within the simulation (start and end included): a hint at the field,
/// the computation stays the same. Early payout and deferral are not told apart.
fn check_ahv_zero(cx: &Ctx, v: &mut Issues, field: &str, what: Code, monthly: f64, at: Option<YearMonth>) {
    if monthly == 0.0 && at.is_some_and(|m| (cx.start..=cx.end).contains(&m)) {
        v.warn_at("pension", field, msg!(ahv_zero, what = term(bare(what))));
    }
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
        check_contribution_after_pk(cx, v, i);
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
    let ahv = plan.person_inputs(i).map(|x| x.ahv);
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

/// #51: Earned income after the pension fund payout (warning). #236: not if the income ends there anyway. #404: not
/// for a person without a pension fund (no payout).
fn check_income_after_pk(cx: &Ctx, v: &mut Issues, i: usize) {
    let plan = cx.plan;
    if plan.household.persons.get(i).is_some_and(|p| p.no_pension_fund) {
        return;
    }
    let input = plan.person_inputs(i);
    let indexed = crate::indexation::Indexation::of(plan).income[i.min(1)];
    let income = input.filter(|x| !x.income_ends_at_retirement).map(|x| x.income);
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

/// #409: Pension fund contributions of person `i` above 0 from the month of the payout on: the simulation books none
/// (the payout runs before the contributions of the month), so the warning names the payout month and the first amount.
fn check_contribution_after_pk(cx: &Ctx, v: &mut Issues, i: usize) {
    let plan = cx.plan;
    if plan.household.persons.get(i).is_some_and(|p| p.no_pension_fund) {
        return;
    }
    let Some(input) = plan.person_inputs(i) else { return };
    let Ok(Some(pk_at)) = cx.r.resolve(&input.pk.at) else {
        return;
    };
    let Ok(c) = Curve::compile(&input.pk.contribution, &cx.r) else {
        return;
    };
    let Some(x) = c.first_above(pk_at.max(cx.start), cx.end, 0.005) else {
        return;
    };
    let text = if crate::indexation::Indexation::of(plan).pk_contribution[i.min(1)] {
        msg!(pk_contribution_after_pk_indexed, at = pk_at, amount = x)
    } else {
        msg!(pk_contribution_after_pk, at = pk_at, amount = x)
    };
    v.warn(
        "pension",
        if plan.household.persons.len() > 1 {
            msg!(labeled, what = person_name(plan, i), problem = text)
        } else {
            text
        },
    );
}
