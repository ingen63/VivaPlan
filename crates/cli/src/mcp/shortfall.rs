//! #406/AK3: The uncovered shortfall in the answers of the MCP server. Once the liquid wealth is depleted the engine
//! computes on with negative wealth; the answers name the amount below 0 as «uncovered shortfall» (positive), the term
//! of the app («ungedeckter Fehlbetrag»), so that it does not read like debt.

use serde_json::Value;

/// The term of the answers.
pub(crate) const TERM: &str = "uncovered shortfall";

/// Quantities of a metric that are wealth (negative = shortfall).
const WEALTH: [&str; 5] = ["cash", "stocks", "bonds", "liquid", "total"];

/// Sentence for the verdict of a digest: the shortfall at the end of the run of the median (single run: the run).
pub(crate) fn verdict(digest: &Value, money: impl Fn(&Value) -> String, currency: &str) -> Option<String> {
    let end = digest["endWealth"].as_array()?.iter().find(|e| e["percent"] == 50)?;
    let nominal = end.get("shortfallNominal")?;
    let real = end.get("shortfallReal").unwrap_or(&Value::Null);
    let whose = if digest["runs"].as_u64().unwrap_or(1) > 1 {
        "In the median run, at"
    } else {
        "At"
    };
    Some(format!(
        "{whose} the end of the plan the {TERM} is {currency} {} nominal ({currency} {} in today's purchasing power).",
        money(nominal),
        money(real)
    ))
}

/// Note for the summary when an end wealth of the digest is negative.
pub(crate) fn summary_note(digest: &Value) -> Option<String> {
    let any = digest["endWealth"]
        .as_array()?
        .iter()
        .any(|e| e.get("shortfallNominal").is_some() || e.get("shortfallReal").is_some());
    any.then(|| {
        format!(
            "A negative endWealth is an {TERM} (shortfallNominal, shortfallReal, positive): the liquid wealth is \
             depleted and the spending since then is not financed; it is not debt. The percentiles stay ordered by \
             the end wealth."
        )
    })
}

/// Note for the yearly values when a row has a shortfall.
pub(crate) fn yearly_note(rows: &[Value]) -> Option<String> {
    rows.iter()
        .any(|r| r["shortfall"].as_f64().is_some_and(|v| v > 0.0))
        .then(|| {
            format!(
            "Column shortfall: {TERM} at the end of the year, the cumulated amount the liquid wealth lacks since it \
             was depleted (positive); liquid and total stay below 0 by this amount in the computation, it is not debt."
        )
        })
}

/// Hint for an experiment (`evaluate`) when a metric of wealth has a negative value.
pub(crate) fn evaluate_hint(result: &Value) -> Option<String> {
    let names: Vec<String> = result["experiment"]["metrics"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, m)| m["quantity"].as_str().is_some_and(|q| WEALTH.contains(&q)))
        .map(|(i, m)| m["name"].as_str().map_or_else(|| format!("#{}", i + 1), str::to_string))
        .collect();
    let negative = |e: &Value| {
        e["figures"].as_array().into_iter().flatten().any(|f| {
            f["name"].as_str().is_some_and(|n| names.iter().any(|x| x == n))
                && f["value"].as_f64().is_some_and(|v| v < 0.0)
        })
    };
    let found = ["ranking", "listed"]
        .iter()
        .flat_map(|k| result[*k].as_array().into_iter().flatten())
        .any(|r| negative(&r["search"]) || negative(&r["confirm"]));
    found.then(|| {
        format!(
            "Negative values of the wealth metrics ({}) are an {TERM}: the liquid wealth is depleted and the spending \
             since then is not financed; it is not debt.",
            names.join(", ")
        )
    })
}

#[cfg(test)]
mod tests;
