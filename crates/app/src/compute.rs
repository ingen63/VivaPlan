//! Commands of the engine: simulation, preview, optimization, catalogs, progress and cancelling.

use super::*;

/// Computing time per run, for the duration estimate of scenarios and optimization.
#[tauri::command]
pub(crate) async fn bench_plan<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
) -> Result<api::BenchOut, CmdError> {
    let lib = library_dir(&app).ok();
    api::bench(&plan, &base_dir(path.as_deref()), lib.as_deref()).map_err(CmdError::from)
}

/// State of a calculation (simulation or optimization); without an id the one started last.
#[tauri::command]
pub(crate) fn progress_get(job_id: Option<u64>) -> engine::progress::Progress {
    match job_id {
        Some(id) => engine::progress::snapshot_of(id),
        None => engine::progress::snapshot(),
    }
}

/// Cancels a calculation (with an id only that one, otherwise all running ones).
#[tauri::command]
pub(crate) fn cancel_job(job_id: Option<u64>) {
    match job_id {
        Some(id) => {
            engine::progress::cancel_job(id);
        }
        None => engine::progress::cancel(),
    }
}

/// Parameters of the strategies with default ranges and the values of the plan.
#[tauri::command]
pub(crate) fn opt_params(plan: Value) -> Vec<engine::optimize::CatalogStrategy> {
    api::opt_params(&plan)
}

#[tauri::command]
pub(crate) fn example_plan() -> Value {
    api::example_plan()
}

/// #269/AK1: empty plan for «Neu», starting in `start` (YYYY-MM, the current month of the user interface).
#[tauri::command]
pub(crate) fn blank_plan(start: Option<String>) -> Result<Value, CmdError> {
    Ok(engine::dispatch::call(
        "blank_plan",
        &serde_json::json!({ "start": start }),
        Path::new(""),
        Path::new(""),
    )?)
}

/// #138: templates of the property gains tax.
#[tauri::command]
pub(crate) fn gain_templates() -> Value {
    api::gain_templates()
}

/// #396: defaults of the settings and of the results of the optimization.
#[tauri::command]
pub(crate) fn defaults() -> engine::settings::Defaults {
    api::defaults()
}

/// #63: cantons and municipalities of the tax data file.
#[tauri::command]
pub(crate) fn tax_locations() -> engine::taxdata::LocationsOut {
    api::tax_locations()
}

/// #435: with the series of the plan (folder of the project file `path`, data library).
#[tauri::command]
pub(crate) fn validate<R: Runtime>(app: AppHandle<R>, plan: Value, path: Option<String>) -> Vec<Issue> {
    let lib = library_dir(&app).ok();
    api::validate_with_data(&plan, &base_dir(path.as_deref()), lib.as_deref())
}

/// Brings an older plan up to date when loading (#52, #51).
#[tauri::command]
pub(crate) fn upgrade_plan(plan: Value) -> api::UpgradeOut {
    api::upgrade_plan(&plan)
}

/// #274: Deductions from the last tax bill.
#[tauri::command]
pub(crate) fn tax_bill(plan: Value, bill: Value) -> engine::taxbill::TaxBillOut {
    engine::taxbill::tax_bill(&plan, &bill)
}

#[tauri::command]
pub(crate) async fn preview<R: Runtime>(app: AppHandle<R>, plan: Value, path: Option<String>) -> api::PreviewOut {
    let lib = library_dir(&app).ok();
    api::preview(&plan, &base_dir(path.as_deref()), lib.as_deref())
}

/// #335: amount per month with the estimated taxes per row of the spending.
#[tauri::command]
pub(crate) async fn spending_taxes<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
) -> Vec<engine::spendtax::SpendingTax> {
    let lib = library_dir(&app).ok();
    api::spending_taxes(&plan, &base_dir(path.as_deref()), lib.as_deref())
}

#[tauri::command]
pub(crate) async fn run_simulation<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    path: Option<String>,
    job_id: Option<u64>,
) -> api::RunOut {
    let lib = library_dir(&app).ok();
    api::run_as(job_id, &plan, &base_dir(path.as_deref()), lib.as_deref())
}

#[tauri::command]
pub(crate) async fn rerun_paths<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    picks: Vec<(u32, usize)>,
    path: Option<String>,
) -> api::RerunOut {
    let lib = library_dir(&app).ok();
    api::rerun_paths(&plan, &picks, &base_dir(path.as_deref()), lib.as_deref())
}

/// #209: Yearly values of a run (nominal and real).
#[tauri::command]
pub(crate) fn yearly(run: Value) -> Result<engine::digest::Yearly, CmdError> {
    Ok(api::yearly(&run)?)
}

/// #209: Digest of a result: key figures and verdict.
#[tauri::command]
pub(crate) fn digest(result: Value) -> Result<Option<engine::digest::Digest>, CmdError> {
    Ok(api::digest(&result)?)
}

/// #209: Comparison of saved results.
#[tauri::command]
pub(crate) fn compare_results(items: Value) -> Result<engine::digest::Comparison, CmdError> {
    Ok(api::compare(&items)?)
}

#[tauri::command]
pub(crate) async fn optimize<R: Runtime>(
    app: AppHandle<R>,
    plan: Value,
    mut request: Value,
    path: Option<String>,
    job_id: Option<u64>,
) -> Result<engine::optimize::Report, CmdError> {
    let lib = library_dir(&app).ok();
    if let (Some(id), Some(obj)) = (job_id, request.as_object_mut()) {
        obj.insert("jobId".into(), id.into());
    }
    api::optimize(&plan, &request, &base_dir(path.as_deref()), lib.as_deref()).map_err(CmdError::from)
}

#[tauri::command]
pub(crate) fn series_info<R: Runtime>(
    app: AppHandle<R>,
    path: String,
    plan_path: Option<String>,
    inflation_from: Option<f64>,
) -> Result<engine::library::SeriesInfo, CmdError> {
    let lib = library_dir(&app).ok();
    // #279: first year of the inflation in the parametric model from the settings
    let from = engine::settings::Limits {
        inflation_from: inflation_from.unwrap_or(engine::settings::DEFAULT_INFLATION_FROM),
        ..Default::default()
    }
    .inflation_from_year();
    api::series_info(&path, &base_dir(plan_path.as_deref()), lib.as_deref(), from).map_err(CmdError::from)
}
