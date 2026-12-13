//! Returns: fixed returns, real wage growth, investment strategy and the source of the returns.

use std::path::Path;

use super::{term, Ctx, Issues};
use crate::model::{Plan, ReturnSource, Returns};

pub(super) fn check(cx: &Ctx, v: &mut Issues) {
    let ret = &cx.plan.returns;
    cx.series(
        v,
        "returns",
        term(msg!(term_stock_return)),
        &ret.fixed.stocks,
        Some((-0.99, 10.0)),
    );
    cx.series(
        v,
        "returns",
        term(msg!(term_bond_return)),
        &ret.fixed.bonds,
        Some((-0.99, 10.0)),
    );
    cx.series(
        v,
        "returns",
        term(msg!(term_inflation)),
        &ret.fixed.inflation,
        Some((-0.99, 10.0)),
    );
    cx.series(
        v,
        "returns",
        term(msg!(term_saron)),
        &ret.fixed.saron,
        Some((-0.99, 10.0)),
    );
    // #284: real wage growth for the AHV mixed index
    if let Some(g) = ret.real_wage_growth.filter(|g| !(-0.02..=0.03).contains(g)) {
        v.warn_at(
            "returns",
            "returns.realWageGrowth",
            msg!(real_wage_growth_unusual, rate = g),
        );
    }
    // #69: Weights of «Welt individuell»
    if let Some(st) = ret
        .strategy
        .as_ref()
        .filter(|s| s.stocks == crate::model::StockIndex::WorldCustom)
    {
        if let Some(e) = crate::strategy::weight_issue(&st.weights) {
            v.err_at("wealth", "returns.strategy.weights", e);
        }
    }
    check_source(ret, v);
}

/// #435: The historical start within the period of the series that the computation can use, decided by the same
/// function as the computation. A series that cannot be loaded adds nothing: the run names that error (AK3).
pub(super) fn check_series(plan: &Plan, base_dir: &Path, library: Option<&Path>, v: &mut Issues) {
    let ret = &plan.returns;
    let Some(start) = ret.start_date.filter(|_| ret.source == ReturnSource::Historical) else {
        return;
    };
    let Ok(Some(ds)) = crate::batch::returns_series(plan, base_dir, library) else {
        return;
    };
    if let Err(e) = crate::market::check_historical_start(&ds, start) {
        v.err_at("returns", "returns.startDate", e.message());
    }
}

/// Series, start date and parameters of the source of the returns.
fn check_source(ret: &Returns, v: &mut Issues) {
    match ret.source {
        ReturnSource::Fixed => {}
        ReturnSource::Historical | ReturnSource::Rolling => {
            if ret.series.is_none() && ret.strategy.is_none() {
                v.err("returns", msg!(historical_series_missing));
            }
            if ret.source == ReturnSource::Historical && ret.start_date.is_none() {
                v.err("returns", msg!(historical_start_missing));
            }
        }
        ReturnSource::Bootstrap => {
            if ret.series.is_none() && ret.strategy.is_none() {
                v.err("returns", msg!(bootstrap_series_missing));
            }
            let b = ret.bootstrap.clone().unwrap_or_default();
            if b.paths == 0 || b.paths > 1_000_000 {
                v.err("returns", msg!(paths_range));
            }
            if b.block < 1.0 {
                v.err("returns", msg!(block_length_min));
            }
        }
        ReturnSource::Parametric => {
            let q = ret.parametric.clone().unwrap_or_default();
            if q.paths == 0 || q.paths > 1_000_000 {
                v.err("returns", msg!(paths_range));
            }
            if q.sigma < 0.0 || q.jump_sigma < 0.0 || q.jump_lambda < 0.0 {
                v.err("returns", msg!(volatility_negative));
            }
            if q.df != 0.0 && q.df <= 2.0 {
                v.err("returns", msg!(degrees_of_freedom));
            }
        }
    }
}
