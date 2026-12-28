//! #142: Dispatcher of the compute commands with the arguments as the user interface sends them (`crates/app/ui/api.js`).
//!
//! The development server (`vivaplan ui-dev`, basis of the user interface tests) answers `/api/<command>` with it. The
//! desktop app has its own Tauri commands; the contract test in `crates/app/src/main.rs` sends every entry of the table
//! `crates/app/ipc-commands.json` through the Tauri IPC and through [`call`] and requires the same answer.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Value};

use crate::parts::Runs;
use crate::{api, progress};

/// All commands that [`call`] answers. Commands with a file dialog, settings or windows exist only in the
/// desktop app.
pub const COMMANDS: &[&str] = &[
    "app_info",
    "bench_plan",
    "progress_get",
    "cancel_job",
    "opt_params",
    "example_plan",
    "blank_plan",
    "gain_templates",
    "defaults",
    "tax_locations",
    "tax_bill",
    "validate",
    "upgrade_plan",
    "preview",
    "spending_taxes",
    "run_simulation",
    "rerun_paths",
    "series_info",
    "optimize",
    "library_list",
    "yearly",
    "digest",
    "compare_results",
];

/// Folder of a file in the argument `key` (project file of the plan); if not given, `fallback`.
fn dir_of(args: &Value, key: &str, fallback: &Path) -> PathBuf {
    args.get(key)
        .and_then(Value::as_str)
        .and_then(|p| Path::new(p).parent().map(Path::to_path_buf))
        .unwrap_or_else(|| fallback.to_path_buf())
}

/// #269: Start month of a new plan (`start`, YYYY-MM); without it the current month.
fn start_month(args: &Value) -> Result<crate::time::YearMonth, crate::message::Message> {
    match args.get("start").and_then(Value::as_str) {
        Some(s) => s.parse().map_err(|e: String| msg!(raw_error, detail = e)),
        None => Ok(api::current_month()),
    }
}

/// Id of the computation (`jobId`) that the user interface passes at the start.
fn job_id(args: &Value) -> Option<u64> {
    args.get("jobId").and_then(Value::as_u64)
}

/// #221: serde_json would write NaN and ∞ as `null`; a result with such a number is an error that names the field.
fn to(v: &impl Serialize) -> Result<Value, crate::message::Message> {
    if let Some(field) = crate::finite::first_non_finite(v) {
        return Err(msg!(result_not_finite, field = field));
    }
    Ok(serde_json::to_value(v).expect("serialisierbar"))
}

/// Answers a compute command. `library` is the data library, `fallback` the folder for relative paths if
/// the plan has not been saved yet (desktop app: user folder, development server: working directory).
/// #171: An error is a message (code, parameters, German text) like the errors of the desktop app.
pub fn call(cmd: &str, args: &Value, library: &Path, fallback: &Path) -> Result<Value, crate::message::Message> {
    call_with(cmd, args, library, fallback, &mut Runs::Whole)
}

/// #497: [`call`] with the runs from `runs` (whole, one part or merged; see [`crate::parts`]).
#[allow(
    clippy::too_many_lines,
    reason = "dispatcher: one arm per compute command of the user interface"
)]
pub(crate) fn call_with(
    cmd: &str,
    args: &Value,
    library: &Path,
    fallback: &Path,
    runs: &mut Runs,
) -> Result<Value, crate::message::Message> {
    let plan = args.get("plan").cloned().unwrap_or(Value::Null);
    let base = || dir_of(args, "path", fallback);
    let lib = Some(library);
    Ok(match cmd {
        "app_info" => {
            json!({ "version": env!("CARGO_PKG_VERSION"), "buildEpoch": null, "cliPath": null, "planDir": null })
        }
        "bench_plan" => to(&api::bench(&plan, &base(), lib)?)?,
        "progress_get" => to(&match job_id(args) {
            Some(id) => progress::snapshot_of(id),
            None => progress::snapshot(),
        })?,
        "cancel_job" => {
            match job_id(args) {
                Some(id) => {
                    progress::cancel_job(id);
                }
                None => progress::cancel(),
            }
            Value::Null
        }
        "opt_params" => to(&api::opt_params(&plan))?,
        "example_plan" => api::example_plan(),
        // #269/AK1: «Neu»; `start` (YYYY-MM) is the current month of the user interface, without it the current month
        "blank_plan" => api::blank_plan(start_month(args)?),
        "gain_templates" => api::gain_templates(),
        "defaults" => to(&api::defaults())?,
        "tax_locations" => to(&api::tax_locations())?,
        "validate" => to(&api::validate_with_data(&plan, &base(), lib))?,
        "upgrade_plan" => to(&api::upgrade_plan_with(&plan, crate::library::no_folder(library)))?,
        "tax_bill" => to(&crate::taxbill::tax_bill(
            &plan,
            args.get("bill").unwrap_or(&Value::Null),
        ))?,
        "preview" => to(&api::preview(&plan, &base(), lib))?,
        "spending_taxes" => to(&api::spending_taxes(&plan, &base(), lib))?,
        "run_simulation" => to(&api::run_with(runs, job_id(args), &plan, &base(), lib))?,
        "rerun_paths" => {
            let picks: Vec<(u32, usize)> = serde_json::from_value(args.get("picks").cloned().unwrap_or_default())
                .map_err(|e| msg!(raw_error, detail = e.to_string()))?;
            to(&api::rerun_paths(&plan, &picks, &base(), lib))?
        }
        "series_info" => {
            let p = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| msg!(path_missing))?;
            // #142: like the desktop app, relative to the folder of the project file (`planPath`)
            // #279: first year of the inflation in the parametric model from the settings
            let from = args
                .get("inflationFrom")
                .and_then(Value::as_f64)
                .map(|y| crate::settings::Limits {
                    inflation_from: y,
                    ..Default::default()
                })
                .unwrap_or_default()
                .inflation_from_year();
            to(&api::series_info(p, &dir_of(args, "planPath", fallback), lib, from).map_err(|e| e.message())?)?
        }
        "optimize" => {
            let mut req = args.get("request").cloned().unwrap_or(json!({}));
            if let (Some(id), Some(obj)) = (job_id(args), req.as_object_mut()) {
                obj.insert("jobId".into(), id.into());
            }
            to(&api::optimize_with(runs, &plan, &req, &base(), lib).map_err(|e| e.message())?)?
        }
        "library_list" => to(&api::library_list(library).map_err(|e| e.message())?)?,
        // #209: evaluation of results the user interface holds (no plan, no computation of runs)
        "yearly" => to(&api::yearly(args.get("run").unwrap_or(&Value::Null))?)?,
        "digest" => to(&api::digest(args.get("result").unwrap_or(&Value::Null))?)?,
        "compare_results" => to(&api::compare(args.get("items").unwrap_or(&Value::Null))?)?,
        _ => return Err(msg!(command_desktop_only, cmd = cmd)),
    })
}

#[cfg(test)]
mod tests;
