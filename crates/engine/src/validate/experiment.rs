//! Experiments: scenarios and the saved settings of the optimization.

use super::Issues;
use crate::model::{Plan, ReturnSource, Strategy};

pub(super) fn check_scenarios(plan: &Plan, v: &mut Issues) {
    match crate::scenarios::parse(&plan.scenarios.sweeps)
        .and_then(|sw| crate::scenarios::count_combinations(&sw).map(|_| sw))
    {
        Err(e) => v.err("scenarios", e.message()),
        Ok(sw) => {
            if sw.iter().any(|s| s.param == "wealth.stockShare") && plan.withdrawal.strategy == Strategy::ThreeBuckets {
                v.warn("scenarios", msg!(scenario_stock_share_buckets));
            }
            if sw.iter().any(|s| s.param == "returns.startDate") && plan.returns.source != ReturnSource::Historical {
                v.warn("scenarios", msg!(scenario_start_date_source));
            }
        }
    }
}

pub(super) fn check_optimization(plan: &Plan, v: &mut Issues) {
    let Some(o) = &plan.optimization else { return };
    if !(0.0..=1.0).contains(&o.max_ruin) {
        v.warn("optimize", msg!(optimize_max_ruin));
    }
    if o.paths == 0 || o.check_paths == 0 {
        v.warn("optimize", msg!(optimize_paths));
    }
    for s in crate::optimize::all_strategies() {
        if let Err(e) = crate::optimize::split_defs(s, &o.ranges) {
            v.warn("optimize", msg!(optimize_problem, problem = e.message()));
        }
    }
}
