//! JSON interface for the user interface (desktop app and local development server).
//!
//! All functions take the plan as a JSON value, as the editor holds it, and return
//! serializable results. Errors in the plan are returned as validation messages.

use std::borrow::Cow;
use std::path::Path;

use serde::Serialize;
use serde_json::{json, Value};

use crate::batch::{self, Bands, BatchSummary};
use crate::clock::Instant;
use crate::library::{self, ImportReport, SeriesInfo};
use crate::market::{self, DataSet};
use crate::message::Message;
use crate::model::{Plan, ReturnSource};
use crate::parts::Runs;
use crate::scenarios::{self, ScenarioResult};
use crate::sim::{SimResult, Simulator};
use crate::time::YearMonth;
use crate::validate::{self, Issue, Severity};

/// #138: Templates of the property gain tax (Zurich, Aargau), single source for the user interface and tests.
pub fn gain_templates() -> Value {
    serde_json::from_str(include_str!("../assets/gain-templates.json")).expect("Vorlagen sind gültig")
}

/// #396: Defaults of the settings and of the results of the optimization for the user interface.
pub fn defaults() -> crate::settings::Defaults {
    crate::settings::defaults()
}

/// #63: Cantons and municipalities of the built-in tax data file with tax year, source, note and deduction rules.
pub fn tax_locations() -> crate::taxdata::LocationsOut {
    crate::taxdata::locations()
}

/// Example plan for trying out and demonstrating; base of [`blank_plan`].
pub fn example_plan() -> Value {
    serde_json::from_str(include_str!("../assets/example.vplan")).expect("Beispiel ist gültig")
}

/// #269: Current month (UTC) for a new plan when the caller gives none (AI server, command line).
pub fn current_month() -> YearMonth {
    month_of_secs(crate::clock::epoch_secs())
}

/// Month (UTC) of a point in time in seconds since 1970-01-01.
fn month_of_secs(secs: u64) -> YearMonth {
    month_of_day((secs / 86_400) as i64)
}

/// Month of the day `days` after 1970-01-01 (civil calendar, H. Hinnant's algorithm).
fn month_of_day(days: i64) -> YearMonth {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    YearMonth::new(year as i32, month as u32)
}

/// Merges `fields` into the object `v[key]` (like `{ ...v[key], ...fields }` in JavaScript).
fn merge(v: &mut Value, key: &str, fields: Value) {
    if let (Some(o), Value::Object(f)) = (v.get_mut(key).and_then(Value::as_object_mut), fields) {
        o.extend(f);
    }
}

/// #269/AK1: Empty plan with default values for «Neu» in the app and `plan_open` with `new: true`: starts in `start`,
/// one person without a name (born 60 years before the start), no amounts, no properties, no variations. Returns, tax
/// tables and strategy parameters keep the default values of the example plan; the strategy is set here (#303). Moved
/// here from the user interface (`blankPlan`, one construction instead of two).
pub fn blank_plan(start: YearMonth) -> Value {
    let mut p = example_plan();
    let zero = json!({ "mode": "const", "value": 0 });
    // #170/AK8: no texts of the user interface in the file (the same new plan in every language); the header
    // shows «Neue Planung» as long as there is no file name.
    merge(&mut p, "project", json!({ "name": "" }));
    p["household"] = json!({ "persons": [{ "id": "A", "name": "", "birth": start.plus(-60 * 12).iso() }] });
    p["milestones"] = json!([
        { "id": "start", "kind": "date", "date": start.iso(), "fixed": true },
        { "id": "retire", "kind": "age", "person": "A", "years": 65 },
        { "id": "ahv", "kind": "age", "person": "A", "years": 65 },
        { "id": "end", "kind": "age", "person": "A", "years": 95, "fixed": true },
    ]);
    let o = p.as_object_mut().expect("plan is an object");
    o.remove("partner");
    o.remove("optimization");
    p["pillar3a"] = json!([]);
    let pension = &mut p["pension"];
    merge(
        pension,
        "pk",
        json!({ "capital": 0, "at": "retire", "lumpsum": 0, "contribution": zero, "interest": { "mode": "const", "value": 0.02 } }),
    );
    merge(pension, "ahv", json!({ "monthly": 0, "at": "ahv" }));
    // #236/AK1: new plans end the earned income with the pension fund payout
    p["flows"] = json!({
        "income": zero, "incomeEndsAtRetirement": true, "spending": zero, "extras": [],
        "spendingIncludesHousing": true, "amortExcluded": true,
    });
    // #66/AK4, #306/AK6: tariffs with inflation (no flag: the example has `indexedByDefault`); #131/AK3: rows «bis Pensionierung» and «ab Pensionierung»; AK1: pillar 3a.
    // #272/AK4: mode «Wohnort» without a municipality (the only input that is required); AK2: the proposal of the
    // canton until and from retirement and the pillar 3a deduction are the assumptions (measurement #276).
    merge(
        &mut p,
        "taxes",
        json!({
            "mode": "location",
            "location": { "canton": "", "church": "none" },
            "deductions": [
                { "from": "start", "kind": "canton" },
                { "from": "retire", "kind": "canton" },
            ],
            "deductPillar3a": true,
            // #149/AK5: taxable yield of the wealth (dividend yield of a global stock index about 2 %, yield of the
            // Swiss Bond Index about 1 %); existing plans and the example keep 0 %.
            "investmentYield": { "stocks": 0.02, "bonds": 0.01 },
        }),
    );
    merge(&mut p, "wealth", json!({ "stocks": 0, "bonds": 0, "cash": 0 }));
    // #273: properties without an own tax value use the default share of the market value
    merge(
        &mut p,
        "realestate",
        json!({ "properties": [], "defaultTaxValue": true }),
    );
    merge(&mut p, "scenarios", json!({ "sweeps": [] }));
    // #303/AK1: new plans start with «Welt (JST)» and short-term Swiss federal bonds (not the strategy of the example)
    p["returns"]["strategy"] = json!({ "stocks": "worldJst", "bonds": "chShort" });
    p
}

pub(crate) fn parse(plan: &Value) -> Result<Plan, Issue> {
    serde_json::from_value(plan.clone()).map_err(|e| Issue {
        severity: Severity::Error,
        section: "general",
        message: msg!(plan_incomplete_detail, detail = e.to_string()),
        field: None,
    })
}

/// Result of [`upgrade_plan`]: plan brought up to date and a note on every change.
#[derive(Serialize)]
pub struct UpgradeOut {
    pub plan: Value,
    pub notes: Vec<Message>,
    /// #333/AK6: fields the app does not show whose value is not neutral (`path`, `value`, `neutral`, `why`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<Value>,
}

/// Bring an older plan up to date when loading (#52, #51). The limits come along as `limits` in the
/// plan (settings, #25); they are not taken over.
pub fn upgrade_plan(plan: &Value) -> UpgradeOut {
    upgrade_plan_with(plan, false)
}

/// #503: [`upgrade_plan`]; `keep_own`: a series of the user's own stays in the plan (web version).
pub fn upgrade_plan_with(plan: &Value, keep_own: bool) -> UpgradeOut {
    let mut v = plan.clone();
    let notes = crate::upgrade::upgrade_with(&mut v, keep_own);
    if let Some(o) = v.as_object_mut() {
        o.remove("limits");
    }
    let hidden = crate::hidden::deviations(&v);
    UpgradeOut { plan: v, notes, hidden }
}

pub fn validate(plan: &Value) -> Vec<Issue> {
    if let Err(e) = crate::model::check_format(plan) {
        return vec![Issue {
            severity: Severity::Error,
            section: "general",
            message: e.message(),
            field: None,
        }];
    }
    match parse(plan) {
        Ok(p) => validate::validate(&p),
        Err(i) => vec![i],
    }
}

/// #435: [`validate`] and the checks that need the series of the plan (`base_dir` for relative paths, `library` for
/// `library:<file>`): the historical start within the series. A plan that cannot be read gets only the messages of
/// [`validate`].
pub fn validate_with_data(plan: &Value, base_dir: &Path, library: Option<&Path>) -> Vec<Issue> {
    let mut issues = validate(plan);
    if crate::model::check_format(plan).is_ok() {
        if let Ok(p) = parse(plan) {
            issues.extend(validate::series_issues(&p, base_dir, library));
        }
    }
    issues
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewOut {
    pub issues: Vec<Issue>,
    pub result: Option<SimResult>,
    pub error: Option<Message>,
    /// What the preview computes with, if not with the fixed values (e.g. average of the series).
    pub basis: Option<Message>,
    /// Pillar 3a payout plan per account (#55).
    pub pillar3a: Vec<crate::sim::Pillar3aView>,
    /// #191: AHV pension per person with reduction or supplement (and cap) as the simulation computes with it.
    pub ahv: Vec<crate::sim::AhvView>,
    /// #249: Taxable wealth per tax year with the properties (card «Abzüge vom Vermögen»).
    pub wealth_tax: Vec<crate::sim::WealthTaxYear>,
    /// #272/AK3: Estimated tax of the first full calendar year and of the first after the retirement (card «Steuern»).
    pub tax_estimates: Vec<crate::digest::TaxEstimate>,
    /// #396: Amortization plan per property (card «Hypothek»).
    pub mortgages: Vec<crate::sim::MortgageView>,
    /// #396: Housing share contained in the entered living costs (only with a run).
    pub housing_share: Option<f64>,
}

/// The preview computes one run with constant returns. For series these are their mean
/// annual returns, for the parametric model the expected geometric stock return.
fn preview_returns(p: &mut Plan, base_dir: &Path, library: Option<&Path>) -> Option<Message> {
    use crate::model::Series;
    match p.returns.source {
        ReturnSource::Fixed => None,
        ReturnSource::Parametric => {
            // #100/#101: with a series the suggested values (with «auto») and the means of bonds and inflation
            let ds = crate::batch::returns_series(p, base_dir, library).ok().flatten();
            let from = p.limits.inflation_from_year();
            let (q, _) =
                crate::calibrate::resolve(&p.returns.parametric.clone().unwrap_or_default(), ds.as_ref(), from);
            let g = (q.mu - 0.5 * q.sigma * q.sigma + q.jump_lambda * q.jump_mu).exp() - 1.0;
            let f = &mut p.returns.fixed;
            f.stocks = Series::Number(g);
            match ds {
                Some(ds) => {
                    let (_, b, mut i) = ds.averages();
                    // #279: the inflation as the model estimates it (from the first year of the settings)
                    if let Some(j) = crate::calibrate::joint(&crate::calibrate::yearly(&ds), from) {
                        i = j.inflation_mean;
                    }
                    f.bonds = Series::Number(b);
                    f.inflation = Series::Number(i);
                    Some(msg!(preview_model_and_series, stocks = g, bonds = b, inflation = i))
                }
                None => Some(msg!(preview_model, stocks = g)),
            }
        }
        _ => {
            let ds = crate::batch::returns_series(p, base_dir, library).ok()??;
            let f = &mut p.returns.fixed;
            let (s, b, i) = ds.averages();
            f.stocks = Series::Number(s);
            f.bonds = Series::Number(b);
            f.inflation = Series::Number(i);
            Some(msg!(preview_series, stocks = s, bonds = b, inflation = i))
        }
    }
}

/// Single run with constant returns for the live preview in the editor.
pub fn preview(plan: &Value, base_dir: &Path, library: Option<&Path>) -> PreviewOut {
    let mut p = match parse(plan) {
        Ok(p) => p,
        Err(i) => {
            return PreviewOut {
                issues: vec![i],
                result: None,
                error: None,
                basis: None,
                pillar3a: vec![],
                ahv: vec![],
                wealth_tax: vec![],
                tax_estimates: vec![],
                mortgages: vec![],
                housing_share: None,
            }
        }
    };
    let mut issues = validate::validate(&p);
    issues.extend(validate::series_issues(&p, base_dir, library));
    let ahv = crate::sim::ahv_view(&p);
    let basis = preview_returns(&mut p, base_dir, library);
    p.returns.source = ReturnSource::Fixed;
    match Simulator::new(&p) {
        Ok(sim) => {
            let path = market::fixed_path(&sim.fixed, sim.start, sim.months());
            let mut result = sim.run(&path, true);
            let pillar3a = std::mem::take(&mut result.pillar3a);
            let wealth_tax = std::mem::take(&mut result.wealth_tax);
            let tax_estimates = crate::digest::tax_estimates(&result.records, sim.retire_at());
            let ends: Vec<_> = pillar3a.iter().map(|v| (v.person.clone(), v.end)).collect();
            PreviewOut {
                issues,
                mortgages: crate::sim::mortgage_views(&p, &ends),
                housing_share: Some(crate::housing::spending_housing_share(&p, &result.records)),
                result: Some(result),
                error: None,
                basis,
                pillar3a,
                ahv,
                wealth_tax,
                tax_estimates,
            }
        }
        Err(e) => PreviewOut {
            issues,
            mortgages: crate::sim::mortgage_views(&p, &[]),
            housing_share: None,
            result: None,
            error: Some(e.message()),
            basis,
            pillar3a: vec![],
            ahv,
            wealth_tax: vec![],
            tax_estimates: vec![],
        },
    }
}

/// #335: Per row of the spending the amount per month with the estimated taxes of its first full calendar year, from
/// a run with fixed returns of its own (independent of the preview). With an error in the section Taxes or one that
/// stops the simulation every row gets the reason instead of a number; an unreadable plan gives no rows.
pub fn spending_taxes(plan: &Value, base_dir: &Path, library: Option<&Path>) -> Vec<crate::spendtax::SpendingTax> {
    let Ok(mut p) = parse(plan) else {
        return vec![];
    };
    let r = match crate::resolve::Resolver::new(&p) {
        Ok(r) => r,
        Err(e) => return crate::spendtax::all_without(&p, &e.message()),
    };
    let tax_error = validate::validate(&p)
        .into_iter()
        .find(|i| i.section == "taxes" && i.severity == validate::Severity::Error)
        .map(|i| i.message);
    let run = match tax_error {
        Some(m) => Err(m),
        None => {
            preview_returns(&mut p, base_dir, library);
            p.returns.source = ReturnSource::Fixed;
            Simulator::new(&p).map_err(|e| e.message()).map(|sim| {
                let path = market::fixed_path(&sim.fixed, sim.start, sim.months());
                sim.run(&path, true).records
            })
        }
    };
    crate::spendtax::spending_taxes(&p, &r, run.as_deref().map_err(Clone::clone))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunOut {
    pub issues: Vec<Issue>,
    pub error: Option<Message>,
    /// With exactly one run: the run with all monthly values.
    pub single: Option<SimResult>,
    /// With several runs: metrics, bands and selected runs in detail.
    pub batch: Option<BatchOut>,
    /// With variations: metrics per combination.
    pub scenarios: Option<ScenariosOut>,
    pub elapsed_ms: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenariosOut {
    /// Varied parameters (e.g. `wealth.stockShare`).
    pub params: Vec<String>,
    pub results: Vec<ScenarioResult>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOut {
    pub summary: BatchSummary,
    pub bands: Bands,
    pub stats: batch::BatchStats,
    /// Runs at the worst end wealth (0) and at the 1st, 5th, 50th, 95th and 99th percentile, with monthly values
    /// (nominal order, `summary.percentiles`).
    pub details: Vec<(u32, SimResult)>,
    /// #265: The same in the order by the end wealth in today's purchasing power (`summary.percentiles_real`).
    /// Missing in the JSON when empty (results before #265).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub details_real: Vec<(u32, SimResult)>,
}

/// Percentiles of the runs kept with all monthly values in [`BatchOut::details`].
pub const DETAIL_PERCENTS: [u32; 6] = [0, 1, 5, 50, 95, 99];

/// Runs of the percentiles [`DETAIL_PERCENTS`] with all monthly values; a run in both orders is simulated once.
fn detail_runs(sim: &Simulator, paths: &batch::Paths, orders: [&[batch::Percentile]; 2]) -> [Vec<(u32, SimResult)>; 2] {
    let mut done: std::collections::HashMap<usize, SimResult> = std::collections::HashMap::new();
    orders.map(|list| {
        list.iter()
            .filter(|x| DETAIL_PERCENTS.contains(&x.percent))
            .map(|x| {
                let run = done
                    .entry(x.index)
                    .or_insert_with(|| sim.run(&paths.get(x.index), true));
                (x.percent, run.clone())
            })
            .collect()
    })
}

/// Parameters of all strategies with default ranges and the values of the plan (for the optimization).
pub fn opt_params(plan: &Value) -> Vec<crate::optimize::CatalogStrategy> {
    crate::optimize::catalog(plan)
}

/// Computing time per run on this machine, as the basis for duration estimates.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchOut {
    /// Microseconds per run (all cores together), including generating the return path.
    pub us_per_run: f64,
    /// Of which generating the return path (with Monte Carlo; otherwise close to 0).
    pub us_generate: f64,
    pub cores: usize,
    /// Months per run.
    pub months: usize,
    /// Number of runs if fixed by the source (all historical start dates), otherwise `None`.
    pub fixed_paths: Option<usize>,
}

/// Passes over all `n` paths and number of runs of one measurement: at least 2000 runs.
fn bench_runs(n: usize) -> (usize, usize) {
    const MIN_RUNS: usize = 2000;
    let reps = MIN_RUNS.div_ceil(n);
    (reps, n * reps)
}

/// Microseconds per item from a duration in seconds.
fn micros_each(seconds: f64, count: usize) -> f64 {
    seconds * 1e6 / count as f64
}

/// Measures how long one run of the plan takes (a few thousand runs, usually under one second).
pub fn bench(plan: &Value, base_dir: &Path, library: Option<&Path>) -> Result<BenchOut, Message> {
    let mut v = plan.clone();
    for key in ["bootstrap", "parametric"] {
        if let Some(n) = v["returns"][key]["paths"].as_u64() {
            v["returns"][key]["paths"] = Value::from(n.min(1000));
        }
    }
    // #221: only in an object (indexing a list or a number would panic); anything else fails when reading the plan
    if let Some(Value::Object(s)) = v.as_object_mut().map(|o| {
        o.entry("scenarios")
            .or_insert_with(|| Value::Object(Default::default()))
    }) {
        s.insert("sweeps".into(), Value::Array(vec![]));
    }
    let p = parse(&v).map_err(|i| i.message)?;
    let sim = Simulator::new(&p).map_err(|e| e.message())?;
    let data = batch::load_series(&p, base_dir, library).map_err(|e| e.message())?;
    let paths = batch::path_source(&p, &sim, data.as_ref()).map_err(|e| e.message())?;
    let n = paths.len();
    let (reps, runs) = bench_runs(n);
    // With only one path (fixed returns, historical course) compute the same path several times.
    let single = (n == 1).then(|| vec![paths.get(0).into_owned(); reps]);
    let pass = || match &single {
        Some(repeated) => {
            batch::run_all(&sim, repeated);
        }
        None => {
            for _ in 0..reps {
                batch::run_paths(&sim, &paths);
            }
        }
    };
    let timed = || {
        let t0 = Instant::now();
        pass();
        t0.elapsed().as_secs_f64()
    };
    // The first pass warms up threads and caches; the faster one counts.
    let dt = timed().min(timed());
    let gen_pass = || {
        use rayon::prelude::*;
        let t0 = Instant::now();
        let k = (0..n).into_par_iter().map(|i| paths.get(i).stocks.len()).sum::<usize>();
        std::hint::black_box(k);
        t0.elapsed().as_secs_f64()
    };
    let generate = gen_pass().min(gen_pass());
    Ok(BenchOut {
        us_per_run: micros_each(dt, runs),
        us_generate: micros_each(generate, n),
        cores: rayon::current_num_threads(),
        months: sim.months(),
        fixed_paths: (p.returns.source == ReturnSource::Rolling).then_some(n),
    })
}

/// Applies `scenarios.select` (list of `{param, value}`) to a copy of the plan and removes the
/// variations. `None` if there is no selection.
fn select_variation(plan: &Value) -> crate::Result<Option<Value>> {
    let Some(sel) = plan["scenarios"]["select"].as_array() else {
        return Ok(None);
    };
    let mut v = plan.clone();
    for item in sel {
        let param = item["param"]
            .as_str()
            .ok_or_else(|| crate::Error::Invalid(msg!(variation_selection_without_param)))?;
        scenarios::apply(&mut v, param, &item["value"])?;
    }
    if let Some(sc) = v["scenarios"].as_object_mut() {
        sc.remove("select");
        sc.insert("sweeps".into(), Value::Array(vec![]));
    }
    Ok(Some(v))
}

/// Simulation according to `returns.source`. `base_dir`: directory of the project file (for series),
/// `library`: folder of the data library.
pub fn run(plan: &Value, base_dir: &Path, library: Option<&Path>) -> RunOut {
    run_as(None, plan, base_dir, library)
}

/// Like [`run`], as a computation with the id `job` (cancellation and progress apply only to it); if not given, the
/// engine assigns one.
pub fn run_as(job: Option<crate::progress::JobId>, plan: &Value, base_dir: &Path, library: Option<&Path>) -> RunOut {
    run_with(&mut Runs::Whole, job, plan, base_dir, library)
}

/// #497: [`run_as`] with the runs from `runs`. In a part the answer is empty.
#[allow(
    clippy::too_many_lines,
    reason = "sequence: preparation, runs and answer of one computation with the checks for cancellation between the steps"
)]
pub(crate) fn run_with(
    runs: &mut Runs,
    job: Option<crate::progress::JobId>,
    plan: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> RunOut {
    let t0 = Instant::now();
    let fail = |issues, e: Message| RunOut {
        issues,
        error: Some(e),
        single: None,
        batch: None,
        scenarios: None,
        elapsed_ms: 0.0,
    };
    // Compute a single variation step: `scenarios.select` = [{param, value}] replaces the variations.
    let selected;
    let plan = match select_variation(plan) {
        Ok(Some(v)) => {
            selected = v;
            &selected
        }
        Ok(None) => plan,
        Err(e) => return fail(vec![], e.message()),
    };
    let p = match parse(plan) {
        Ok(p) => p,
        Err(i) => return fail(vec![i], msg!(plan_incomplete)),
    };
    let job = crate::progress::start_as(job, 0);
    let mut issues = validate::validate(&p);
    let sim = match Simulator::new(&p) {
        Ok(s) => s,
        Err(e) => return fail(issues, e.message()),
    };
    let data = match batch::load_series(&p, base_dir, library) {
        Ok(d) => d,
        Err(e) => return fail(issues, e.message()),
    };
    if let Some(i) = data.as_ref().and_then(|d| currency_issue(d, &p.project.currency)) {
        issues.push(i);
    }
    // #279/AK4: too few years of inflation from the first year of the settings: no run with too few years
    if let Some(i) = data.as_ref().and_then(|d| inflation_from_issue(&p, d)) {
        let m = i.message.clone();
        issues.push(i);
        return fail(issues, m);
    }
    let source = match batch::path_source(&p, &sim, data.as_ref()) {
        Ok(x) => x,
        Err(e) => return fail(issues, e.message()),
    };
    let count = source.len();
    let source = runs.share(source);
    crate::progress::set_total(source.len() as u64);
    let cancelled = |issues| fail(issues, msg!(cancelled));
    // #215: With variations, all combinations and the plan itself use the same paths (generated once).
    let mut cache = batch::PathCache::default();
    let (scenarios, paths) = if p.scenarios.sweeps.is_empty() {
        (None, source)
    } else {
        match run_scenarios(runs, plan, &p, data.as_ref(), source.len(), &mut cache) {
            Ok(s) => (Some(s), runs.cached(source, &mut cache)),
            Err(e) => return fail(issues, e.message()),
        }
    };
    if crate::progress::cancelled() {
        return cancelled(issues);
    }
    let answer = |issues, single, batch, scenarios| RunOut {
        issues,
        error: None,
        single,
        batch,
        scenarios,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
    };
    if count == 1 {
        // #497: too little for a part; merging computes the path
        let single = (!runs.is_part()).then(|| sim.run(&paths.get(0), true));
        return answer(issues, single, None, scenarios);
    }
    let (results, bands) = match runs.with_bands(&sim, &paths) {
        Ok(Some(x)) => x,
        Ok(None) => return answer(issues, None, None, None),
        Err(e) => return fail(issues, e.message()),
    };
    if crate::progress::cancelled() {
        return cancelled(issues);
    }
    drop(job);
    let summary = batch::summarize(&results);
    let stats = batch::stats(&sim, &results);
    let [details, details_real] = detail_runs(&sim, &paths, [&summary.percentiles, &summary.percentiles_real]);
    let batch = BatchOut {
        summary,
        bands,
        stats,
        details,
        details_real,
    };
    answer(issues, None, Some(batch), scenarios)
}

/// Recomputed runs of a variation step (#24).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RerunOut {
    pub error: Option<Message>,
    /// Per entry of the request: percentile and the run with all monthly values.
    pub details: Vec<(u32, SimResult)>,
}

/// #221: Most runs that [`rerun_paths`] recomputes in one call (each with all monthly values in memory).
pub const MAX_PICKS: usize = 100;

/// Recomputes single runs of a variation step without simulating all paths: `plan.scenarios.select` selects the
/// step, `picks` are pairs of percentile and path number (`Percentile.index` of the scenarios).
pub fn rerun_paths(plan: &Value, picks: &[(u32, usize)], base_dir: &Path, library: Option<&Path>) -> RerunOut {
    let fail = |e: Message| RerunOut {
        error: Some(e),
        details: vec![],
    };
    // #221: Every run keeps all monthly values; the user interface asks for six.
    if picks.len() > MAX_PICKS {
        return fail(msg!(rerun_too_many_picks, count = picks.len(), max = MAX_PICKS));
    }
    let run = || -> crate::Result<Vec<(u32, SimResult)>> {
        let selected = select_variation(plan)?;
        let plan = selected.as_ref().unwrap_or(plan);
        let p: Plan = serde_json::from_value(plan.clone())
            .map_err(|e| crate::Error::Invalid(msg!(raw_error, detail = e.to_string())))?;
        let sim = Simulator::new(&p)?;
        let data = batch::load_series(&p, base_dir, library)?;
        let paths = batch::path_source(&p, &sim, data.as_ref())?;
        picks
            .iter()
            .map(|&(percent, index)| {
                if index >= paths.len() {
                    return Err(crate::Error::Invalid(msg!(
                        path_index_outside,
                        index = index,
                        max = paths.len().saturating_sub(1)
                    )));
                }
                Ok((percent, sim.run(&paths.get(index), true)))
            })
            .collect()
    };
    match run() {
        Ok(details) => RerunOut { error: None, details },
        Err(e) => fail(e.message()),
    }
}

/// Every combination of the variations with all return paths. Monte Carlo paths are the same in all
/// scenarios (same seed), so differences come from the parameters; `cache` generates them only once (#215).
#[allow(
    clippy::too_many_lines,
    reason = "loop over the combinations of the variations with the shared path cache; parts depend on each other"
)]
fn run_scenarios(
    runs: &mut Runs,
    plan: &Value,
    p: &Plan,
    data: Option<&DataSet>,
    per_scenario: usize,
    cache: &mut batch::PathCache,
) -> crate::Result<ScenariosOut> {
    let sweeps = scenarios::parse(&p.scenarios.sweeps)?;
    let combos = scenarios::combinations(&sweeps)?;
    let params: Vec<String> = sweeps.iter().map(|s| s.param.clone()).collect();
    crate::progress::add_total((combos.len() * per_scenario) as u64);
    let results = combos
        .into_iter()
        .map(|values| {
            let mut v = plan.clone();
            v["scenarios"]["sweeps"] = Value::Array(vec![]);
            let outcome = (|| -> crate::Result<ScenarioResult> {
                if crate::progress::cancelled() {
                    return Err(crate::Error::Cancelled);
                }
                for (param, value) in params.iter().zip(&values) {
                    scenarios::apply(&mut v, param, value)?;
                }
                let q: Plan = serde_json::from_value(v)
                    .map_err(|e| crate::Error::Invalid(msg!(raw_error, detail = e.to_string())))?;
                let sim = Simulator::new(&q)?;
                let source = batch::path_source(&q, &sim, data)?;
                let paths = runs.cached(runs.share(source), cache);
                let Some(results) = runs.summaries(&sim, &paths)? else {
                    return Ok(ScenarioResult::without_runs(values.clone(), None));
                };
                let s = batch::summarize(&results);
                let pct = |x: u32| {
                    s.percentiles
                        .iter()
                        .find(|p| p.percent == x)
                        .map_or(0.0, |p| p.end_total)
                };
                let mut at_ret: Vec<f64> = results.iter().filter_map(|r| r.summary.total_at_retirement).collect();
                at_ret.sort_by(f64::total_cmp);
                Ok(ScenarioResult {
                    values: values.clone(),
                    runs: s.runs,
                    success_rate: s.success_rate,
                    p5: pct(5),
                    p50: pct(50),
                    p95: pct(95),
                    // #265: the median of the real order, like the percentiles in today's purchasing power
                    p50_real: s
                        .percentiles_real
                        .iter()
                        .find(|p| p.percent == 50)
                        .and_then(|p| p.end_total_real)
                        .unwrap_or(0.0),
                    at_retirement: at_ret.get(at_ret.len() / 2).copied(),
                    earliest_depletion: s.earliest_depletion.map(|(m, _)| m),
                    // #130: without real end wealth per percentile, the scenarios do not show it
                    percentiles: s
                        .percentiles
                        .into_iter()
                        .map(|p| batch::Percentile {
                            end_total_real: None,
                            ..p
                        })
                        .collect(),
                    percentiles_real: s.percentiles_real,
                    error: None,
                })
            })();
            outcome.unwrap_or_else(|e| ScenarioResult::without_runs(values.clone(), Some(e.message())))
        })
        .collect();
    if crate::progress::cancelled() {
        return Err(crate::Error::Cancelled);
    }
    Ok(ScenariosOut { params, results })
}

/// #279/AK4: Error if the parametric model has fewer than [`crate::calibrate::MIN_YEARS`] years of inflation from the
/// first year of the settings (`limits.inflationFrom`) while the whole series would have enough.
pub fn inflation_from_issue(p: &Plan, ds: &DataSet) -> Option<Issue> {
    use crate::calibrate::{joint, yearly, MIN_YEARS};
    if p.returns.source != ReturnSource::Parametric {
        return None;
    }
    let y = yearly(ds);
    let from = p.limits.inflation_from_year();
    (joint(&y, i32::MIN).is_some() && joint(&y, from).is_none()).then(|| Issue {
        severity: Severity::Error,
        section: "returns",
        message: msg!(
            inflation_from_too_few,
            year = from,
            last = y.first + y.inflation.len() as i32 - 1,
            min = MIN_YEARS
        ),
        field: Some("limits.inflationFrom".into()),
    })
}

/// Warning if the series is in a different currency than the plan.
pub fn currency_issue(ds: &DataSet, plan_currency: &str) -> Option<Issue> {
    let c = ds.currency()?;
    (!c.eq_ignore_ascii_case(plan_currency)).then(|| Issue {
        severity: Severity::Warning,
        section: "returns",
        message: msg!(
            currency_mismatch,
            series = ds
                .meta
                .title
                .clone()
                .unwrap_or_else(|| msg!(plain_text, text = ds.name)),
            currency = c,
            plan_currency = plan_currency
        ),
        field: None,
    })
}

/// Short info about a series (for display in the editor).
/// `series` is a reference to a file or an investment strategy (`strategy:<JSON>`, #69).
/// #279: `inflation_from` is the first year of the inflation in the parametric model (settings).
pub fn series_info(
    series: &str,
    base_dir: &Path,
    library: Option<&Path>,
    inflation_from: i32,
) -> crate::Result<SeriesInfo> {
    let (mut ds, parts) = match crate::strategy::from_reference_with_parts(series, library) {
        Some(r) => r?,
        None => (library::load(series, base_dir, library)?, vec![]),
    };
    // #307: SARON gaps and the yield of the bonds as in the simulation
    crate::rates::RateHistory::load(library)?.complete(&mut ds);
    Ok(SeriesInfo {
        parts,
        parametric: Some(crate::calibrate::suggestion(&ds, inflation_from)),
        ..SeriesInfo::of(&ds)
    })
}

#[derive(Serialize)]
pub struct LibraryOut {
    pub dir: String,
    pub entries: Vec<library::Entry>,
}

/// Content of the data library; creates missing bundled series. #496: `dir` is empty with [`library::NO_FOLDER`].
pub fn library_list(library: &Path) -> crate::Result<LibraryOut> {
    library::seed(library)?;
    let dir = match library.to_string_lossy() {
        d if d == library::NO_FOLDER => String::new(),
        d => d.into_owned(),
    };
    Ok(LibraryOut {
        dir,
        entries: library::list(library)?,
    })
}

#[cfg(feature = "spreadsheet")]
pub fn import_shiller(library: &Path, file: &Path) -> crate::Result<ImportReport> {
    library::seed(library)?;
    library::import_shiller(library, file)
}

pub fn import_snb(library: &Path, files: &[std::path::PathBuf]) -> crate::Result<ImportReport> {
    library::seed(library)?;
    library::import_snb(library, files)
}

#[derive(Serialize)]
pub struct ImportOut {
    pub plan: Value,
    pub notes: Vec<Message>,
}

/// Convert an old `config.json`; relative data paths start at `base_dir`.
pub fn import_legacy(text: &str, start_year: i32, base_dir: &Path, name: &str) -> crate::Result<ImportOut> {
    let imp = crate::legacy::import(text, start_year, base_dir, name)?;
    Ok(ImportOut {
        plan: serde_json::to_value(&imp.plan).expect("serialisierbar"),
        notes: imp.notes,
    })
}

/// Read a project file; does not detect an old `config.json` automatically (use `import_legacy` for that).
pub fn read_plan(path: &Path) -> crate::Result<Value> {
    let text = std::fs::read_to_string(path).map_err(|e| crate::io_error(path, e))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| crate::file_invalid(path, e.to_string()))?;
    if v.get("format").is_none() && v.get("General").is_some() {
        return Err(crate::Error::Invalid(msg!(legacy_config_detected)));
    }
    // #144: do not open a file of a newer version silently
    crate::model::check_format(&v).map_err(|e| crate::file_invalid(path, e.message()))?;
    Ok(v)
}

/// Writes the plan; an old format identifier (legacy: RetirementPlanner) is replaced by the new one.
pub fn write_plan(path: &Path, plan: &Value) -> crate::Result<()> {
    let mut plan = Cow::Borrowed(plan);
    if plan.get("format").and_then(Value::as_str) == Some(crate::model::LEGACY_FORMAT) {
        plan.to_mut()["format"] = Value::String(crate::model::FORMAT.into());
    }
    let text = serde_json::to_string_pretty(&plan).expect("serialisierbar");
    write_atomic(path, text.as_bytes()).map_err(|e| crate::io_error(path, e))
}

/// #108: Writes a CSV text for a spreadsheet: UTF-8 with byte order mark (so that Excel shows umlauts correctly),
/// replacing the file like [`write_plan`].
pub fn write_csv(path: &Path, text: &str) -> crate::Result<()> {
    let bytes = [b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat();
    write_atomic(path, &bytes).map_err(|e| crate::io_error(path, e))
}

/// #136: Writes to a temporary file in the same folder first, flushes it to disk and only then replaces
/// the target file. If something fails, the previous file stays unchanged and the temporary one is removed.
/// If the target is a symbolic link, the file it points to is replaced (the link stays).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let target = match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path)?,
        _ => path.to_path_buf(),
    };
    let tmp = temp_path(&target);
    let result = (|| {
        {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        } // closed before it is renamed
        std::fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// #136: Temporary file for [`write_atomic`] in the folder of the target file (only there is the replacement atomic and on the same
/// disk); without a folder in the path, in the working directory.
fn temp_path(target: &Path) -> std::path::PathBuf {
    let dir = match target.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => std::path::PathBuf::from("."),
    };
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    dir.join(format!(".{name}.{}.tmp", std::process::id()))
}

/// Optimization of the withdrawal strategy (see [`crate::optimize`]).
pub fn optimize(
    plan: &Value,
    request: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> crate::Result<crate::optimize::Report> {
    let req = optimize_request(request)?;
    crate::optimize::run_request(plan, base_dir, library, &req)
}

/// #497: [`optimize`] with the searches from `runs`; `None` in a part.
pub(crate) fn optimize_with(
    runs: &mut Runs,
    plan: &Value,
    request: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> crate::Result<Option<crate::optimize::Report>> {
    let req = optimize_request(request)?;
    crate::optimize::run_request_with(runs, plan, base_dir, library, &req)
}

fn optimize_request(request: &Value) -> crate::Result<crate::optimize::Request> {
    serde_json::from_value(request.clone())
        .map_err(|e| crate::Error::Invalid(msg!(optimize_problem, problem = e.to_string())))
}

/// #207: Result of [`run`] in the fixed, compact format of the command line (`run --json`).
pub fn run_report(plan: &Value, base_dir: &Path, library: Option<&Path>) -> crate::report::RunReport {
    crate::report::run(&run(plan, base_dir, library))
}

/// #214: Metrics of a plan (`run --metric`), collected on the plan's own paths as in [`run`] (without variations).
/// Errors in the metrics come together as one message with the list (`plan_errors`).
pub fn measure(
    plan: &Value,
    metrics: &[Value],
    base_dir: &Path,
    library: Option<&Path>,
) -> Result<Vec<crate::measure::MetricValue>, Message> {
    let list = |e: Vec<Message>| msg!(plan_errors, errors = e);
    let metrics = crate::measure::parse(metrics).map_err(list)?;
    let p = parse(plan).map_err(|i| i.message)?;
    let sim = Simulator::new(&p).map_err(|e| e.message())?;
    let m = crate::measure::Measurement::new(&p, &sim, metrics).map_err(list)?;
    let data = batch::load_series(&p, base_dir, library).map_err(|e| e.message())?;
    let paths = batch::path_source(&p, &sim, data.as_ref()).map_err(|e| e.message())?;
    m.run(&sim, &paths).map_err(|e| e.message())
}

/// #207: Result of [`validate`] in the fixed format of the command line (`validate --json`).
pub fn validate_report(plan: &Value) -> crate::report::ValidateReport {
    crate::report::validate(validate(plan))
}

/// #207/AK2, AK6, AK7: Sets values by field path (`path[@time]=value`). Path, type and point in time are checked here;
/// on any error the result is the list of messages and nothing is changed.
pub fn set_fields(plan: &Value, assignments: &[String]) -> Result<Value, Vec<Message>> {
    crate::fieldpath::set(plan, assignments)
}

/// #207/AK4: Differences between two plans: field path, old and new value.
pub fn diff_plans(a: &Value, b: &Value) -> Vec<crate::fieldpath::Change> {
    crate::fieldpath::diff(a, b)
}

/// #209: Reads a saved result, a run or a list of results; an error in the form as a message.
fn read<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, Message> {
    serde_json::from_value(value.clone()).map_err(|e| msg!(raw_error, detail = e.to_string()))
}

/// #209/AK1: Yearly values of a run (a `SimResult` as in `single` or `batch.details`), nominal and real.
pub fn yearly(run: &Value) -> Result<crate::digest::Yearly, Message> {
    Ok(crate::digest::yearly(&read(run)?))
}

/// #209/AK1: Digest of a result (`{single}` or `{batch}` as [`run`] returns it): key figures and the verdict (result in
/// words as a category with its values). `null` for a result without a run.
pub fn digest(result: &Value) -> Result<Option<crate::digest::Digest>, Message> {
    Ok(crate::digest::digest(&read(result)?))
}

/// #209/AK1: Comparison of several results (`[{result, plan}]`): key figures side by side, percentiles and ages at
/// depletion of all results, differences of the plans against the first.
pub fn compare(items: &Value) -> Result<crate::digest::Comparison, Message> {
    Ok(crate::digest::compare(&read::<Vec<crate::digest::CompareInput>>(
        items,
    )?))
}

/// #216: Computes an experiment (changes, variations, metrics, constraints, objective) on a plan; see
/// [`crate::experiment`]. The main tool of the MCP server later (#210–#212).
pub fn evaluate(
    plan: &Value,
    experiment: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> crate::experiment::EvaluateOut {
    crate::experiment::evaluate(plan, experiment, base_dir, library)
}

/// #219: Catalog for AIs: fields, forms, state variables, metric building blocks, examples, measured microseconds per
/// run (on `plan`, otherwise on the example plan) and limits; all sections or one. See [`crate::describe`]; later a
/// tool of the MCP server (#210).
pub fn describe(
    section: Option<crate::describe::Section>,
    plan: Option<&Value>,
    base_dir: &Path,
    library: Option<&Path>,
    language: &str,
) -> crate::describe::Catalog {
    crate::describe::describe(section, plan, base_dir, library, language)
}

#[cfg(test)]
mod tests;
