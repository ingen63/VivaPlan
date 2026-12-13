//! #446/AK3: With «Alle historischen Startzeitpunkte» (`rolling`) the answer of `simulation_run` names the number of
//! runs and the common period of the series it used, as the app shows them below the choice; with few runs a note that
//! the runs overlap strongly.

use std::path::Path;

use serde_json::{json, Value};

use super::session::dispatch;
use super::tools::month;

/// From this number of runs on there is no note about the overlap.
pub(crate) const FEW_RUNS: u64 = 50;

/// Reference of the series as the app passes it to `series_info`: the file, or the investment strategy.
fn series_ref(plan: &Value) -> Option<String> {
    match plan["returns"]["series"].as_str() {
        Some(s) if !s.is_empty() => Some(s.to_string()),
        _ => plan["returns"]
            .get("strategy")
            .filter(|s| s.is_object())
            .map(|s| format!("strategy:{s}")),
    }
}

/// Number of runs of the result: of the several runs, otherwise of the first variation.
fn runs(run: &Value) -> Option<u64> {
    run["batch"]["summary"]["runs"]
        .as_u64()
        .or_else(|| run["scenarios"]["results"][0]["runs"].as_u64())
}

/// Runs and period for the answer; `None` unless the plan uses `rolling` (or without series or runs).
pub(crate) fn info(library: Option<&Path>, plan: &Value, file: Option<&Path>, run: &Value) -> Option<Value> {
    if plan["returns"]["source"] != "rolling" {
        return None;
    }
    let args = json!({ "path": series_ref(plan)?, "planPath": file.map(|f| f.display().to_string()) });
    // without `file`: the wrapper would put the project file into `path`, which is the series here
    let series = dispatch(library, "series_info", &args, None).ok()?;
    Some(note(runs(run)?, &series["first"], &series["last"]))
}

/// The answer for `runs` runs over the common period `first` to `last` of the series (`YYYY-MM`).
pub(crate) fn note(runs: u64, first: &Value, last: &Value) -> Value {
    let (from, to) = (month(first), month(last));
    let mut out = json!({
        "runs": runs,
        "period": { "from": from, "to": to },
        "text": format!(
            "{runs} runs, one for every historical start that covers the whole plan within the common period of the \
             series from {from} to {to}."
        ),
    });
    if runs < FEW_RUNS {
        out["overlap"] = json!(format!(
            "Fewer than {FEW_RUNS} runs: the runs overlap strongly (neighbouring starts share almost all years), so they \
             are not independent and the success rate rests on few distinct historical periods."
        ));
    }
    out
}

#[cfg(test)]
mod tests;
