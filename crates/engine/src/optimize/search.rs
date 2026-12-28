//! Search: random start points followed by pattern search on the fit paths, check on independent paths, and the
//! comparison of a strategy with its current parameters (#400: module of `optimize`).

use super::*;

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

pub(super) fn parse_plan(v: &Value) -> Result<Plan> {
    serde_json::from_value(v.clone()).map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))
}

/// Paths of the optimization: `fit` for the search, `check` for the independent check.
pub struct PathSets<'a, 'p> {
    pub fit: &'a Paths<'p>,
    pub check: &'a Paths<'p>,
}

/// Targets of the search on `n` paths. Otherwise the search exhausts the ruin limit to the full and exceeds it on
/// new paths (random error of the estimate): safety margin of 1.5 standard errors.
pub(super) fn fit_objective(o: &Objective, n: usize) -> Objective {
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
pub(super) fn start_points(base: &Value, defs: &[ParamDef], st: &Settings) -> Vec<Vec<f64>> {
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

/// Result of one search, without what follows from the plan and the request (#497: this is what a part passes on).
pub(crate) struct Found {
    /// Best values of the varied parameters.
    x: Vec<f64>,
    fitted: Metrics,
    pub(super) validated: Metrics,
    evaluations: usize,
}

crate::parts::wire::fields!(Found {
    x,
    fitted,
    validated,
    evaluations
});

impl Found {
    /// One evaluation without a search.
    pub(super) fn single(m: Metrics) -> Self {
        Found {
            x: vec![],
            fitted: m,
            validated: m,
            evaluations: 1,
        }
    }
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
    let defs = split_defs(strategy, ranges)?;
    let found = find(base, strategy, retire, &paths, o, st, &defs.0)?;
    outcome(base, strategy, retire, o, &defs, found)
}

/// The search of [`optimize_strategy`] over the varied parameters `defs`.
pub(super) fn find(
    base: &Value,
    strategy: OptStrategy,
    retire: YearMonth,
    paths: &PathSets<'_, '_>,
    o: &Objective,
    st: &Settings,
    defs: &[ParamDef],
) -> Result<Found> {
    let PathSets { fit, check } = paths;
    let fit_obj = fit_objective(o, fit.len());
    let o_fit = &fit_obj;
    let mut evals = 0usize;
    let eval = |x: &[f64]| -> Result<(Metrics, f64)> {
        evals += 1;
        let plan = parse_plan(&with_params(base, strategy, defs, x, retire))?;
        let m = evaluate(&plan, fit, o_fit)?;
        let f = m.fitness(o_fit);
        Ok((m, f))
    };
    let bounds: Vec<(f64, f64)> = defs.iter().map(|d| (d.lo, d.hi)).collect();
    let (x, fitted, _) = search(start_points(base, defs, st), &bounds, eval)?;
    let best_plan = with_params(base, strategy, defs, &x, retire);
    let validated = evaluate(&parse_plan(&best_plan)?, check, o)?;
    Ok(Found {
        x,
        fitted,
        validated,
        evaluations: evals,
    })
}

/// The result of a search with names, fixed parameters and the values for the plan. `defs`: varied and fixed parameters.
pub(super) fn outcome(
    base: &Value,
    strategy: OptStrategy,
    retire: YearMonth,
    o: &Objective,
    (defs, fixed_defs): &(Vec<ParamDef>, Vec<ParamDef>),
    found: Found,
) -> Result<Outcome> {
    if found.x.len() != defs.len() {
        return Err(Error::Invalid(msg!(raw_error, detail = "wrong number of parameters")));
    }
    let plan = with_params(base, strategy, defs, &found.x, retire);
    Ok(Outcome {
        patch: json!({
            "withdrawal": plan["withdrawal"],
            "wealth": { "stockShare": plan["wealth"]["stockShare"], "reserveMonths": plan["wealth"]["reserveMonths"] },
        }),
        strategy: strategy_name(strategy),
        params: defs
            .iter()
            .zip(&found.x)
            .map(|(d, v)| (d.key.to_string(), d.shown(), *v, d.percent))
            .collect(),
        fixed: fixed_defs
            .iter()
            .filter_map(|d| {
                let v = current(&plan, d.key).or_else(|| model_default(d.key))?;
                Some((d.key.to_string(), d.shown(), v, d.percent))
            })
            .collect(),
        fitted: found.fitted,
        validated: found.validated,
        feasible: found.validated.feasible(o),
        evaluations: found.evaluations,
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
    let found = measure_as_planned(base, strategy, retire, paths, o)?;
    outcome(base, strategy, retire, o, &(vec![], param_defs(strategy)), found)
}

/// The evaluation of [`compare_strategy`].
pub(super) fn measure_as_planned(
    base: &Value,
    strategy: OptStrategy,
    retire: YearMonth,
    paths: &Paths<'_>,
    o: &Objective,
) -> Result<Found> {
    let plan = with_params(base, strategy, &[], &[], retire);
    evaluate(&parse_plan(&plan)?, paths, o).map(Found::single)
}
