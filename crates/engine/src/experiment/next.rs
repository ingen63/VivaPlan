//! #327: Hints on the next step (`next` of the answer of [`super::evaluate`]): a grid that is too large → a search,
//! many continuous dimensions in the pattern search → `cma`, an own rule or many dimensions without a test outside the
//! sample → the risk of overfitting.

use super::*;

/// From this number of continuous dimensions the pattern search points to `cma`; above it the hint on overfitting.
pub const NEXT_DIMENSIONS: usize = 4;

/// Like [`evaluate`], as a computation with the id `job` (progress and cancellation). #327: with the hints on the next
/// step (`next`) whenever the experiment can be read.
pub fn evaluate_as(
    job: Option<crate::progress::JobId>,
    plan: &Value,
    experiment: &Value,
    base_dir: &Path,
    library: Option<&Path>,
) -> EvaluateOut {
    let mut out = compute_experiment(job, plan, experiment, base_dir, library);
    if let Ok(exp) = parse(experiment) {
        out.next = next_hints(plan, &exp);
    }
    out
}

/// Hints on the next step for the experiment `exp` on the plan `plan` (before `set`).
pub(super) fn next_hints(plan: &Value, exp: &Experiment) -> Vec<Message> {
    let mut out = vec![];
    let variants = count(&exp.vary);
    if exp.search.method == Method::Grid && variants > MAX_VARIANTS as u128 {
        out.push(msg!(
            experiment_next_search,
            variants = variants.min(i64::MAX as u128) as u64
        ));
    }
    let branches = expand(&exp.vary, false);
    let continuous = branches.iter().map(|b| b.bounds().len()).max().unwrap_or(0);
    if exp.search.method == Method::Pattern && continuous > NEXT_DIMENSIONS {
        out.push(msg!(experiment_next_cma, count = continuous));
    }
    let dimensions = branches
        .iter()
        .map(|b| b.bounds().len() + b.grid.len())
        .max()
        .unwrap_or(0);
    let varied = variants > 1 || continuous > 0;
    let own = is_custom(plan.pointer("/withdrawal/strategy")) || own_rule(&exp.set, &exp.vary);
    if exp.budget.holdout.is_none() && varied && (own || dimensions > NEXT_DIMENSIONS) {
        out.push(msg!(experiment_next_holdout));
    }
    out
}

fn is_custom(strategy: Option<&Value>) -> bool {
    strategy.and_then(Value::as_str) == Some("custom")
}

/// The changes `set` or the variations `vary` choose the own rule or vary it.
fn own_rule(set: &BTreeMap<String, Value>, vary: &[Variation]) -> bool {
    let custom_path = |p: &str| p.starts_with("withdrawal.custom");
    is_custom(set.get("withdrawal.strategy"))
        || set.keys().any(|k| custom_path(k))
        || vary.iter().any(|v| {
            v.path.as_deref().is_some_and(custom_path)
                || v.simplex.iter().flatten().any(|p| custom_path(p))
                || v.values.iter().flatten().any(|x| x.as_str() == Some("custom"))
                || v.group.iter().flatten().any(|m| own_rule(&m.set, &m.vary))
        })
}

#[cfg(test)]
mod tests;
