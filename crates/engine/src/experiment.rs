//! #216: Experiment. A question about a plan as one JSON structure, computed in one call without changing the engine:
//! changes (`set`), the space of variations (`vary`: lists, ranges, groups, coupled values, all with the field paths of
//! #207 including a point in time), metrics of the measurement layer (#214), constraints and an objective, the search
//! (grid or pattern search, in two stages) and the budget. Everything is structured JSON without expressions in text.
//!
//! Flow of [`evaluate`]: check the experiment completely (a list of messages with path, reason and valid values, nothing
//! is computed) → estimate the duration (from about 60 s only with `confirm`) → search on few paths with a margin on the
//! constraints → confirm the best `k` on **independent** paths (other seed) → ranking with both values.
//!
//! The functions of today are special cases: variations = grid without an objective, comparison of strategies = a
//! group of strategies without a search, optimization = pattern search with the objective `score`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::batch::{self, Paths};
use crate::clock::Instant;
use crate::market::DataSet;
use crate::measure::{Aggregate, Measurement, Metric, MetricValue, Op};
use crate::message::{arg, Message};
use crate::model::{Plan, ReturnSource};
use crate::optimize::{self, Objective};
use crate::sim::Simulator;
use crate::{Error, Result};

mod check;
mod evaluate;
mod format;
mod next;
mod result;
mod space;
mod stages;

pub use check::*;
use evaluate::compute_experiment;
pub use format::*;
pub use next::evaluate_as;
pub use next::NEXT_DIMENSIONS;
pub use result::*;
use space::*;
use stages::*;

/// Most variants of a grid.
pub const MAX_VARIANTS: usize = 10_000;

/// From this estimated duration (seconds) the computation starts only with confirmation (`confirm`, `--yes`).
pub const CONFIRM_SECONDS: f64 = 60.0;

/// Least share of the measured time per run that a run without generating its return path takes (#311). The
/// generation is measured on its own and briefly; under load the measurement can come out as large as the whole run,
/// which would put the estimate near 0 s and skip the confirmation. Too small a share only overestimates.
const MIN_REUSE_SHARE: f64 = 0.5;

/// Estimated seconds of `runs` runs of which `generated` generate their return path (#216/AK7), from the measurement
/// of the machine.
fn estimate_seconds(runs: u64, generated: f64, us_per_run: f64, us_generate: f64) -> f64 {
    let us_reuse = (us_per_run - us_generate).max(us_per_run * MIN_REUSE_SHARE);
    (runs as f64 * us_reuse + generated * us_generate) / 1e6
}

/// Most variants listed in the result of an experiment without an objective (the result stays small).
pub const MAX_LISTED: usize = 50;

// ---------------------------------------------------------------------------------------------
// Evaluation of a variant
// ---------------------------------------------------------------------------------------------

/// Raw values of a variant on a set of paths.
struct Values {
    metrics: Vec<MetricValue>,
    optimization: Option<optimize::Metrics>,
    paths: usize,
}

struct Context<'a> {
    exp: &'a Experiment,
    score: Option<Objective>,
    base: Value,
    base_returns: Value,
    base_dir: &'a Path,
    library: Option<&'a Path>,
}

/// Paths and their key for one stage.
struct Stage<'a> {
    paths: Paths<'a>,
    data: Option<&'a DataSet>,
    key: Option<batch::PathKey>,
    start: crate::time::YearMonth,
    months: usize,
    /// Compiled fixed curves of the base (they may depend on milestones and ages).
    fixed: crate::market::FixedCurves,
    n: usize,
    seed_offset: u64,
    /// #326: Side of the test outside the sample.
    split: Option<Split>,
}

impl Context<'_> {
    fn plan(&self, settings: &[(String, Value)]) -> Result<Value> {
        crate::fieldpath::set(&self.base, &assignments(settings))
            .map_err(|e| Error::Invalid(msg!(plan_errors, errors = e)))
    }

    /// Runs the variant `v` on the paths of the stage (its own paths if the variant changes what they depend on).
    fn run(&self, v: &Value, stage: &Stage) -> Result<Values> {
        let read = |v: Value| -> Result<Plan> {
            serde_json::from_value(v).map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))
        };
        let q = read(v.clone())?;
        let sim = Simulator::new(&q)?;
        let same_inputs = serde_json::to_value(&q.returns).ok().as_ref() == Some(&self.base_returns);
        let (own_data, own_side);
        let data = if same_inputs {
            stage.data
        } else {
            own_data = batch::load_series(&q, self.base_dir, self.library)?;
            own_side = stage_data(&q, own_data.as_ref(), stage.split);
            own_side.as_deref()
        };
        let stage_plan = read(optimize::with_paths(v, stage.n, stage.seed_offset))?;
        let mine = stage_source(&stage_plan, &sim, data, stage.split)?;
        let reuse = match (mine.key(), &stage.key) {
            (Some(a), Some(b)) => a == *b,
            (None, None) => {
                same_inputs && sim.start == stage.start && sim.months() == stage.months && sim.fixed == stage.fixed
            }
            _ => false,
        };
        let paths = if reuse { &stage.paths } else { &mine };
        let metrics = if self.exp.metrics.is_empty() {
            vec![]
        } else {
            Measurement::new(&q, &sim, self.exp.metrics.clone())
                .map_err(|e| Error::Invalid(msg!(plan_errors, errors = e)))?
                .run(&sim, paths)?
        };
        let optimization = match &self.score {
            Some(o) => Some(optimize::evaluate(&q, paths, o)?),
            None => None,
        };
        Ok(Values {
            metrics,
            optimization,
            paths: paths.len(),
        })
    }

    fn value(&self, v: &Values, name: &str) -> Option<f64> {
        v.metrics.iter().find(|m| m.name == name).and_then(|m| m.value)
    }

    /// Violation of the constraints; with a margin of `margin` standard errors (search) or without (confirmation).
    fn violation(&self, v: &Values, margin: f64) -> f64 {
        self.exp
            .constraints
            .iter()
            .map(|c| {
                let Some(m) = v.metrics.iter().find(|m| m.name == c.metric) else {
                    return 0.0;
                };
                let Some(x) = m.value else {
                    return 1.0;
                };
                // Standard error: of a probability at the limit (as the optimization), otherwise as measured.
                let probability = matches!(m.metric.aggregate, Aggregate::Probability { .. });
                let se = if probability {
                    let p = c.value.clamp(0.0, 1.0);
                    (p * (1.0 - p) / m.values.max(1) as f64).sqrt()
                } else {
                    m.std_error.unwrap_or(0.0)
                };
                bound_violation(c.op, x, c.value, margin * se, probability)
            })
            .sum()
    }

    /// Objective value (higher is better; without an objective `None`).
    fn objective(&self, v: &Values) -> Option<f64> {
        let o = self.exp.objective.as_ref()?;
        let get = |n: &str| self.value(v, n).unwrap_or(f64::NEG_INFINITY);
        if let Some(m) = &o.maximize {
            Some(get(m))
        } else if let Some(m) = &o.minimize {
            Some(-self.value(v, m).unwrap_or(f64::INFINITY))
        } else if let Some(ws) = &o.weighted {
            Some(ws.iter().map(|w| w.weight * get(&w.metric)).sum())
        } else {
            match (&self.score, &v.optimization) {
                (Some(s), Some(m)) => Some(m.score(s)),
                _ => None,
            }
        }
    }

    /// Fitness in the search: feasible by objective, infeasible below by violation (as the optimization).
    fn fitness(&self, v: &Values) -> f64 {
        let margin = self.exp.budget.margin;
        let mut viol = self.violation(v, margin);
        if let (Some(o), Some(m)) = (&self.score, &v.optimization) {
            let fit = optimize::fit_objective_with(o, v.paths, margin);
            if viol <= 1e-12 {
                return m.fitness(&fit);
            }
            viol += m.violation(&fit);
        }
        if viol > 1e-12 {
            -1e9 * (1.0 + viol)
        } else {
            self.objective(v).unwrap_or(0.0).max(-1e8)
        }
    }

    /// Ranking after the confirmation: feasible by objective, infeasible below by violation (without margin).
    fn rank(&self, v: &Values) -> f64 {
        let mut viol = self.violation(v, 0.0);
        if let (Some(o), Some(m)) = (&self.score, &v.optimization) {
            viol += m.violation(o);
        }
        if viol > 1e-12 {
            -1e9 * (1.0 + viol)
        } else {
            self.objective(v).unwrap_or(0.0).max(-1e8)
        }
    }

    fn evaluation(&self, v: &Values, margin: f64) -> Evaluation {
        let mut viol = self.violation(v, margin);
        if let (Some(o), Some(m)) = (&self.score, &v.optimization) {
            viol += m.violation(&optimize::fit_objective_with(o, v.paths, margin));
        }
        Evaluation {
            objective: self.objective(v).filter(|x| x.is_finite()),
            feasible: viol <= 1e-12,
            figures: v
                .metrics
                .iter()
                .map(|m| Figure {
                    name: m.name.clone(),
                    value: m.value,
                    std_error: m.std_error,
                })
                .collect(),
            optimization: v.optimization,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Evaluate
// ---------------------------------------------------------------------------------------------

/// Ranking, listed variants, variants not listed, evaluations and hints.
type Outcome = (Vec<Ranked>, Vec<Ranked>, usize, usize, Vec<Message>);

/// Violation of `lt`/`gt` when the value equals the bound: small, but above the threshold of 1e-12 below which a
/// variant counts as feasible (#434: with 1e-12 itself the equality counted as met).
const STRICT_VIOLATION: f64 = 1e-9;

/// #434: Violation of one constraint `x op limit` with a margin of `margin` (already in units of the value).
///
/// The margin of a probability stays within 0..1 (as `optimize::fit_objective_with`): it never moves the bound of
/// `le`/`lt` below 0 or of `ge`/`gt` above 1, so a value at the edge of the range that meets the limit stays
/// feasible. `lt`/`gt` are strict against the limit as entered, not against a bound cut off at the edge.
fn bound_violation(op: Op, x: f64, limit: f64, margin: f64, probability: bool) -> f64 {
    let upper = matches!(op, Op::Le | Op::Lt);
    let raw = if upper { limit - margin } else { limit + margin };
    let bound = match (probability, upper) {
        (false, _) => raw,
        (true, true) => raw.max(limit.min(0.0)),
        (true, false) => raw.min(limit.max(1.0)),
    };
    let d = if upper { x - bound } else { bound - x };
    let strict = matches!(op, Op::Lt | Op::Gt) && bound == raw;
    if strict && d == 0.0 {
        STRICT_VIOLATION
    } else {
        d.max(0.0)
    }
}

/// A variant found in the search (#394: named fields instead of a tuple).
struct Found {
    /// Settings of the variant with their values.
    settings: Vec<(String, Value)>,
    /// Values on the paths of the search.
    values: Values,
    fitness: f64,
    /// Index of the branch.
    branch: usize,
}

fn invalid(errors: Vec<Message>) -> EvaluateOut {
    EvaluateOut {
        status: Status::Invalid,
        errors,
        estimate: None,
        result: None,
        next: vec![],
    }
}

fn seed_of(p: &Plan) -> Option<u64> {
    match p.returns.source {
        ReturnSource::Bootstrap => p.returns.bootstrap.as_ref().map(|b| b.seed),
        ReturnSource::Parametric => p.returns.parametric.as_ref().map(|b| b.seed),
        _ => None,
    }
}

/// Expected evaluations of the pattern search of a branch (starting points plus pattern steps).
fn pattern_evals(b: &Branch, samples: usize) -> usize {
    if b.ranges.is_empty() {
        1
    } else {
        samples + 2 + 12 * b.ranges.len()
    }
}

/// #216: Computes an experiment on the plan `plan`. `base_dir`: folder of the plan, `library`: data library.
pub fn evaluate(plan: &Value, experiment: &Value, base_dir: &Path, library: Option<&Path>) -> EvaluateOut {
    evaluate_as(None, plan, experiment, base_dir, library)
}

/// Current number at a field path without a point in time (`None` otherwise: the middle of the range is the start).
fn current(plan: &Value, path: &str) -> Option<f64> {
    if path.contains('@') {
        return None;
    }
    plan.pointer(&format!("/{}", path.replace('.', "/")))
        .and_then(Value::as_f64)
}

#[cfg(test)]
mod tests;
