//! Request from the CLI and the user interface: defaults, checks, progress and the run over all strategies (#400:
//! module of `optimize`).

use super::*;
use crate::parts::Runs;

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
pub(super) fn progress_total(req: &Request, strategies: &[OptStrategy], variants: usize) -> Result<u64> {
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
pub(super) fn rank(o: &Outcome, obj: &Objective) -> f64 {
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
pub(super) fn run_request_within(
    base: &Value,
    base_dir: &std::path::Path,
    library: Option<&std::path::Path>,
    req: &Request,
    budget: usize,
) -> Result<Report> {
    let report = run_units(&mut Runs::Whole, base, base_dir, library, req, budget)?;
    Ok(report.expect("only a part has no report"))
}

/// #497: [`run_request`] with the searches from `runs`; `None` in a part.
pub(crate) fn run_request_with(
    runs: &mut Runs,
    base: &Value,
    base_dir: &std::path::Path,
    library: Option<&std::path::Path>,
    req: &Request,
) -> Result<Option<Report>> {
    run_units(runs, base, base_dir, library, req, crate::batch::PATH_CACHE_BYTES)
}

fn run_units(
    runs: &mut Runs,
    base: &Value,
    base_dir: &std::path::Path,
    library: Option<&std::path::Path>,
    req: &Request,
    mut budget: usize,
) -> Result<Option<Report>> {
    let t0 = crate::clock::Instant::now();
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
    let found = if req.compare {
        run.compare(runs, &mut budget)?
    } else {
        run.optimize(runs, base, req, &mut budget)?
    };
    let Some((mut outcomes, reference, fit_paths, check_paths)) = found else {
        return Ok(None);
    };
    for o in outcomes.iter_mut().filter(|o| o.never_sell) {
        o.patch["neverSell"] = json!(true);
    }
    outcomes.sort_by(|a, b| rank(b, &obj).total_cmp(&rank(a, &obj)));
    Ok(Some(Report {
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
    }))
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

/// The strategies on every base (as planned, never selling) of one request. #497: the reference and then every strategy
/// on every base are the units a part takes on; in a part there are no outcomes (`None`).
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
    fn reference(&self, runs: &mut Runs, paths: &Paths) -> Result<Option<Reference>> {
        let found = runs.unit(|| evaluate(self.plan, paths, self.obj).map(Found::single))?;
        Ok(found.map(|f| Reference {
            strategy: strategy_name(OptStrategy::of(&self.plan.withdrawal)),
            metrics: f.validated,
        }))
    }

    /// Units after the reference.
    fn searches(&self) -> std::ops::Range<usize> {
        1..1 + self.strategies.len() * self.bases.len()
    }

    /// #197: Compares the strategies on the plan's own paths, as in `run`; #215: generated once for all strategies.
    fn compare(&self, runs: &mut Runs, budget: &mut usize) -> Result<Option<StrategyOutcomes>> {
        use crate::batch;
        let mut paths = batch::path_source(self.plan, self.sim, self.data)?;
        if runs.computes(0..self.searches().end) {
            paths = batch::prepare(paths, budget);
        }
        crate::progress::set_total((self.searches().end * paths.len()) as u64);
        let reference = self.reference(runs, &paths)?;
        let mut outcomes = Vec::new();
        for &s in self.strategies {
            for (never, b) in self.bases {
                let Some(found) = runs.unit(|| measure_as_planned(b, s, self.retire, &paths, self.obj))? else {
                    continue;
                };
                let mut o = outcome(b, s, self.retire, self.obj, &(vec![], param_defs(s)), found)?;
                o.never_sell = *never;
                outcomes.push(o);
            }
        }
        Ok(reference.map(|r| (outcomes, r, paths.len(), paths.len())))
    }

    /// Optimizes the strategies on the search paths and checks them on independent paths.
    fn optimize(
        &self,
        runs: &mut Runs,
        base: &Value,
        req: &Request,
        budget: &mut usize,
    ) -> Result<Option<StrategyOutcomes>> {
        use crate::batch;
        let p_fit = parse_plan(&with_paths(base, req.paths, 0))?;
        let p_check = parse_plan(&with_paths(base, req.check_paths, CHECK_SEED_OFFSET))?;
        // Create the search and check paths once, so that not every candidate recomputes them (#215: within the
        // memory limit, the search paths first). #497: a part uses the check paths only once per search and does not
        // keep them, since all parts are in memory at the same time.
        let mut fit = batch::path_source(&p_fit, self.sim, self.data)?;
        if runs.computes(self.searches()) {
            fit = batch::prepare(fit, budget);
        }
        let mut check = batch::path_source(&p_check, self.sim, self.data)?;
        if runs.is_whole() {
            check = batch::prepare(check, budget);
        }
        let reference = self.reference(runs, &check)?;
        let settings = Settings {
            samples: req.samples,
            seed: req.seed,
        };
        let paths = PathSets {
            fit: &fit,
            check: &check,
        };
        let mut outcomes = Vec::new();
        for &s in self.strategies {
            let defs = split_defs(s, &req.ranges)?;
            for (never, b) in self.bases {
                let search = || find(b, s, self.retire, &paths, self.obj, &settings, &defs.0);
                let Some(found) = runs.unit(search)? else {
                    continue;
                };
                let mut o = outcome(b, s, self.retire, self.obj, &defs, found)?;
                o.never_sell = *never;
                outcomes.push(o);
            }
        }
        Ok(reference.map(|r| (outcomes, r, fit.len(), check.len())))
    }
}

#[cfg(test)]
mod tests;
