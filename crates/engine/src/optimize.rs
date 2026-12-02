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

// ---------------------------------------------------------------------------------------------
// Adjust the plan (JSON)
// ---------------------------------------------------------------------------------------------

fn last_value(series: &Value) -> Option<f64> {
    match series {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) => match o.get("rows") {
            Some(Value::Array(rows)) => rows.last().and_then(|r| r["value"].as_f64()),
            _ => o.get("value").and_then(Value::as_f64),
        },
        _ => None,
    }
}

/// Sets the value from retirement; earlier entries remain. A characteristic curve (#218) cannot be cut at a point in
/// time; the value then applies from the start (#248). `month_of` resolves the point in time of an entry (date or
/// milestone, #363); entries from retirement on are dropped. An entry it cannot resolve remains unless it is
/// «retire» or a date from retirement on.
fn set_from_retirement(series: &mut Value, retire: &str, v: f64, month_of: &dyn Fn(&str) -> Option<YearMonth>) {
    let cut: Option<YearMonth> = retire.parse().ok();
    let mut rows: Vec<Value> = match &*series {
        Value::Object(o) => match o.get("rows") {
            Some(Value::Array(rows)) => rows
                .iter()
                .filter(|r| {
                    let Some(f) = r["from"].as_str() else { return true };
                    match (month_of(f), cut) {
                        (Some(m), Some(c)) => m < c,
                        _ if f.len() == 7 && f.as_bytes()[4] == b'-' => f < retire,
                        _ => f != "retire",
                    }
                })
                .cloned()
                .collect(),
            _ => vec![json!({"from": "start", "value": last_value(series).unwrap_or(v)})],
        },
        Value::Number(n) => vec![json!({"from": "start", "value": n})],
        _ => vec![],
    };
    rows.push(json!({"from": retire, "value": v}));
    *series = json!({"mode": "timed", "rows": rows});
}

/// #248: A straight line, a table or a factor (#217) in `wealth.<key>` as steps until retirement, month by month as
/// the simulation reads them, so that the optimized value can follow from retirement on. `None` for the other forms
/// or a plan whose points in time cannot be resolved.
fn course_as_steps(plan: &Value, key: &str, retire: &str) -> Option<Value> {
    let series = &plan["wealth"][key];
    if !matches!(series["mode"].as_str(), Some("linear" | "table" | "factor")) {
        return None;
    }
    let parsed: Plan = serde_json::from_value(plan.clone()).ok()?;
    let course: crate::model::Series = serde_json::from_value(series.clone()).ok()?;
    let r = crate::resolve::Resolver::new(&parsed).ok()?;
    let curve = crate::resolve::Curve::compile(&course, &r).ok()?;
    let start = r.milestone("start").ok()?;
    let end: YearMonth = retire.parse().ok()?;
    let mut last = curve.at(start);
    let mut rows = vec![json!({"from": "start", "value": last})];
    let mut m = start.plus(1);
    while m < end {
        let x = curve.at(m);
        if x != last {
            rows.push(json!({"from": m.iso(), "value": x}));
            last = x;
        }
        m = m.plus(1);
    }
    Some(json!({"mode": "timed", "rows": rows}))
}

fn current(plan: &Value, key: &str) -> Option<f64> {
    match key {
        "stockShare" => last_value(&plan["wealth"]["stockShare"]),
        "reserveMonths" => last_value(&plan["wealth"]["reserveMonths"]),
        "rate" => plan["withdrawal"]["fixedRate"]["rate"].as_f64(),
        "floor" | "ceiling" => plan["withdrawal"][key].as_f64(),
        "initialRate" | "upper" | "lower" | "adjust" => plan["withdrawal"]["guardrails"][key].as_f64(),
        "cashYears" | "bondYears" | "refillThreshold" => plan["withdrawal"]["buckets"][key].as_f64(),
        "horizonAge" | "realReturn" => plan["withdrawal"]["vpw"][key].as_f64(),
        "eRate" => plan["withdrawal"]["endowment"]["rate"].as_f64(),
        "smoothing" => plan["withdrawal"]["endowment"]["smoothing"].as_f64(),
        _ => None,
    }
}

/// Default value of a parameter if the plan does not set anything for the strategy.
fn model_default(key: &str) -> Option<f64> {
    use crate::model::{Buckets, Endowment, FixedRate, Guardrails, Vpw};
    let (b, g, v, e) = (
        Buckets::default(),
        Guardrails::default(),
        Vpw::default(),
        Endowment::default(),
    );
    Some(match key {
        "cashYears" => b.cash_years,
        "bondYears" => b.bond_years,
        "refillThreshold" => b.refill_threshold,
        "initialRate" => g.initial_rate,
        "upper" => g.upper,
        "lower" => g.lower,
        "adjust" => g.adjust,
        "horizonAge" => v.horizon_age,
        "realReturn" => v.real_return,
        "eRate" => e.rate,
        "smoothing" => e.smoothing,
        "rate" => FixedRate::default().rate,
        _ => return None,
    })
}

fn set(plan: &mut Value, key: &str, v: f64, retire: &str) {
    match key {
        "stockShare" | "reserveMonths" => {
            if let Some(steps) = course_as_steps(plan, key, retire) {
                plan["wealth"][key] = steps;
            }
            // #363: Milestone entries are cut by their month like dates.
            let parsed: Option<Plan> = serde_json::from_value(plan.clone()).ok();
            let resolver = parsed.as_ref().and_then(|p| crate::resolve::Resolver::new(p).ok());
            let month_of = |f: &str| {
                let r = resolver.as_ref()?;
                r.resolve(&crate::time::TimeRef(f.to_string())).ok().flatten()
            };
            set_from_retirement(&mut plan["wealth"][key], retire, v, &month_of);
        }
        "rate" => plan["withdrawal"]["fixedRate"] = json!({ "rate": v }),
        "floor" | "ceiling" => plan["withdrawal"][key] = json!(v),
        "initialRate" | "upper" | "lower" | "adjust" => {
            if !plan["withdrawal"]["guardrails"].is_object() {
                plan["withdrawal"]["guardrails"] =
                    json!({"initialRate": 0.05, "upper": 0.2, "lower": 0.2, "adjust": 0.1});
            }
            plan["withdrawal"]["guardrails"][key] = json!(v);
        }
        "cashYears" | "bondYears" | "refillThreshold" => {
            if !plan["withdrawal"]["buckets"].is_object() {
                plan["withdrawal"]["buckets"] = json!({"cashYears": 2.0, "bondYears": 6.0, "refillThreshold": 0.0});
            }
            plan["withdrawal"]["buckets"][key] = json!(v);
        }
        "horizonAge" | "realReturn" => {
            if !plan["withdrawal"]["vpw"].is_object() {
                plan["withdrawal"]["vpw"] = json!({"horizonAge": 100.0, "realReturn": 0.02});
            }
            plan["withdrawal"]["vpw"][key] = json!(v);
        }
        "eRate" | "smoothing" => {
            if !plan["withdrawal"]["endowment"].is_object() {
                plan["withdrawal"]["endowment"] = json!({"rate": 0.04, "smoothing": 0.3});
            }
            let k = if key == "eRate" { "rate" } else { key };
            plan["withdrawal"]["endowment"][k] = json!(v);
        }
        _ => {}
    }
}

/// Plan with strategy and parameters.
pub fn with_params(base: &Value, strategy: OptStrategy, defs: &[ParamDef], x: &[f64], retire: YearMonth) -> Value {
    let mut v = base.clone();
    let combined = strategy == OptStrategy::ThreeBucketsGuardrails;
    v["withdrawal"]["strategy"] = json!(if combined {
        "three_buckets"
    } else {
        strategy_key(strategy)
    });
    // #6: The buckets' spending rule follows the strategy, not the plan.
    if v["withdrawal"]["buckets"].is_object() || combined {
        if !v["withdrawal"]["buckets"].is_object() {
            v["withdrawal"]["buckets"] = json!({"cashYears": 2.0, "bondYears": 6.0, "refillThreshold": 0.0});
        }
        v["withdrawal"]["buckets"]["spending"] = json!(if combined { "guardrails" } else { "planned" });
    }
    v["scenarios"]["sweeps"] = json!([]);
    let r = retire.iso();
    for (d, x) in defs.iter().zip(x) {
        set(&mut v, d.key, *x, &r);
    }
    v
}

// ---------------------------------------------------------------------------------------------
// Metrics
// ---------------------------------------------------------------------------------------------

/// #214: The metrics of the optimization, composed of the building blocks of the measurement layer (in the order of
/// [`evaluate`]): ruin, median and 10 % percentile of real annual consumption from retirement, fluctuation, withdrawal
/// rate, emergency sales, planned spending, end wealth at [`END_PERCENTS`], months at the floor.
pub fn evaluate_metrics(o: &Objective) -> Vec<Metric> {
    use crate::measure::{Aggregate as A, Quantity as Q, Reduce as R};
    let from_retirement = Window {
        from: Some("retirement".into()),
        ..Window::default()
    };
    let consumption = || {
        Metric::new(Q::Consumption, R::AnnualSums, A::Mean)
            .real()
            .window(from_retirement.clone())
    };
    let quantile = |m: Metric, q: f64| Metric {
        aggregate: A::Quantile { q },
        ..m
    };
    let probability = A::Probability { condition: None };
    let mut out = vec![
        Metric::new(Q::Depleted, R::Any, probability).window(Window {
            to_age: o.ruin_age,
            ..Window::default()
        }),
        quantile(consumption(), 0.5),
        quantile(consumption(), 0.1),
        Metric::new(Q::Consumption, R::Volatility, A::Mean)
            .real()
            .window(from_retirement.clone()),
        Metric::new(Q::Withdrawal, R::ShareOfStartLiquid, A::Quantile { q: 0.5 }).window(Window {
            years: Some(1),
            ..from_retirement.clone()
        }),
        Metric::new(Q::EmergencySales, R::AtEnd, probability),
        Metric::new(Q::PlannedConsumption, R::AnnualSums, A::Quantile { q: 0.5 })
            .real()
            .window(from_retirement.clone()),
    ];
    out.extend(END_PERCENTS.map(|p| {
        Metric::new(
            Q::Total,
            R::AtEnd,
            A::Quantile {
                q: f64::from(p) / 100.0,
            },
        )
    }));
    out.push(Metric::new(Q::AtFloor, R::Share, A::Mean).window(from_retirement));
    out
}

/// Runs a plan with all paths and summarizes (#214: collected during the simulation, without monthly records).
pub fn evaluate(plan: &Plan, paths: &Paths, o: &Objective) -> Result<Metrics> {
    let sim = Simulator::new(plan)?;
    sim.retire_at()
        .ok_or_else(|| Error::Invalid(msg!(optimize_no_retirement)))?;
    let measurement = Measurement::allowing_empty(plan, &sim, evaluate_metrics(o))?;
    let v: Vec<f64> = measurement
        .run(&sim, paths)?
        .iter()
        .map(|m| m.value.unwrap_or(0.0))
        .collect();
    Ok(Metrics {
        runs: paths.len(),
        ruin: v[0],
        median: v[1],
        p10: v[2],
        volatility: v[3],
        draw_rate: v[4],
        emergency_share: v[5],
        planned: v[6],
        end_total: [v[7], v[8], v[9], v[10], v[11]],
        floor_share: sim.has_floor().then_some(v[12]),
    })
}

// ---------------------------------------------------------------------------------------------
// Search
// ---------------------------------------------------------------------------------------------

pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> f64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Result of optimizing one strategy.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    /// #177: Name of the strategy (message with code).
    pub strategy: Message,
    /// Parameters (key, display name, value, as percent).
    pub params: Vec<(String, Message, f64, bool)>,
    /// Fixed parameters with their value from the plan (same form as `params`).
    pub fixed: Vec<(String, Message, f64, bool)>,
    /// Metrics on the optimization paths.
    pub fitted: Metrics,
    /// Metrics on independent paths.
    pub validated: Metrics,
    pub feasible: bool,
    pub evaluations: usize,
    /// Strategy and investment parameters of the plan (`withdrawal`, `wealth.stockShare`, `wealth.reserveMonths`),
    /// to be taken over into the plan; `neverSell: true` if computed with «Immobilien nie verkaufen» (#197).
    pub patch: Value,
    /// #197: Computed with the switch «Immobilien nie verkaufen» on (property setting «never sell» or «both»).
    pub never_sell: bool,
}

pub struct Settings {
    /// Random starting points.
    pub samples: usize,
    pub seed: u64,
}

fn parse_plan(v: &Value) -> Result<Plan> {
    serde_json::from_value(v.clone()).map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))
}

/// Paths of the optimization: `fit` for the search, `check` for the independent check.
pub struct PathSets<'a, 'p> {
    pub fit: &'a Paths<'p>,
    pub check: &'a Paths<'p>,
}

/// Targets of the search on `n` paths. Otherwise the search exhausts the ruin limit to the full and exceeds it on
/// new paths (random error of the estimate): safety margin of 1.5 standard errors.
fn fit_objective(o: &Objective, n: usize) -> Objective {
    fit_objective_with(o, n, 1.5)
}

/// #216: [`fit_objective`] with a margin of `margin` standard errors (the experiment sets it in its budget).
pub(crate) fn fit_objective_with(o: &Objective, n: usize, margin: f64) -> Objective {
    let n = n.max(1) as f64;
    let margin = margin * (o.max_ruin * (1.0 - o.max_ruin) / n).sqrt();
    Objective {
        max_ruin: (o.max_ruin - margin).max(0.0),
        ..o.clone()
    }
}

/// Starting points of the search: values of the plan (where present), middle of the range, random.
/// The value of the plan only counts if it lies within the chosen range (otherwise the middle).
fn start_points(base: &Value, defs: &[ParamDef], st: &Settings) -> Vec<Vec<f64>> {
    let mid = |d: &ParamDef| (d.lo + d.hi) / 2.0;
    let mut starts: Vec<Vec<f64>> = vec![defs
        .iter()
        .map(|d| {
            current(base, d.key)
                .filter(|v| (d.lo..=d.hi).contains(v))
                .unwrap_or(mid(d))
        })
        .collect()];
    // Without varied parameters only the plan itself is left to check.
    if defs.is_empty() {
        return starts;
    }
    starts.push(defs.iter().map(mid).collect());
    let mut rng = Rng(st.seed ^ START_SALT);
    for _ in 0..st.samples {
        starts.push(defs.iter().map(|d| d.lo + (d.hi - d.lo) * rng.next()).collect());
    }
    starts
}

/// Searches the maximum of `eval` within the limits `bounds` (lower, upper per parameter): the best starting point is
/// the initial value, followed by a pattern search (± step per axis, halve the step on failure).
/// Result: parameters, extra value of `eval` and fitness of the best point.
pub(crate) fn search<T>(
    starts: Vec<Vec<f64>>,
    bounds: &[(f64, f64)],
    mut eval: impl FnMut(&[f64]) -> Result<(T, f64)>,
) -> Result<(Vec<f64>, T, f64)> {
    let clamp = |x: &mut Vec<f64>| {
        for (v, &(lo, hi)) in x.iter_mut().zip(bounds) {
            *v = v.clamp(lo, hi);
        }
    };

    let mut best: Option<(Vec<f64>, T, f64)> = None;
    for mut x in starts {
        clamp(&mut x);
        let (m, f) = eval(&x)?;
        if best.as_ref().is_none_or(|b| f > b.2) {
            best = Some((x, m, f));
        }
    }
    let (mut bx, mut bm, mut bf) = best.expect("mindestens ein Startpunkt");

    let mut step = 0.2;
    while step > 0.01 {
        let mut improved = false;
        for (i, &(lo, hi)) in bounds.iter().enumerate() {
            for dir in [1.0, -1.0] {
                let mut x = bx.clone();
                x[i] += dir * step * (hi - lo);
                clamp(&mut x);
                if x[i] == bx[i] {
                    continue;
                }
                let (m, f) = eval(&x)?;
                if f > bf {
                    (bx, bm, bf) = (x, m, f);
                    improved = true;
                    break;
                }
            }
        }
        if !improved {
            step /= 2.0;
        }
    }
    Ok((bx, bm, bf))
}

/// Optimizes a strategy with the paths `paths`.
pub fn optimize_strategy(
    base: &Value,
    strategy: OptStrategy,
    retire: YearMonth,
    paths: PathSets<'_, '_>,
    o: &Objective,
    st: &Settings,
    ranges: &Ranges,
) -> Result<Outcome> {
    let PathSets { fit, check } = paths;
    let (defs, fixed_defs) = split_defs(strategy, ranges)?;
    let fit_obj = fit_objective(o, fit.len());
    let o_fit = &fit_obj;
    let mut evals = 0usize;
    let eval = |x: &[f64]| -> Result<(Metrics, f64)> {
        evals += 1;
        let plan = parse_plan(&with_params(base, strategy, &defs, x, retire))?;
        let m = evaluate(&plan, fit, o_fit)?;
        let f = m.fitness(o_fit);
        Ok((m, f))
    };
    let bounds: Vec<(f64, f64)> = defs.iter().map(|d| (d.lo, d.hi)).collect();
    let (bx, bm, _) = search(start_points(base, &defs, st), &bounds, eval)?;

    let best_plan = with_params(base, strategy, &defs, &bx, retire);
    let validated = evaluate(&parse_plan(&best_plan)?, check, o)?;
    Ok(Outcome {
        patch: json!({
            "withdrawal": best_plan["withdrawal"],
            "wealth": { "stockShare": best_plan["wealth"]["stockShare"], "reserveMonths": best_plan["wealth"]["reserveMonths"] },
        }),
        strategy: strategy_name(strategy),
        params: defs
            .iter()
            .zip(&bx)
            .map(|(d, v)| (d.key.to_string(), d.shown(), *v, d.percent))
            .collect(),
        fixed: fixed_defs
            .iter()
            .filter_map(|d| {
                let v = current(&best_plan, d.key).or_else(|| model_default(d.key))?;
                Some((d.key.to_string(), d.shown(), v, d.percent))
            })
            .collect(),
        fitted: bm,
        validated,
        feasible: validated.feasible(o),
        evaluations: evals,
        never_sell: false,
    })
}

/// #197: A strategy with the parameter values of the plan (default values where the plan has none), without search,
/// on the paths `paths`. All parameters are listed as fixed.
pub fn compare_strategy(
    base: &Value,
    strategy: OptStrategy,
    retire: YearMonth,
    paths: &Paths<'_>,
    o: &Objective,
) -> Result<Outcome> {
    let plan = with_params(base, strategy, &[], &[], retire);
    let m = evaluate(&parse_plan(&plan)?, paths, o)?;
    Ok(Outcome {
        patch: json!({
            "withdrawal": plan["withdrawal"],
            "wealth": { "stockShare": plan["wealth"]["stockShare"], "reserveMonths": plan["wealth"]["reserveMonths"] },
        }),
        strategy: strategy_name(strategy),
        params: vec![],
        fixed: param_defs(strategy)
            .iter()
            .filter_map(|d| {
                let v = current(&plan, d.key).or_else(|| model_default(d.key))?;
                Some((d.key.to_string(), d.shown(), v, d.percent))
            })
            .collect(),
        fitted: m,
        validated: m,
        feasible: m.feasible(o),
        evaluations: 1,
        never_sell: false,
    })
}

// ---------------------------------------------------------------------------------------------
// Request from the CLI and the user interface
// ---------------------------------------------------------------------------------------------

fn d_ruin() -> f64 {
    0.05
}
fn d_weight() -> f64 {
    0.5
}
fn d_one() -> f64 {
    1.0
}
fn d_fit() -> usize {
    5000
}
fn d_check() -> usize {
    10_000
}
fn d_samples() -> usize {
    30
}
fn d_seed() -> u64 {
    1
}

/// Settings of an optimization (JSON of the user interface; shares as numbers, 0.05 = 5 %).
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Request {
    /// Keys of the strategies (`guardrails`, `vpw` …); empty = all.
    pub strategies: Vec<String>,
    pub max_ruin: f64,
    /// Goal of the optimization (default: consumption).
    pub goal: Goal,
    /// Goal «Kein Notverkauf von Immobilien»: minimum share of the planned spending for the median consumption.
    pub min_consumption: f64,
    pub ruin_age: Option<f64>,
    pub weight_median: f64,
    pub vol_weight: f64,
    pub max_vol: Option<f64>,
    pub paths: usize,
    pub check_paths: usize,
    pub samples: usize,
    pub seed: u64,
    /// Ranges and fixed parameters per strategy (see [`split_defs`]).
    pub ranges: Ranges,
    /// #197: Compare the strategies with the parameter values of the plan, without search, on the plan's own paths
    /// (as `run`); `paths`, `check_paths`, `samples` and `ranges` do not apply.
    pub compare: bool,
    /// #197: Property setting of the runs (as planned, never sell, both). Without a property only «as planned».
    pub property: PropertyMode,
    /// Id of the computation for progress and cancellation (chosen by the user interface; otherwise the engine assigns one).
    pub job_id: Option<crate::progress::JobId>,
}

impl Default for Request {
    fn default() -> Self {
        Request {
            strategies: vec![],
            max_ruin: d_ruin(),
            goal: Goal::Consumption,
            min_consumption: 0.9,
            ruin_age: None,
            weight_median: d_weight(),
            vol_weight: d_one(),
            max_vol: None,
            paths: d_fit(),
            check_paths: d_check(),
            samples: d_samples(),
            seed: d_seed(),
            ranges: Ranges::new(),
            compare: false,
            property: PropertyMode::Planned,
            job_id: None,
        }
    }
}

impl From<&crate::model::OptimizerSettings> for Request {
    fn from(s: &crate::model::OptimizerSettings) -> Self {
        Request {
            strategies: s.strategies.clone(),
            max_ruin: s.max_ruin,
            goal: s.goal,
            min_consumption: s.min_consumption,
            ruin_age: s.ruin_age,
            weight_median: s.weight_median,
            vol_weight: s.vol_weight,
            max_vol: s.max_vol,
            paths: s.paths,
            check_paths: s.check_paths,
            samples: s.samples,
            seed: d_seed(),
            ranges: s.ranges.clone(),
            compare: false,
            property: s.property,
            job_id: None,
        }
    }
}

impl Request {
    pub fn objective(&self) -> Objective {
        Objective {
            max_ruin: self.max_ruin,
            goal: self.goal,
            min_consumption: self.min_consumption,
            ruin_age: self.ruin_age,
            weight_median: self.weight_median,
            vol_weight: self.vol_weight,
            max_vol: self.max_vol,
        }
    }

    pub fn strategy_list(&self) -> Result<Vec<OptStrategy>> {
        if self.strategies.is_empty() || self.strategies.iter().any(|k| k == "all") {
            return Ok(all_strategies().to_vec());
        }
        self.strategies
            .iter()
            .map(|k| {
                all_strategies()
                    .into_iter()
                    .find(|s| strategy_key(*s) == k.trim())
                    .ok_or_else(|| Error::Invalid(msg!(optimize_strategy_unknown, strategy = k)))
            })
            .collect::<Result<Vec<_>>>()
            .map(|mut list| {
                // #221: a strategy listed twice is optimized once
                let mut seen = vec![];
                list.retain(|s| {
                    let new = !seen.contains(s);
                    seen.push(*s);
                    new
                });
                list
            })
    }
}

/// The plan as it is, on the check paths.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub strategy: Message,
    pub metrics: Metrics,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub goal: Goal,
    /// #197: Comparison without search (see [`Request::compare`]).
    pub compare: bool,
    /// #197: Property setting actually used (always «planned» without a property).
    pub property: PropertyMode,
    pub min_consumption: f64,
    pub retire: String,
    pub fit_paths: usize,
    pub check_paths: usize,
    pub source: String,
    pub reference: Reference,
    /// Best first: feasible ones by objective, infeasible ones by smallest violation.
    pub outcomes: Vec<Outcome>,
    pub elapsed_ms: f64,
}

/// #216: Salt of the random starting points (the experiment draws them the same way).
pub(crate) const START_SALT: u64 = 0xA5A5_5A5A;

/// Offset of the seed of the independent check paths against the search paths.
pub(crate) const CHECK_SEED_OFFSET: u64 = 7919;

pub(crate) fn with_paths(base: &Value, n: usize, seed_offset: u64) -> Value {
    let mut v = base.clone();
    for key in ["bootstrap", "parametric"] {
        if v["returns"][key].is_object() {
            v["returns"][key]["paths"] = json!(n);
            let seed = v["returns"][key]["seed"].as_u64().unwrap_or(42);
            v["returns"][key]["seed"] = json!(seed + seed_offset);
        }
    }
    v
}

/// Typical number of evaluations of the pattern search (only for the progress display).
fn search_evals(s: OptStrategy) -> u64 {
    match strategy_key(s) {
        "standard" => 22,
        "fixed_rate" => 14,
        "three_buckets" => 46,
        "endowment" => 40,
        "vpw" => 74,
        "three_buckets_guardrails" => 110,
        _ => 90,
    }
}

/// #221: Most runs of one optimization (search and check, as counted by the progress). The defaults of the user interface
/// (6 strategies, 5'000 search paths, 30 starting points, 10'000 check paths) need about 1.7 million; more than
/// [`MAX_RUNS`] would compute for hours.
pub const MAX_RUNS: u64 = 20_000_000;

/// Estimated number of runs for the progress display: per strategy starting points plus pattern search
/// (empirical values, proportional to the varied parameters) on the search paths, plus the check paths for every strategy
/// and for the plan itself.
fn progress_total(req: &Request, strategies: &[OptStrategy], variants: usize) -> Result<u64> {
    let mut search: u64 = 0;
    for s in strategies {
        let (varied, _) = split_defs(*s, &req.ranges)?;
        let usual = param_defs(*s).iter().filter(|d| !d.fixed).count().max(1) as u64;
        search = search.saturating_add(if varied.is_empty() {
            1
        } else {
            (req.samples as u64).saturating_add(2 + search_evals(*s) * varied.len() as u64 / usual)
        });
    }
    let variants = variants as u64;
    // #221: saturating, so that absurd numbers of paths or starting points end in the limit [`MAX_RUNS`], not in an overflow
    Ok(variants
        .saturating_mul(search)
        .saturating_mul(req.paths as u64)
        .saturating_add((variants * strategies.len() as u64 + 1).saturating_mul(req.check_paths as u64)))
}

/// The plan has a property of its own (not only rented ones).
fn has_property(base: &Value) -> bool {
    base["realestate"]["properties"]
        .as_array()
        .is_some_and(|p| p.iter().any(|x| x["status"] != "rent"))
}

/// #197: Runs per strategy: `false` = as planned, `true` = with «Immobilien nie verkaufen».
fn variants(mode: PropertyMode) -> &'static [bool] {
    match mode {
        PropertyMode::Planned => &[false],
        PropertyMode::NeverSell => &[true],
        PropertyMode::Both => &[false, true],
    }
}

/// The plan with the switch «Immobilien nie verkaufen» on (#196).
fn never_selling(base: &Value) -> Value {
    let mut v = base.clone();
    if !v["realestate"].is_object() {
        v["realestate"] = json!({});
    }
    v["realestate"]["neverSell"] = json!(true);
    v
}

/// Ranking of the results: feasible ones by objective on the check paths, infeasible ones below by smallest violation.
fn rank(o: &Outcome, obj: &Objective) -> f64 {
    if o.feasible {
        o.validated.score(obj)
    } else {
        -1e9 * (1.0 + o.validated.violation(obj))
    }
}

/// Searches the best parameters for the chosen strategies. `base_dir`: folder of the project file,
/// `library`: data library.
pub fn run_request(
    base: &Value,
    base_dir: &std::path::Path,
    library: Option<&std::path::Path>,
    req: &Request,
) -> Result<Report> {
    run_request_within(base, base_dir, library, req, crate::batch::PATH_CACHE_BYTES)
}

/// [`run_request`] with at most `budget` bytes for paths kept in memory (#215).
fn run_request_within(
    base: &Value,
    base_dir: &std::path::Path,
    library: Option<&std::path::Path>,
    req: &Request,
    mut budget: usize,
) -> Result<Report> {
    let t0 = std::time::Instant::now();
    let obj = req.objective();
    let has_property = has_property(base);
    check_request(req, &obj, has_property)?;
    let strategies = req.strategy_list()?;
    // #197: Without a property of its own, «never sell» changes nothing: only «as planned».
    let property = if has_property {
        req.property
    } else {
        PropertyMode::Planned
    };
    let variants = variants(property);
    let total = checked_total(req, &strategies, variants.len())?;
    let _job = crate::progress::start_as(req.job_id, total);
    let plan = parse_plan(base)?;
    let sim = Simulator::new(&plan)?;
    let retire = sim
        .retire_at()
        .ok_or_else(|| Error::Invalid(msg!(optimize_no_pk_payout)))?;
    if !req.compare {
        check_path_memory(req, &plan, &sim)?;
    }
    let data = crate::batch::load_series(&plan, base_dir, library)?;
    let bases: Vec<(bool, Value)> = variants
        .iter()
        .map(|&never| (never, if never { never_selling(base) } else { base.clone() }))
        .collect();
    let run = StrategyRun {
        strategies: &strategies,
        bases: &bases,
        retire,
        obj: &obj,
        plan: &plan,
        sim: &sim,
        data: data.as_ref(),
    };
    let (mut outcomes, reference, fit_paths, check_paths) = if req.compare {
        run.compare(&mut budget)?
    } else {
        run.optimize(base, req, &mut budget)?
    };
    for o in outcomes.iter_mut().filter(|o| o.never_sell) {
        o.patch["neverSell"] = json!(true);
    }
    outcomes.sort_by(|a, b| rank(b, &obj).total_cmp(&rank(a, &obj)));
    Ok(Report {
        goal: req.goal,
        compare: req.compare,
        property,
        min_consumption: req.min_consumption,
        retire: retire.iso(),
        fit_paths,
        check_paths,
        source: format!("{:?}", plan.returns.source).to_lowercase(),
        reference,
        outcomes,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
    })
}

/// Runs of the request for the progress (0 when comparing), at most [`MAX_RUNS`].
fn checked_total(req: &Request, strategies: &[OptStrategy], variants: usize) -> Result<u64> {
    let total = if req.compare {
        0
    } else {
        progress_total(req, strategies, variants)?
    };
    if total > MAX_RUNS {
        return Err(Error::Invalid(msg!(
            optimize_too_many_runs,
            runs = total.min(i64::MAX as u64),
            max = MAX_RUNS
        )));
    }
    Ok(total)
}

/// Checks the limits of the request: ruin limit, number of paths and the goal «keep the property».
fn check_request(req: &Request, obj: &Objective, has_property: bool) -> Result<()> {
    if !(0.0..=1.0).contains(&obj.max_ruin) {
        return Err(Error::Invalid(msg!(optimize_ruin_range)));
    }
    if req.paths == 0 || req.check_paths == 0 {
        return Err(Error::Invalid(msg!(optimize_paths_positive)));
    }
    if req.goal == Goal::KeepProperty {
        if !has_property {
            return Err(Error::Invalid(msg!(optimize_keep_property_without_property)));
        }
        if !(0.0..=2.0).contains(&req.min_consumption) {
            return Err(Error::Invalid(msg!(optimize_min_consumption_range)));
        }
    }
    Ok(())
}

/// #221: Monte Carlo search and check paths within the memory limit of the plan's own paths (#139).
fn check_path_memory(req: &Request, plan: &Plan, sim: &Simulator) -> Result<()> {
    if !matches!(
        plan.returns.source,
        crate::model::ReturnSource::Bootstrap | crate::model::ReturnSource::Parametric
    ) {
        return Ok(());
    }
    let months = sim.months().max(1) as u64;
    let max_paths = crate::validate::MAX_PATH_MONTHS / months;
    if let Some(&n) = [req.paths, req.check_paths].iter().find(|&&n| n as u64 > max_paths) {
        return Err(Error::Invalid(msg!(
            paths_memory,
            paths = (n as u64).min(i64::MAX as u64),
            months = months,
            max = max_paths
        )));
    }
    Ok(())
}

/// Outcomes, reference and the numbers of search and check paths.
type StrategyOutcomes = (Vec<Outcome>, Reference, usize, usize);

/// The strategies on every base (as planned, never selling) of one request.
struct StrategyRun<'a> {
    strategies: &'a [OptStrategy],
    bases: &'a [(bool, Value)],
    retire: YearMonth,
    obj: &'a Objective,
    plan: &'a Plan,
    sim: &'a Simulator,
    data: Option<&'a crate::market::DataSet>,
}

impl StrategyRun<'_> {
    /// Reference of the plan's own strategy on the paths `paths`.
    fn reference(&self, paths: &Paths) -> Result<Reference> {
        Ok(Reference {
            strategy: strategy_name(OptStrategy::of(&self.plan.withdrawal)),
            metrics: evaluate(self.plan, paths, self.obj)?,
        })
    }

    /// #197: Compares the strategies on the plan's own paths, as in `run`; #215: generated once for all strategies.
    fn compare(&self, budget: &mut usize) -> Result<StrategyOutcomes> {
        use crate::batch;
        let paths = batch::prepare(batch::path_source(self.plan, self.sim, self.data)?, budget);
        crate::progress::set_total(((self.bases.len() * self.strategies.len() + 1) * paths.len()) as u64);
        let reference = self.reference(&paths)?;
        let mut outcomes = Vec::new();
        for &s in self.strategies {
            for (never, b) in self.bases {
                let mut o = compare_strategy(b, s, self.retire, &paths, self.obj)?;
                o.never_sell = *never;
                outcomes.push(o);
            }
        }
        Ok((outcomes, reference, paths.len(), paths.len()))
    }

    /// Optimizes the strategies on the search paths and checks them on independent paths.
    fn optimize(&self, base: &Value, req: &Request, budget: &mut usize) -> Result<StrategyOutcomes> {
        use crate::batch;
        let p_fit = parse_plan(&with_paths(base, req.paths, 0))?;
        let p_check = parse_plan(&with_paths(base, req.check_paths, CHECK_SEED_OFFSET))?;
        // Create the search and check paths once, so that not every candidate recomputes them (#215: within the
        // memory limit, the search paths first).
        let fit = batch::prepare(batch::path_source(&p_fit, self.sim, self.data)?, budget);
        let check = batch::prepare(batch::path_source(&p_check, self.sim, self.data)?, budget);
        let reference = self.reference(&check)?;
        let settings = Settings {
            samples: req.samples,
            seed: req.seed,
        };
        let mut outcomes = Vec::new();
        for &s in self.strategies {
            for (never, b) in self.bases {
                let paths = PathSets {
                    fit: &fit,
                    check: &check,
                };
                let mut o = optimize_strategy(b, s, self.retire, paths, self.obj, &settings, &req.ranges)?;
                o.never_sell = *never;
                outcomes.push(o);
            }
        }
        Ok((outcomes, reference, fit.len(), check.len()))
    }
}

#[cfg(test)]
mod tests;
