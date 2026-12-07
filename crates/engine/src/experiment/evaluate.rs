//! #216: Computing an experiment: checking it and its variants, estimating the effort, the search (stage 1) and the
//! confirmation of the best variants on independent paths (stage 2).

use super::*;

/// Settings with their value as the result lists them.
type Settings = Vec<(String, Value)>;

/// A confirmed variant (#394: named fields instead of a tuple).
struct Confirmed {
    /// Rank value on the paths of the confirmation.
    rank: f64,
    settings: Settings,
    /// Values on the paths of the search.
    search: Values,
    /// Values on the paths of the confirmation.
    confirm: Values,
    /// Index of the branch.
    branch: usize,
}

/// Result of stage 1: the best variant of every branch, the number of evaluations and the hints.
struct SearchResult {
    found: Vec<Found>,
    evaluations: usize,
    hints: Vec<Message>,
}

/// Like [`evaluate`], as a computation with the id `job` (progress and cancellation).
pub fn evaluate_as(
    job: Option<crate::progress::JobId>,
    plan: &Value,
    experiment: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> EvaluateOut {
    let t0 = Instant::now();
    let exp = match parse(experiment) {
        Ok(e) => e,
        Err(e) => return invalid(e),
    };
    let (base, p, sim) = match prepare(plan, &exp) {
        Ok(x) => x,
        Err(e) => return invalid(e),
    };
    let branches = expand(&exp.vary, exp.search.method == Method::Grid);
    // Every variant of the grid (pattern search: the corners of every branch) must give a valid plan.
    let ctx = Context {
        exp: &exp,
        score: exp
            .objective
            .as_ref()
            .and_then(|o| o.score.as_ref())
            .map(Score::objective),
        base_returns: serde_json::to_value(&p.returns).unwrap_or(Value::Null),
        base,
        base_dir,
        library,
    };
    if let Err(e) = check_variants(&ctx, &branches) {
        return invalid(e);
    }
    // Paths of both stages.
    let data = match batch::load_series(&p, base_dir, library) {
        Ok(d) => d,
        Err(e) => return invalid(vec![e.message()]),
    };
    let sources = match sources(&ctx, &p, &sim, data.as_ref()) {
        Ok(s) => s,
        Err(e) => return invalid(e),
    };
    let run = Run {
        ctx: &ctx,
        branches: &branches,
        plan: &p,
        sim: &sim,
        data: data.as_ref(),
    };
    run.compute(job, sources, t0)
}

/// The plan without its own variations, with the changes of the experiment, the plan read and its simulator; the
/// errors of the experiment otherwise.
fn prepare(plan: &Value, exp: &Experiment) -> std::result::Result<(Value, Plan, Simulator), Vec<Message>> {
    let mut base = plan.clone();
    if let Some(s) = base.get_mut("scenarios").and_then(Value::as_object_mut) {
        s.remove("select");
        s.insert("sweeps".into(), json!([]));
    }
    if let Err(e) = crate::api::parse(&base) {
        return Err(vec![e.message]);
    }
    let base =
        crate::fieldpath::set(&base, &assignments(&exp.set.clone().into_iter().collect::<Vec<_>>())).map_err(|e| {
            e.into_iter()
                .map(|m| msg!(experiment_invalid, path = "set", problem = m))
                .collect::<Vec<_>>()
        })?;
    let mut errors = vec![];
    check(exp, &base, &mut errors);
    let p: Plan =
        serde_json::from_value(base.clone()).map_err(|e| vec![msg!(plan_incomplete_detail, detail = e.to_string())])?;
    let sim = Simulator::new(&p).map_err(|e| vec![e.message()])?;
    if !exp.metrics.is_empty() {
        if let Err(e) = Measurement::new(&p, &sim, exp.metrics.clone()) {
            errors.extend(e);
        }
    }
    let variants = count(&exp.vary);
    if exp.search.method == Method::Grid && variants > MAX_VARIANTS as u128 {
        errors.push(msg!(
            experiment_too_many_variants,
            variants = variants.min(i64::MAX as u128) as u64,
            max = MAX_VARIANTS
        ));
    }
    if errors.is_empty() {
        Ok((base, p, sim))
    } else {
        Err(errors)
    }
}

/// Checks that every variant of the grid (pattern search: the corners of every branch) gives a valid plan; at most
/// 20 errors.
fn check_variants(ctx: &Context, branches: &[Branch]) -> std::result::Result<(), Vec<Message>> {
    let mut errors = vec![];
    for (i, b) in branches.iter().enumerate() {
        let corners: Vec<Vec<f64>> = if b.ranges.is_empty() {
            vec![vec![]]
        } else {
            vec![
                b.ranges.iter().map(|r| r.1).collect(),
                b.ranges.iter().map(|r| r.2).collect(),
            ]
        };
        for x in corners {
            let plan = settings_of(b, &x, &ctx.exp.set)
                .and_then(|s| ctx.plan(&s))
                .and_then(|v| {
                    let q: Plan = serde_json::from_value(v.clone())
                        .map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))?;
                    Simulator::new(&q)?;
                    Ok(v)
                });
            if let Err(e) = plan {
                errors.push(msg!(experiment_variant_invalid, variant = i + 1, problem = e.message()));
            }
            if errors.len() >= 20 {
                return Err(errors);
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Plans and paths of the search and of the confirmation.
struct Sources<'a> {
    fit_plan: Plan,
    check_plan: Plan,
    fit: Paths<'a>,
    check: Paths<'a>,
}

/// Plans and paths of both stages; with Monte Carlo paths at most as many paths as fit into memory.
fn sources<'a>(
    ctx: &Context,
    p: &Plan,
    sim: &'a Simulator,
    data: Option<&'a DataSet>,
) -> std::result::Result<Sources<'a>, Vec<Message>> {
    let budget = &ctx.exp.budget;
    let stage_plan = |n: usize, offset: u64| -> Result<Plan> {
        serde_json::from_value(optimize::with_paths(&ctx.base, n, offset))
            .map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))
    };
    let (fit_plan, check_plan) = match (
        stage_plan(budget.paths, 0),
        stage_plan(budget.confirm_paths, optimize::CHECK_SEED_OFFSET),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Err(vec![e.message()]),
    };
    let (fit, check) = batch::path_source(&fit_plan, sim, data)
        .and_then(|f| batch::path_source(&check_plan, sim, data).map(|c| (f, c)))
        .map_err(|e| vec![e.message()])?;
    let max_paths = crate::validate::MAX_PATH_MONTHS / sim.months().max(1) as u64;
    if monte_carlo(p) {
        if let Some(&n) = [budget.paths, budget.confirm_paths]
            .iter()
            .find(|&&n| n as u64 > max_paths)
        {
            return Err(vec![msg!(
                paths_memory,
                paths = n as u64,
                months = sim.months(),
                max = max_paths
            )]);
        }
    }
    Ok(Sources {
        fit_plan,
        check_plan,
        fit,
        check,
    })
}

/// The paths are generated (Monte Carlo): the confirmation runs on other paths than the search.
fn monte_carlo(p: &Plan) -> bool {
    matches!(p.returns.source, ReturnSource::Bootstrap | ReturnSource::Parametric)
}

/// Settings as the result lists them.
fn shown(s: &[(String, Value)]) -> Vec<Setting> {
    s.iter()
        .map(|(p, v)| Setting {
            path: p.clone(),
            value: v.clone(),
        })
        .collect()
}

/// Answer without a result (cancelled or failed).
fn stopped(status: Status, error: Message, estimate: Estimate) -> EvaluateOut {
    EvaluateOut {
        status,
        errors: vec![error],
        estimate: Some(estimate),
        result: None,
    }
}

/// The checked experiment with its plan, ready to run.
struct Run<'a> {
    ctx: &'a Context<'a>,
    branches: &'a [Branch],
    plan: &'a Plan,
    sim: &'a Simulator,
    data: Option<&'a DataSet>,
}

impl<'a> Run<'a> {
    /// Estimates the effort, runs both stages and puts together the answer.
    fn compute(&self, job: Option<crate::progress::JobId>, sources: Sources<'a>, t0: Instant) -> EvaluateOut {
        let estimate = match self.estimate(&sources) {
            Ok(e) => e,
            Err(out) => return *out,
        };
        let _job = crate::progress::start_as(job, estimate.runs);
        let Sources {
            fit_plan,
            check_plan,
            fit,
            check,
        } = sources;
        let mut budget = batch::PATH_CACHE_BYTES;
        let fit_stage = self.stage(fit, self.ctx.exp.budget.paths, 0, &mut budget);
        let (ranking, listed, omitted, evaluated, mut hints) = match self.outcome(&fit_stage, check, budget) {
            Ok(x) => x,
            Err(Error::Cancelled) => return stopped(Status::Cancelled, msg!(cancelled), estimate),
            Err(e) => return stopped(Status::Failed, e.message(), estimate),
        };
        let exp = self.ctx.exp;
        let has_objective = exp.objective.is_some();
        let independent = monte_carlo(self.plan);
        if has_objective && !independent {
            hints.push(msg!(experiment_confirm_same_paths));
        }
        let paths = PathsInfo {
            source: format!("{:?}", self.plan.returns.source).to_lowercase(),
            search: fit_stage.paths.len(),
            confirm: if has_objective {
                check_src_len(&check_plan, self.sim, self.data)
            } else {
                0
            },
            search_seed: seed_of(&fit_plan),
            confirm_seed: if has_objective { seed_of(&check_plan) } else { None },
            independent: independent && has_objective,
        };
        EvaluateOut {
            status: Status::Done,
            errors: vec![],
            result: Some(ExperimentResult {
                method: exp.search.method,
                variants: evaluated,
                ranking,
                listed,
                omitted,
                hints,
                paths,
                experiment: exp.clone(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
            }),
            estimate: Some(estimate),
        }
    }

    /// Effort of the search and the confirmation; the answer instead if it is too large or needs a confirmation.
    fn estimate(&self, sources: &Sources) -> std::result::Result<Estimate, Box<EvaluateOut>> {
        let exp = self.ctx.exp;
        let (fit, check_src) = (&sources.fit, &sources.check);
        let passes = (u64::from(!exp.metrics.is_empty()) + u64::from(self.ctx.score.is_some())).max(1);
        let search_variants: usize = if exp.search.method == Method::Grid {
            self.branches.len()
        } else {
            self.branches.iter().map(|b| pattern_evals(b, exp.search.samples)).sum()
        };
        let confirmed = if exp.objective.is_some() {
            exp.budget.top.min(self.branches.len())
        } else {
            0
        };
        let runs = (search_variants as u64)
            .saturating_mul(fit.len() as u64)
            .saturating_add(confirmed as u64 * check_src.len() as u64)
            .saturating_mul(passes);
        if runs > optimize::MAX_RUNS {
            return Err(Box::new(invalid(vec![msg!(
                experiment_too_many_runs,
                runs = runs.min(i64::MAX as u64),
                max = optimize::MAX_RUNS
            )])));
        }
        let mut estimate = Estimate {
            variants: search_variants,
            runs,
            seconds: None,
            us_per_run: None,
            cores: rayon::current_num_threads(),
        };
        if exp.confirm {
            return Ok(estimate);
        }
        let b = crate::api::bench(&self.ctx.base, self.ctx.base_dir, self.ctx.library)
            .map_err(|e| Box::new(invalid(vec![e])))?;
        let generated = generated_paths(monte_carlo(self.plan), fit.len(), check_src.len(), confirmed);
        let seconds = estimate_seconds(runs, generated, b.us_per_run, b.us_generate);
        estimate.seconds = Some(seconds);
        estimate.us_per_run = Some(b.us_per_run);
        if seconds >= CONFIRM_SECONDS {
            return Err(Box::new(EvaluateOut {
                status: Status::NeedsConfirmation,
                errors: vec![msg!(experiment_confirm, seconds = seconds, runs = runs)],
                estimate: Some(estimate),
                result: None,
            }));
        }
        Ok(estimate)
    }

    /// Stage on the paths `source` (`n` paths, seeds shifted by `seed_offset`), prepared within the cache `budget`.
    fn stage(&self, source: Paths<'a>, n: usize, seed_offset: u64, budget: &mut usize) -> Stage<'a> {
        Stage {
            key: source.key(),
            n,
            seed_offset,
            start: self.sim.start,
            months: self.sim.months(),
            fixed: self.sim.fixed.clone(),
            data: self.data,
            paths: batch::prepare(source, budget),
        }
    }

    /// Stage 1, and with an objective stage 2 on the paths `check`.
    fn outcome(&self, fit_stage: &Stage, check: Paths<'a>, budget: usize) -> Result<Outcome> {
        let exp = self.ctx.exp;
        let SearchResult {
            mut found,
            evaluations,
            mut hints,
        } = self.search(fit_stage)?;
        if exp.objective.is_none() {
            let total = found.len();
            let listed = found
                .iter()
                .take(MAX_LISTED)
                .enumerate()
                .map(|(i, f)| Ranked {
                    rank: i + 1,
                    settings: shown(&f.settings),
                    search: self.ctx.evaluation(&f.values, exp.budget.margin),
                    confirm: None,
                })
                .collect();
            return Ok((vec![], listed, total.saturating_sub(MAX_LISTED), evaluations, hints));
        }
        // Stage 2: the best `top` on independent paths.
        found.sort_by(|a, b| b.fitness.total_cmp(&a.fitness));
        found.truncate(exp.budget.top);
        let mut budget = budget;
        let check_stage = self.stage(
            check,
            exp.budget.confirm_paths,
            optimize::CHECK_SEED_OFFSET,
            &mut budget,
        );
        let ranked = self.confirm(found, &check_stage)?;
        if let Some(best) = ranked.first() {
            grid_edge_hints(&self.branches[best.branch], &best.settings, &mut hints);
        }
        let ranking = ranked
            .into_iter()
            .enumerate()
            .map(|(i, c)| Ranked {
                rank: i + 1,
                settings: shown(&c.settings),
                search: self.ctx.evaluation(&c.search, exp.budget.margin),
                confirm: Some(self.ctx.evaluation(&c.confirm, 0.0)),
            })
            .collect();
        Ok((ranking, vec![], 0, evaluations, hints))
    }

    /// Stage 1: the best variant of every branch on the paths of the search, the number of evaluations and the hints.
    fn search(&self, stage: &Stage) -> Result<SearchResult> {
        let grid = self.ctx.exp.search.method == Method::Grid;
        let mut found: Vec<Found> = vec![];
        let mut evaluations = 0usize;
        let mut hints = vec![];
        for (bi, b) in self.branches.iter().enumerate() {
            if grid || b.ranges.is_empty() {
                let s = settings_of(b, &[], &self.ctx.exp.set)?;
                let v = self.ctx.run(&self.ctx.plan(&s)?, stage)?;
                evaluations += 1;
                let fitness = self.ctx.fitness(&v);
                found.push(Found {
                    settings: s,
                    values: v,
                    fitness,
                    branch: bi,
                });
            } else {
                let (s, v, fitness) = self.pattern_search(b, stage, &mut evaluations, &mut hints)?;
                found.push(Found {
                    settings: s,
                    values: v,
                    fitness,
                    branch: bi,
                });
            }
        }
        Ok(SearchResult {
            found,
            evaluations,
            hints,
        })
    }

    /// Pattern search in the ranges of the branch `b`; hints for values at the edge of a range.
    fn pattern_search(
        &self,
        b: &Branch,
        stage: &Stage,
        evaluations: &mut usize,
        hints: &mut Vec<Message>,
    ) -> Result<(Settings, Values, f64)> {
        let (ctx, exp) = (self.ctx, self.ctx.exp);
        // Starting points as the optimization: the plan's value, the middle, random points.
        let bounds: Vec<(f64, f64)> = b.ranges.iter().map(|r| (r.1, r.2)).collect();
        let start_plan = ctx.plan(&b.fixed)?;
        let values: Vec<Option<f64>> = b.ranges.iter().map(|(path, _, _)| current(&start_plan, path)).collect();
        let starts = starting_points(&bounds, &values, exp.search.seed, exp.search.samples);
        let (x, (s, v), f) = optimize::search(starts, &bounds, |x| {
            *evaluations += 1;
            let s = settings_of(b, x, &exp.set)?;
            let v = ctx.run(&ctx.plan(&s)?, stage)?;
            let f = ctx.fitness(&v);
            Ok(((s, v), f))
        })?;
        range_edge_hints(b, &x, hints);
        Ok((s, v, f))
    }

    /// Stage 2: runs the variants `found` on the paths of the confirmation, the best first.
    fn confirm(&self, found: Vec<Found>, check_stage: &Stage) -> Result<Vec<Confirmed>> {
        let mut ranked = vec![];
        for f in found {
            let confirm = self.ctx.run(&self.ctx.plan(&f.settings)?, check_stage)?;
            ranked.push(Confirmed {
                rank: self.ctx.rank(&confirm),
                settings: f.settings,
                search: f.values,
                confirm,
                branch: f.branch,
            });
        }
        ranked.sort_by(|a, b| b.rank.total_cmp(&a.rank));
        Ok(ranked)
    }
}

/// Starting points of the pattern search as the optimization: the plan's values `current` (the middle of the range if
/// a value is missing or outside it), the middle, `samples` random points.
fn starting_points(bounds: &[(f64, f64)], current: &[Option<f64>], seed: u64, samples: usize) -> Vec<Vec<f64>> {
    let mid = |&(lo, hi): &(f64, f64)| (lo + hi) / 2.0;
    let mut starts = vec![bounds
        .iter()
        .zip(current)
        .map(|(bd, v)| v.filter(|v| (bd.0..=bd.1).contains(v)).unwrap_or(mid(bd)))
        .collect::<Vec<f64>>()];
    starts.push(bounds.iter().map(mid).collect());
    let mut rng = optimize::Rng(seed ^ optimize::START_SALT);
    for _ in 0..samples {
        starts.push(bounds.iter().map(|(lo, hi)| lo + (hi - lo) * rng.next()).collect());
    }
    starts
}

/// Return paths generated by the runs of the estimate (#216/AK7): with Monte Carlo those of the search and, with a
/// confirmation, those of the confirmation; none with fixed or historical returns.
fn generated_paths(monte_carlo: bool, fit: usize, check: usize, confirmed: usize) -> f64 {
    if monte_carlo {
        (fit + if confirmed > 0 { check } else { 0 }) as f64
    } else {
        0.0
    }
}

/// Hints for the values `x` of the pattern search at the edge of their range.
fn range_edge_hints(b: &Branch, x: &[f64], hints: &mut Vec<Message>) {
    for ((path, lo, hi), x) in b.ranges.iter().zip(x) {
        if (x - lo).abs() <= 1e-9 * (hi - lo).abs().max(1.0) {
            hints.push(msg!(experiment_edge_low, path = path.as_str(), value = *x));
        } else if (x - hi).abs() <= 1e-9 * (hi - lo).abs().max(1.0) {
            hints.push(msg!(experiment_edge_high, path = path.as_str(), value = *x));
        }
    }
}

/// Hints for the settings `s` of the best variant at the edge of a grid with at least three values.
fn grid_edge_hints(branch: &Branch, s: &[(String, Value)], hints: &mut Vec<Message>) {
    for (path, values) in &branch.grid {
        let chosen = s.iter().rev().find(|(p, _)| p == path).and_then(|(_, v)| v.as_f64());
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        match chosen {
            Some(x) if values.len() >= 3 && x == lo => {
                hints.push(msg!(experiment_edge_low, path = path.as_str(), value = x))
            }
            Some(x) if values.len() >= 3 && x == hi => {
                hints.push(msg!(experiment_edge_high, path = path.as_str(), value = x))
            }
            _ => {}
        }
    }
}

fn check_src_len(p: &Plan, sim: &Simulator, data: Option<&DataSet>) -> usize {
    batch::path_source(p, sim, data).map_or(0, |s| s.len())
}

#[cfg(test)]
mod tests;
