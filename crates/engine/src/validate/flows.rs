//! Cash flows and wealth: income, living costs, savings, stock share, reserve, one-off amounts.

use super::{negative, term, Ctx, Issues};
use crate::model::{Plan, Series, SeriesDef, StateSeries};
use crate::resolve::Curve;

/// Amounts of the wealth at the start, not negative.
pub(super) fn check_wealth_amounts(plan: &Plan, v: &mut Issues) {
    negative(v, "wealth", "wealth.cash", msg!(term_cash), plan.wealth.cash);
    negative(v, "wealth", "wealth.stocks", msg!(term_stocks), plan.wealth.stocks);
    negative(v, "wealth", "wealth.bonds", msg!(term_bonds), plan.wealth.bonds);
}

pub(super) fn check(cx: &Ctx, v: &mut Issues) {
    let plan = cx.plan;
    cx.series(
        v,
        "flows",
        term(msg!(term_income)),
        &plan.flows.income,
        Some((0.0, f64::INFINITY)),
    );
    cx.series(v, "flows", term(msg!(term_spending)), &plan.flows.spending, None);
    if plan.flows.spending_includes_housing {
        check_spending_covers_housing(cx, v);
    }
    if let Some(s) = &plan.flows.savings {
        cx.series(v, "flows", term(msg!(term_savings)), s, None);
    }
    check_stock_share(cx, v);
    cx.series(
        v,
        "wealth",
        term(msg!(term_reserve)),
        &plan.wealth.reserve_months,
        Some((0.0, 1200.0)),
    );
    for x in &plan.flows.extras {
        if x.date > cx.end {
            v.warn("flows", msg!(extra_after_end, label = x.label));
        }
    }
}

/// #53: Living costs include housing costs; every row must contain at least the housing share.
fn check_spending_covers_housing(cx: &Ctx, v: &mut Issues) {
    let w = crate::housing::start_housing(cx.plan, &cx.r);
    let check = |v: &mut Issues, field: String, x: f64| {
        if x + 0.005 < w {
            v.err_at("flows", field, msg!(spending_below_housing, spending = x, housing = w));
        }
    };
    match &cx.plan.flows.spending {
        Series::Number(x) | Series::Def(SeriesDef::Const { value: x }) => check(v, "flows.spending.value".into(), *x),
        Series::Def(SeriesDef::Timed { rows }) => {
            for (i, row) in rows.iter().enumerate() {
                check(v, format!("flows.spending.rows.{i}.value"), row.value);
            }
        }
        // #217: the lowest value of the course.
        s @ Series::Def(_) => {
            if let Some(x) = Curve::compile(s, &cx.r).ok().and_then(|c| c.values().reduce(f64::min)) {
                check(v, "flows.spending".into(), x);
            }
        }
    }
}

fn check_stock_share(cx: &Ctx, v: &mut Issues) {
    match &cx.plan.wealth.stock_share {
        StateSeries::Series(s) => cx.series(v, "wealth", term(msg!(term_stock_share)), s, Some((0.0, 1.0))),
        // #218: support points of the characteristic curve, values between 0 and 1.
        StateSeries::Curve(c) => match crate::state::StateLine::compile(c) {
            Ok(line) if line.values().any(|x| !(0.0..=1.0).contains(&x)) => v.err(
                "wealth",
                msg!(
                    series_out_of_range,
                    what = term(msg!(term_stock_share)),
                    lo = 0.0,
                    hi = 1.0
                ),
            ),
            Ok(_) => {}
            Err(e) => v.err(
                "wealth",
                msg!(labeled, what = term(msg!(term_stock_share)), problem = e.message()),
            ),
        },
    }
}
