//! Withdrawal strategy: parameters per strategy, guardrails, floor and ceiling of the living costs.

use super::{Ctx, Issues};
use crate::model::{Strategy, Withdrawal};
use crate::time::YearMonth;

/// `retire`: the latest pension fund payout of the persons.
pub(super) fn check(cx: &Ctx, v: &mut Issues, retire: Option<YearMonth>) {
    let w = &cx.plan.withdrawal;
    match w.strategy {
        Strategy::Standard => {}
        Strategy::ThreeBuckets => check_buckets(v, w, retire),
        Strategy::FixedRate | Strategy::Guardrails | Strategy::Vpw | Strategy::Endowment | Strategy::Custom => {
            match w.strategy {
                Strategy::FixedRate => check_fixed_rate(v, w),
                Strategy::Custom => check_custom(v, w),
                Strategy::Vpw => check_vpw(cx, v, retire),
                Strategy::Endowment => check_endowment(v, w),
                _ => check_guardrails(v, w),
            }
            check_limits(v, w);
            if retire.is_none() {
                v.warn("withdrawal", msg!(withdrawal_without_retirement));
            }
        }
    }
}

fn rate_ok(r: f64) -> bool {
    r > 0.0 && r <= 1.0
}

fn check_buckets(v: &mut Issues, w: &Withdrawal, retire: Option<YearMonth>) {
    let b = w.buckets.clone().unwrap_or_default();
    if b.cash_years < 0.0 || b.bond_years < 0.0 {
        v.err("withdrawal", msg!(buckets_negative));
    }
    if b.cash_years + b.bond_years > 15.0 {
        v.warn("withdrawal", msg!(buckets_too_large));
    }
    if retire.is_none() {
        v.warn("withdrawal", msg!(buckets_without_retirement));
    }
    // #6: If the guardrails steer spending, their checks and those of the limits apply.
    if w.buckets_with_guardrails() {
        check_guardrails(v, w);
        check_limits(v, w);
    }
}

fn check_fixed_rate(v: &mut Issues, w: &Withdrawal) {
    let r = w.fixed_rate.clone().unwrap_or_default().rate;
    if !rate_ok(r) {
        v.err("withdrawal", msg!(withdrawal_rate_range));
    } else if r > 0.07 {
        v.warn("withdrawal", msg!(withdrawal_rate_high, rate = r));
    }
}

fn check_vpw(cx: &Ctx, v: &mut Issues, retire: Option<YearMonth>) {
    let x = cx.plan.withdrawal.vpw.clone().unwrap_or_default();
    if x.horizon_age <= 0.0 || x.real_return <= -1.0 {
        v.err("withdrawal", msg!(vpw_invalid));
        return;
    }
    // The withdrawals start at the retirement (at the latest the start); a planning age at or below the age then would
    // withdraw the whole liquid wealth in the first year.
    let from = retire.unwrap_or(cx.start).max(cx.start);
    let age = f64::from(cx.plan.household.persons[0].birth.until(from)) / 12.0;
    if x.horizon_age <= age {
        v.err_at(
            "withdrawal",
            "withdrawal.vpw.horizonAge",
            msg!(
                vpw_horizon_too_low,
                horizon = x.horizon_age,
                age = (age * 10.0).floor() / 10.0
            ),
        );
    }
}

/// #323: The own rule: every problem of its trees at the path of the node.
fn check_custom(v: &mut Issues, w: &Withdrawal) {
    let Some(rule) = &w.custom else {
        v.err_at("withdrawal", "withdrawal.custom", msg!(custom_rule_missing));
        return;
    };
    if let Err(problems) = crate::custom::compile(rule, "withdrawal.custom") {
        for p in problems {
            v.err_at("withdrawal", p.path, p.message);
        }
    }
}

fn check_endowment(v: &mut Issues, w: &Withdrawal) {
    let x = w.endowment.clone().unwrap_or_default();
    if !rate_ok(x.rate) || !(0.0..=1.0).contains(&x.smoothing) {
        v.err("withdrawal", msg!(endowment_invalid));
    }
}

/// Parameters of the guardrails (strategy «Guardrails» and «3-Topf» with guardrails).
fn check_guardrails(v: &mut Issues, w: &Withdrawal) {
    let g = w.guardrails.clone().unwrap_or_default();
    if !(g.initial_rate > 0.0 && g.initial_rate <= 1.0) {
        v.err("withdrawal", msg!(guardrails_initial_rate));
    }
    if g.upper < 0.0 || g.lower < 0.0 || g.lower >= 1.0 {
        v.err("withdrawal", msg!(guardrails_bands));
    }
    if !(0.0..1.0).contains(&g.adjust) {
        v.err("withdrawal", msg!(guardrails_adjust));
    }
}

/// Floor and ceiling of the living costs.
fn check_limits(v: &mut Issues, w: &Withdrawal) {
    if w.floor.is_some_and(|f| f < 0.0) || w.ceiling.is_some_and(|c| c < 0.0) {
        v.err("withdrawal", msg!(spending_limits_negative));
    }
    if let (Some(f), Some(c)) = (w.floor, w.ceiling) {
        if c > 0.0 && f > c {
            v.err("withdrawal", msg!(spending_floor_above_ceiling));
        }
    }
}
