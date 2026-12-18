//! Pillar 3a (#52): accounts, contribution, payout plan and tranches, early withdrawals; maximum amount together with
//! the indirect amortization.

use super::{person_name, realestate::owns_home_in, Ctx, Issues};
use crate::message::Message;
use crate::model::{
    person_milestones, pillar3a_earliest, pillar3a_end, PayoutAt, PayoutUse, Person, Pillar3aAccount, Plan,
    EARLY_WITHDRAWAL_GAP_MONTHS,
};
use crate::resolve::{Curve, Resolver};
use crate::time::YearMonth;

/// #152: Maximum pillar 3a contribution of person `p` per year: without a pension fund the large pillar 3a.
fn pillar3a_max_of(lim: &crate::settings::Limits, p: &Person) -> f64 {
    if p.no_pension_fund {
        lim.pillar3a_max_large
    } else {
        lim.pillar3a_max
    }
}

/// #152/AK8: Large pillar 3a: the contributions (with the indirect amortization) may not exceed 20 % of the earned
/// income per year, the same rule as for the deduction. Warning for the first month from `from` until before `pillar3a_end`
/// (end of the contributions, at most the month after the end of the plan) in which the earned income of person `i` (per month × 12) is too low.
#[allow(clippy::too_many_arguments)]
fn large_pillar3a_over_income(
    plan: &Plan,
    r: &Resolver,
    i: usize,
    from: YearMonth,
    pillar3a_end: YearMonth,
    contribution: f64,
    indirect: f64,
    who: &Message,
) -> Option<Message> {
    let total = contribution + indirect;
    if !plan.household.persons.get(i)?.no_pension_fund {
        return None;
    }
    let income = plan.person_inputs(i)?.income;
    let curve = Curve::compile(income, r).ok()?;
    let mut m = from;
    while m < pillar3a_end {
        let limit = crate::sim::LARGE_PILLAR3A_SHARE * 12.0 * curve.at(m);
        if total > limit + 0.005 {
            return Some(msg!(
                pillar3a_over_income,
                who = who.clone(),
                contribution = contribution,
                indirect = indirect,
                limit = limit,
                from = m
            ));
        }
        m = m.plus(1);
    }
    None
}

/// #341: End of the pillar 3a of person `i` as the simulation computes it (reference age, with earned income up to 5
/// years later); `None` without the person.
pub(super) fn pillar3a_end_of(plan: &Plan, r: &Resolver, i: usize) -> Option<YearMonth> {
    let birth = plan.household.persons.get(i)?.birth;
    let input = plan.person_inputs(i)?;
    let (income, ends) = (input.income, input.income_ends_at_retirement);
    let curve = Curve::compile(income, r).ok()?;
    let stop = if ends {
        r.milestone(person_milestones(i).0).ok()
    } else {
        None
    };
    Some(pillar3a_end(birth, |m| {
        !stop.is_some_and(|e| m >= e) && curve.at(m) > 0.0
    }))
}

/// #478: First month in which the contributions of person `i` stop because the earned income ends (before `end`).
fn pillar3a_contribution_end_of(
    plan: &Plan,
    r: &Resolver,
    i: usize,
    from: YearMonth,
    end: YearMonth,
) -> Option<YearMonth> {
    let input = plan.person_inputs(i)?;
    let curve = Curve::compile(input.income, r).ok()?;
    let stop = if input.income_ends_at_retirement {
        r.milestone(person_milestones(i).0).ok()
    } else {
        None
    };
    crate::model::pillar3a_contribution_end(from, end, |m| !stop.is_some_and(|e| m >= e) && curve.at(m) > 0.0)
}

/// «Säule 3a» or «Säule 3a von <name>» with two persons.
fn who_of(plan: &Plan, i: usize) -> Message {
    if plan.household.persons.len() > 1 {
        msg!(pillar3a_of, name = person_name(plan, i))
    } else {
        msg!(pillar3a)
    }
}

/// An account of the pillar 3a with its person `i`.
struct Account<'a> {
    k: usize,
    acc: &'a Pillar3aAccount,
    i: usize,
    who: Message,
    /// Indirect amortization of the person per year.
    indirect: f64,
    /// End of the pillar 3a (#341).
    pillar3a_end: Option<YearMonth>,
    birth: YearMonth,
}

impl Account<'_> {
    fn field(&self, name: &str) -> String {
        format!("pillar3a.{}.{name}", self.k)
    }
    /// Without a tranche with indirect amortization there is nothing to repay: the payout goes into wealth.
    fn repay_possible(&self) -> bool {
        self.indirect > 0.0
    }
}

/// `retire_of`: the pension fund payout per person; `indirect`: the indirect amortization per person and year.
pub(super) fn check(cx: &Ctx, v: &mut Issues, retire_of: [Option<YearMonth>; 2], indirect: [f64; 2]) {
    let plan = cx.plan;
    for (k, acc) in plan.pillar3a.iter().enumerate() {
        let Some(i) = plan.household.persons.iter().position(|q| q.id == acc.person) else {
            v.err("pillar3a", msg!(pillar3a_person_missing, person = acc.person));
            continue;
        };
        let a = Account {
            k,
            acc,
            i,
            who: who_of(plan, i),
            indirect: indirect[i.min(1)],
            pillar3a_end: pillar3a_end_of(plan, &cx.r, i),
            birth: plan.household.persons[i].birth,
        };
        check_account(cx, v, &a);
        if a.acc.tranches_on().is_some() {
            check_tranches(v, &a);
        }
        check_payouts(cx, v, &a, retire_of);
    }
    check_indirect_only(cx, v, indirect);
}

/// Balance, rate, contribution and use of the remainder.
fn check_account(cx: &Ctx, v: &mut Issues, a: &Account) {
    let plan = cx.plan;
    let (acc, who) = (a.acc, &a.who);
    if plan.pillar3a[..a.k].iter().any(|x| x.person == acc.person) {
        v.err("pillar3a", msg!(pillar3a_duplicate, who = who));
    }
    if acc.balance < 0.0 {
        v.err_at(
            "pillar3a",
            a.field("balance"),
            msg!(pillar3a_balance_negative, who = who),
        );
    }
    if !(-0.5..=1.0).contains(&acc.rate) {
        v.err_at("pillar3a", a.field("rate"), msg!(pillar3a_rate_range, who = who));
    }
    // #152: without a pension fund the maximum of the large pillar 3a, as for the deduction.
    let max = pillar3a_max_of(&plan.limits, &plan.household.persons[a.i]);
    if !(acc.contribution >= 0.0 && acc.contribution <= max) {
        v.err_at(
            "pillar3a",
            a.field("contribution"),
            msg!(pillar3a_contribution_range, who = who, max = max),
        );
    }
    if acc.contribution + a.indirect > max + 0.005 && max >= 0.0 {
        v.warn(
            "pillar3a",
            msg!(
                pillar3a_over_max,
                who = who,
                contribution = acc.contribution,
                indirect = a.indirect,
                max = max
            ),
        );
    } else {
        let until = a.pillar3a_end.unwrap_or(cx.end).min(cx.end.plus(1));
        let over = large_pillar3a_over_income(plan, &cx.r, a.i, cx.start, until, acc.contribution, a.indirect, who);
        if let Some(text) = over {
            v.warn("pillar3a", text);
        }
    }
    // #478: contributions need earned income; they stop when it ends (the simulation cuts them, the check names it)
    if acc.contribution > 0.0 {
        if let Some(until) = a.pillar3a_end {
            if let Some(stop) = pillar3a_contribution_end_of(plan, &cx.r, a.i, cx.start, until) {
                v.warn(
                    "pillar3a",
                    msg!(pillar3a_contribution_ends, who = who, date = stop, end = until),
                );
            }
        }
    }
    if acc.usage == PayoutUse::Repay && !a.repay_possible() {
        v.warn("pillar3a", msg!(pillar3a_repay_without_indirect, who = who));
    }
    // #301: an early withdrawal is a single payout, not the remainder or the tranches.
    if acc.usage == PayoutUse::Home {
        v.err_at("pillar3a", a.field("use"), msg!(pillar3a_home_not_for_rest, who = who));
    }
}

/// #300: tranches instead of the payout plan (it is locked, its rows are not checked).
fn check_tranches(v: &mut Issues, a: &Account) {
    let Some(t) = a.acc.tranches_on() else { return };
    let who = &a.who;
    let ok_age = (60..=65).contains(&t.from_age);
    let ok_count = (1..=6).contains(&t.count);
    if !ok_age {
        v.err_at(
            "pillar3a",
            a.field("tranches.fromAge"),
            msg!(pillar3a_tranches_from_age, who = who),
        );
    }
    if !ok_count {
        v.err_at(
            "pillar3a",
            a.field("tranches.count"),
            msg!(pillar3a_tranches_count, who = who),
        );
    }
    let (Some(end), true, true) = (a.pillar3a_end, ok_age, ok_count) else {
        return;
    };
    let (first, last) = (t.month(a.birth, 0), t.month(a.birth, t.count - 1));
    let earliest = pillar3a_earliest(a.birth);
    if first < earliest {
        v.err_at(
            "pillar3a",
            a.field("tranches.fromAge"),
            msg!(
                pillar3a_payout_too_early,
                who = who,
                date = first,
                reference = a.birth.plus(crate::ahv::REFERENCE_AGE_MONTHS),
                earliest = earliest
            ),
        );
    }
    // #300/AK4, #341/AK4: the last tranche at the latest at the end of the pillar 3a.
    if last > end {
        v.err_at(
            "pillar3a",
            a.field("tranches.count"),
            msg!(
                pillar3a_tranches_after_ahv,
                who = who,
                age = t.from_age + t.count - 1,
                date = last,
                end = end
            ),
        );
    }
}

/// Rows of the payout plan; #301: early withdrawals for home ownership (#341: before 5 years before the reference
/// age), at least 5 years apart.
fn check_payouts(cx: &Ctx, v: &mut Issues, a: &Account, retire_of: [Option<YearMonth>; 2]) {
    let tranches = a.acc.tranches_on().is_some();
    let earliest = a.pillar3a_end.map(|_| pillar3a_earliest(a.birth));
    let mut early: Vec<(YearMonth, String)> = Vec::new();
    for (j, x) in a.acc.payouts.iter().enumerate() {
        // #300: with tranches the payout plan is locked; #301: except early withdrawals.
        if tranches && !x.usage.allows_early() {
            continue;
        }
        // #55: Point in time as a date or age; the message is at the respective field.
        let at_field = match x.kind {
            PayoutAt::Date => a.field(&format!("payouts.{j}.date")),
            PayoutAt::Age => a.field(&format!("payouts.{j}.years")),
        };
        let month = x.month(Some(a.birth));
        let is_early = x.usage.allows_early() && month.zip(earliest).is_some_and(|(d, e)| d < e);
        if tranches && !is_early {
            continue;
        }
        let Some(date) = month else {
            let text = match x.kind {
                PayoutAt::Date => msg!(pillar3a_payout_date_invalid, who = a.who, n = j + 1),
                PayoutAt::Age => msg!(pillar3a_payout_age_invalid, who = a.who, n = j + 1),
            };
            v.err_at("pillar3a", at_field, text);
            continue;
        };
        let row = Payout {
            j,
            date,
            at_field,
            usage: x.usage,
            amount: x.amount,
        };
        check_payout(cx, v, a, &row, earliest);
        if is_early {
            early.push((date, row.at_field.clone()));
        }
        // A lump sum of the pension fund in the same year raises the progression.
        let pk_lumpsum = [
            cx.plan.pension.pk.lumpsum,
            cx.plan.partner.as_ref().map_or(0.0, |q| q.pk.lumpsum),
        ];
        if let (Some(pm), true) = (retire_of[a.i.min(1)], pk_lumpsum[a.i.min(1)] > 0.0) {
            if pm.year() == date.year() {
                v.warn(
                    "pillar3a",
                    msg!(pillar3a_payout_same_year_as_pk, who = a.who, date = date),
                );
            }
        }
    }
    // #301/AK4: at least 5 years between two early withdrawals (BVV 3 Art. 3 para. 4).
    early.sort();
    for w in early.windows(2) {
        if w[1].0 < w[0].0.plus(EARLY_WITHDRAWAL_GAP_MONTHS) {
            v.err_at(
                "pillar3a",
                w[1].1.clone(),
                msg!(pillar3a_early_too_close, who = a.who, first = w[0].0, second = w[1].0),
            );
        }
    }
}

/// A row of the payout plan with a valid month.
struct Payout {
    j: usize,
    date: YearMonth,
    at_field: String,
    usage: PayoutUse,
    amount: Option<f64>,
}

/// Month, amount and use of a payout.
fn check_payout(cx: &Ctx, v: &mut Issues, a: &Account, x: &Payout, earliest: Option<YearMonth>) {
    let (who, date) = (&a.who, x.date);
    let is_early = x.usage.allows_early() && earliest.is_some_and(|e| date < e);
    if let (Some(end), Some(earliest)) = (a.pillar3a_end, earliest) {
        // #301/AK2: home ownership and repayment of the mortgage at any age.
        if date < earliest && !x.usage.allows_early() {
            v.err_at(
                "pillar3a",
                x.at_field.clone(),
                msg!(
                    pillar3a_payout_too_early,
                    who = who,
                    date = date,
                    reference = a.birth.plus(crate::ahv::REFERENCE_AGE_MONTHS),
                    earliest = earliest
                ),
            );
        } else if date > end {
            v.warn(
                "pillar3a",
                msg!(pillar3a_payout_after_ahv, who = who, date = date, end = end),
            );
        }
    }
    if x.amount.is_some_and(|b| b.is_nan() || b <= 0.0) {
        v.err_at(
            "pillar3a",
            a.field(&format!("payouts.{}.amount", x.j)),
            msg!(pillar3a_payout_amount, who = who, date = date),
        );
    }
    if x.usage == PayoutUse::Repay && !a.repay_possible() {
        v.warn(
            "pillar3a",
            msg!(pillar3a_payout_repay_without_indirect, who = who, date = date),
        );
    }
    // #301/AK5: an early withdrawal needs an owner-occupied property in the month of the payout.
    if (x.usage == PayoutUse::Home || is_early) && !owns_home_in(cx.plan, &cx.r, date) {
        v.err_at(
            "pillar3a",
            x.at_field.clone(),
            msg!(pillar3a_early_without_home, who = who, date = date),
        );
    }
}

/// Indirect amortization without an entered 3a account: check the maximum amount anyway.
fn check_indirect_only(cx: &Ctx, v: &mut Issues, indirect: [f64; 2]) {
    let plan = cx.plan;
    for (i, p) in plan.household.persons.iter().take(2).enumerate() {
        if plan.pillar3a.iter().any(|a| a.person == p.id) {
            continue;
        }
        let indirect = indirect[i];
        let max = pillar3a_max_of(&plan.limits, p);
        let who = who_of(plan, i);
        if indirect > max + 0.005 {
            v.warn(
                "pillar3a",
                msg!(
                    pillar3a_over_max,
                    who = who,
                    contribution = 0,
                    indirect = indirect,
                    max = max
                ),
            );
        } else {
            let pillar3a_end = pillar3a_end_of(plan, &cx.r, i).unwrap_or(cx.end).min(cx.end.plus(1));
            if let Some(text) = large_pillar3a_over_income(plan, &cx.r, i, cx.start, pillar3a_end, 0.0, indirect, &who)
            {
                v.warn("pillar3a", text);
            }
        }
    }
}
