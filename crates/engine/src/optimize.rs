//! Optimization of the withdrawal strategy for a fixed base scenario.
//!
//! Goal: keep the probability of ruin up to an age below a limit while making real
//! consumption (median and 10 % percentile over all paths and years from retirement) as high as possible
//! and its year-to-year fluctuation as small as possible.
//!
//! Procedure: improve a strategy's parameters by random search followed by pattern search (coordinate
//! search with shrinking step size) on a set of return paths, then check the result
//! on a second, independent set of paths (different seed). All candidates see
//! the same paths, so differences come from the parameters.
//!
//! Sections (#400): adjusting the plan to the parameters (`adjust`), the metrics (`metrics`), the search (`search`)
//! and the request from the CLI and the user interface (`request`).

use serde::Serialize;
use serde_json::{json, Value};

use crate::batch::Paths;
use crate::measure::{Measurement, Metric, Window};
use crate::message::{Code, Message};
use crate::model::{Goal, Plan, PropertyMode};
use crate::sim::Simulator;
use crate::time::YearMonth;
use crate::{Error, Result};

/// Targets.
#[derive(Clone, Debug)]
pub struct Objective {
    /// Highest allowed probability of ruin (0.05 = 5 %).
    pub max_ruin: f64,
    pub goal: Goal,
    /// Goal «Kein Notverkauf von Immobilien»: minimum share of the planned spending the median consumption must reach.
    pub min_consumption: f64,
    /// Ruin counts only up to this age of the main person (`None` = until the end of the simulation).
    pub ruin_age: Option<f64>,
    /// Weight of the median in the consumption goal; the rest goes to the 10 % percentile.
    pub weight_median: f64,
    /// Penalty for fluctuation: goal × (1 − `vol_weight` × fluctuation).
    pub vol_weight: f64,
    /// Highest allowed fluctuation (mean absolute annual change, 0.1 = 10 %).
    pub max_vol: Option<f64>,
}

impl Default for Objective {
    fn default() -> Self {
        Objective {
            max_ruin: 0.05,
            goal: Goal::Consumption,
            min_consumption: 0.9,
            ruin_age: None,
            weight_median: 0.5,
            vol_weight: 1.0,
            max_vol: None,
        }
    }
}

/// Metrics of a strategy over all paths. Consumption in prices of the start month per year.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub runs: usize,
    /// Share of paths in which wealth is depleted by the target age.
    pub ruin: f64,
    /// Median of annual consumption (all paths and years from retirement).
    pub median: f64,
    /// 10 % percentile of annual consumption.
    pub p10: f64,
    /// Mean absolute change of annual consumption against the previous year, averaged over the paths.
    pub volatility: f64,
    /// Withdrawal rate in the first year of retirement: withdrawal from wealth (living costs and housing costs
    /// minus income, before taxes) relative to liquid wealth at the start; median over the paths.
    pub draw_rate: f64,
    /// Share of paths with at least one unplanned property sale (emergency sale).
    pub emergency_share: f64,
    /// Median of the planned spending per year from retirement (including housing costs, care home costs and the
    /// pillar 3a contribution like the consumption, #378; prices of the start month).
    pub planned: f64,
    /// #197: Nominal end wealth at the percentiles [`END_PERCENTS`], chosen as in `run` (`batch::summarize`).
    pub end_total: [f64; 5],
    /// #205: Share of the months from retirement in which the floor sets the living costs, averaged over the paths.
    /// Missing for strategies without a floor (Standard, 3 buckets without guardrails, floor 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor_share: Option<f64>,
}

/// #205: From this share of months at the floor the result shows the hint that the floor mostly sets the spending.
pub const FLOOR_HINT_SHARE: f64 = 0.5;

/// #197: Percentiles of the end wealth in the results (same as the result of `run` shows).
pub const END_PERCENTS: [u32; 5] = [1, 5, 50, 95, 99];

impl Metrics {
    /// Objective value (higher is better), without constraints. Goal 1: consumption per year. Goal 2: fewer unplanned
    /// sales before a lower probability of ruin (the share weighs so much that ruin only counts on a tie).
    pub fn score(&self, o: &Objective) -> f64 {
        if o.goal == Goal::KeepProperty {
            return -(self.emergency_share * 1e6 + self.ruin);
        }
        let w = o.weight_median.clamp(0.0, 1.0);
        (w * self.median + (1.0 - w) * self.p10) * (1.0 - o.vol_weight * self.volatility).max(0.0)
    }

    /// Violation of the constraints (0 = met).
    pub fn violation(&self, o: &Objective) -> f64 {
        let ruin = (self.ruin - o.max_ruin).max(0.0);
        if o.goal == Goal::KeepProperty {
            let short = if self.planned > 0.0 {
                (o.min_consumption - self.median / self.planned).max(0.0)
            } else {
                0.0
            };
            return ruin + short;
        }
        ruin + o.max_vol.map_or(0.0, |v| (self.volatility - v).max(0.0))
    }

    pub fn feasible(&self, o: &Objective) -> bool {
        self.violation(o) <= 1e-12
    }

    /// Comparison value: feasible candidates by objective, infeasible ones below them by violation.
    /// With the same objective (e.g. fixed spending) the smaller probability of ruin wins.
    pub(crate) fn fitness(&self, o: &Objective) -> f64 {
        let v = self.violation(o);
        if v > 1e-12 {
            -1e9 * (1.0 + v)
        } else if o.goal == Goal::KeepProperty {
            self.score(o)
        } else {
            self.score(o) * (1.0 - 0.05 * self.ruin)
        }
    }
}

/// An adjustable parameter with the default search range.
#[derive(Clone, Copy, Debug)]
pub struct ParamDef {
    pub key: &'static str,
    /// #177: Name (code of the message, `engine.opt_param_*` in the text tables).
    pub label: Code,
    pub lo: f64,
    pub hi: f64,
    /// Displayed as percent.
    pub percent: bool,
    /// Display unit: `unit_percent`, `unit_years`, `unit_months` or `unit_age`.
    pub unit: Code,
    /// Outermost allowed limits for user-chosen ranges.
    pub min: f64,
    pub max: f64,
    /// If not given in the plan, the parameter stays fixed.
    pub fixed: bool,
}

const fn p(key: &'static str, label: Code, lo: f64, hi: f64, unit: Code, min: f64, max: f64) -> ParamDef {
    ParamDef {
        key,
        label,
        lo,
        hi,
        percent: matches!(unit, Code::unit_percent),
        unit,
        min,
        max,
        fixed: false,
    }
}

impl ParamDef {
    /// Name of the parameter.
    pub fn name(&self) -> Message {
        Message::new(self.label, vec![])
    }

    /// Unit of the parameter.
    pub fn unit_name(&self) -> Message {
        Message::new(self.unit, vec![])
    }

    /// Display name with unit, unless it is percent.
    pub fn shown(&self) -> Message {
        if self.percent {
            self.name()
        } else {
            msg!(opt_param_with_unit, name = self.name(), unit = self.unit_name())
        }
    }

    const fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
}

const STOCK_SHARE: ParamDef = p("stockShare", Code::opt_param_stock_share, 0.1, 1.0, PCT, 0.0, 1.0);
const PCT: Code = Code::unit_percent;

/// Ranges per strategy and parameter (key of the strategy, then of the parameter).
pub type Ranges = std::collections::BTreeMap<String, std::collections::BTreeMap<String, crate::model::ParamRange>>;

/// Strategy of the optimization: the withdrawal strategies of the plan plus «3-Topf» with guardrails (#6), which in the
/// plan is «3-Topf» with `buckets.spending = "guardrails"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptStrategy {
    Standard,
    ThreeBuckets,
    ThreeBucketsGuardrails,
    Guardrails,
    FixedRate,
    Vpw,
    Endowment,
    /// #323: Own rule; only as the plan's own strategy (reference), not optimized here (its parameters vary with
    /// `evaluate`).
    Custom,
}

impl OptStrategy {
    /// Strategy of a plan.
    pub fn of(w: &crate::model::Withdrawal) -> Self {
        use crate::model::Strategy;
        match w.strategy {
            Strategy::Standard => OptStrategy::Standard,
            Strategy::ThreeBuckets if w.buckets_with_guardrails() => OptStrategy::ThreeBucketsGuardrails,
            Strategy::ThreeBuckets => OptStrategy::ThreeBuckets,
            Strategy::Guardrails => OptStrategy::Guardrails,
            Strategy::FixedRate => OptStrategy::FixedRate,
            Strategy::Vpw => OptStrategy::Vpw,
            Strategy::Endowment => OptStrategy::Endowment,
            Strategy::Custom => OptStrategy::Custom,
        }
    }
}

/// #177: Name of the strategy (`engine.opt_strategy_<key>` in the text tables).
pub fn strategy_name(s: OptStrategy) -> Message {
    match s {
        OptStrategy::Standard => msg!(opt_strategy_standard),
        OptStrategy::ThreeBuckets => msg!(opt_strategy_three_buckets),
        OptStrategy::ThreeBucketsGuardrails => msg!(opt_strategy_three_buckets_guardrails),
        OptStrategy::Guardrails => msg!(opt_strategy_guardrails),
        OptStrategy::FixedRate => msg!(opt_strategy_fixed_rate),
        OptStrategy::Vpw => msg!(opt_strategy_vpw),
        OptStrategy::Endowment => msg!(opt_strategy_endowment),
        OptStrategy::Custom => msg!(opt_strategy_custom),
    }
}

pub fn strategy_key(s: OptStrategy) -> &'static str {
    match s {
        OptStrategy::Standard => "standard",
        OptStrategy::ThreeBuckets => "three_buckets",
        OptStrategy::ThreeBucketsGuardrails => "three_buckets_guardrails",
        OptStrategy::Guardrails => "guardrails",
        OptStrategy::FixedRate => "fixed_rate",
        OptStrategy::Vpw => "vpw",
        OptStrategy::Endowment => "endowment",
        OptStrategy::Custom => "custom",
    }
}

pub fn all_strategies() -> [OptStrategy; 7] {
    [
        OptStrategy::Standard,
        OptStrategy::ThreeBuckets,
        OptStrategy::ThreeBucketsGuardrails,
        OptStrategy::Guardrails,
        OptStrategy::FixedRate,
        OptStrategy::Vpw,
        OptStrategy::Endowment,
    ]
}

/// Parameters optimized for a strategy. Floor and ceiling stay as in the plan.
#[allow(clippy::too_many_lines, reason = "table: the optimized parameters per strategy")]
pub fn param_defs(s: OptStrategy) -> Vec<ParamDef> {
    let floor = p("floor", Code::opt_param_floor, 0.5, 1.0, PCT, 0.0, 2.0).fixed();
    let ceiling = p("ceiling", Code::opt_param_ceiling, 1.0, 1.5, PCT, 0.0, 5.0).fixed();
    match s {
        OptStrategy::Standard => vec![
            STOCK_SHARE,
            p(
                "reserveMonths",
                Code::opt_param_reserve_months,
                3.0,
                36.0,
                Code::unit_months,
                0.0,
                120.0,
            ),
        ],
        OptStrategy::FixedRate => vec![
            p("rate", Code::opt_param_rate, 0.02, 0.08, PCT, 0.0, 0.5),
            STOCK_SHARE,
            floor,
            ceiling,
        ],
        OptStrategy::Vpw => vec![
            p(
                "horizonAge",
                Code::opt_param_horizon_age,
                85.0,
                105.0,
                Code::unit_age,
                60.0,
                120.0,
            ),
            p("realReturn", Code::opt_param_real_return, -0.01, 0.05, PCT, -0.1, 0.2),
            STOCK_SHARE,
            floor,
            ceiling,
        ],
        OptStrategy::Endowment => vec![
            p("eRate", Code::opt_param_e_rate, 0.02, 0.08, PCT, 0.0, 0.5),
            p("smoothing", Code::opt_param_smoothing, 0.05, 1.0, PCT, 0.0, 1.0),
            STOCK_SHARE,
            floor,
            ceiling,
        ],
        OptStrategy::Guardrails => vec![
            p("initialRate", Code::opt_param_initial_rate, 0.02, 0.08, PCT, 0.0, 0.5),
            p("upper", Code::opt_param_upper, 0.05, 0.5, PCT, 0.0, 2.0),
            p("lower", Code::opt_param_lower, 0.05, 0.5, PCT, 0.0, 2.0),
            p("adjust", Code::opt_param_adjust, 0.02, 0.3, PCT, 0.0, 1.0),
            STOCK_SHARE,
            floor,
            ceiling,
        ],
        OptStrategy::ThreeBuckets => bucket_defs().to_vec(),
        OptStrategy::Custom => vec![STOCK_SHARE, floor, ceiling],
        // #6: Buckets and guardrails; lower guardrail and adjustment are fixed by default.
        OptStrategy::ThreeBucketsGuardrails => {
            let mut v = bucket_defs().to_vec();
            v.extend([
                p("initialRate", Code::opt_param_initial_rate, 0.02, 0.08, PCT, 0.0, 0.5),
                p("upper", Code::opt_param_upper, 0.05, 0.5, PCT, 0.0, 2.0),
                p("lower", Code::opt_param_lower, 0.05, 0.5, PCT, 0.0, 2.0).fixed(),
                p("adjust", Code::opt_param_adjust, 0.02, 0.3, PCT, 0.0, 1.0).fixed(),
                floor,
                ceiling,
            ]);
            v
        }
    }
}

const fn bucket_defs() -> [ParamDef; 3] {
    [
        p(
            "cashYears",
            Code::opt_param_cash_years,
            0.5,
            4.0,
            Code::unit_years,
            0.0,
            20.0,
        ),
        p(
            "bondYears",
            Code::opt_param_bond_years,
            0.0,
            10.0,
            Code::unit_years,
            0.0,
            30.0,
        ),
        p(
            "refillThreshold",
            Code::opt_param_refill_threshold,
            -0.1,
            0.2,
            PCT,
            -1.0,
            1.0,
        ),
    ]
}

/// Parameters of a strategy according to the settings: `(varied, fixed)`. Varied parameters carry
/// the chosen range; fixed ones keep the value of the plan.
pub fn split_defs(s: OptStrategy, ranges: &Ranges) -> Result<(Vec<ParamDef>, Vec<ParamDef>)> {
    let (mut varied, mut fixed) = (vec![], vec![]);
    for mut d in param_defs(s) {
        let r = ranges.get(strategy_key(s)).and_then(|m| m.get(d.key));
        if r.and_then(|r| r.fixed).unwrap_or(d.fixed) {
            fixed.push(d);
            continue;
        }
        let (lo, hi) = (
            r.and_then(|r| r.lo).unwrap_or(d.lo),
            r.and_then(|r| r.hi).unwrap_or(d.hi),
        );
        let show = |v: f64| {
            if d.percent {
                crate::message::arg(&msg!(percent_value, value = (v * 1e4).round() / 100.0))
            } else {
                crate::message::arg(&v)
            }
        };
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(Error::Invalid(msg!(
                optimize_range_invalid,
                strategy = strategy_name(s),
                param = d.name(),
                lo = show(lo),
                hi = show(hi)
            )));
        }
        if lo < d.min || hi > d.max {
            return Err(Error::Invalid(msg!(
                optimize_range_limits,
                strategy = strategy_name(s),
                param = d.name(),
                min = show(d.min),
                max = show(d.max)
            )));
        }
        (d.lo, d.hi) = (lo, hi);
        varied.push(d);
    }
    Ok((varied, fixed))
}

/// Details of a parameter for the user interface.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogParam {
    pub key: &'static str,
    /// #177: Name and unit as messages (the user interface translates them by the code).
    pub label: Message,
    pub unit: Message,
    pub percent: bool,
    pub lo: f64,
    pub hi: f64,
    pub min: f64,
    pub max: f64,
    /// Without a setting of its own the parameter stays fixed.
    pub fixed: bool,
    /// Value in the plan (`None`: not set, the strategy uses its default value).
    pub current: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogStrategy {
    pub key: &'static str,
    pub name: Message,
    pub params: Vec<CatalogParam>,
}

/// All strategies with their parameters, default ranges and the values of the plan.
pub fn catalog(plan: &Value) -> Vec<CatalogStrategy> {
    all_strategies()
        .into_iter()
        .map(|s| CatalogStrategy {
            key: strategy_key(s),
            name: strategy_name(s),
            params: param_defs(s)
                .into_iter()
                .map(|d| CatalogParam {
                    key: d.key,
                    label: d.name(),
                    unit: d.unit_name(),
                    percent: d.percent,
                    lo: d.lo,
                    hi: d.hi,
                    min: d.min,
                    max: d.max,
                    fixed: d.fixed,
                    current: current(plan, d.key).or_else(|| model_default(d.key)),
                })
                .collect(),
        })
        .collect()
}

mod adjust;
mod metrics;
mod request;
mod search;

pub use adjust::*;
pub use metrics::*;
pub use request::*;
pub use search::*;

#[cfg(test)]
mod tests;
