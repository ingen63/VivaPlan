//! #216: The result of an experiment: status, estimate, ranked variants with their figures (#401: module of
//! `experiment`).

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// The experiment or the plan has errors; nothing was computed.
    Invalid,
    /// Estimated 60 s or more: computed only when called again with `"confirm": true`.
    NeedsConfirmation,
    Done,
    Cancelled,
    /// Computing failed (message in `errors`).
    Failed,
}

/// Answer of [`evaluate`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluateOut {
    pub status: Status,
    pub errors: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ExperimentResult>,
    /// #327: Hints on the next step: another search, a test outside the sample.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<Message>,
}

/// Estimate before the start.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate {
    /// Variants of the search (pattern search: expected evaluations).
    pub variants: usize,
    /// Runs of search and confirmation.
    pub runs: u64,
    /// Estimated seconds (`None` with `confirm`: not measured).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_per_run: Option<f64>,
    pub cores: usize,
}

/// A value of the variant: field path and value.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Setting {
    pub path: String,
    pub value: Value,
}

/// A metric of a variant (compact: without its definition).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Figure {
    pub name: String,
    pub value: Option<f64>,
    /// Standard error of a probability or a mean.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub std_error: Option<f64>,
}

/// Values of a variant on one set of paths.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evaluation {
    /// Value of the objective (`None` without an objective).
    pub objective: Option<f64>,
    /// Constraints met (in the search with the margin, in the confirmation without).
    pub feasible: bool,
    pub figures: Vec<Figure>,
    /// With the objective `score`: the metrics of the optimization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optimization: Option<optimize::Metrics>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ranked {
    pub rank: usize,
    pub settings: Vec<Setting>,
    /// On the search paths.
    pub search: Evaluation,
    /// On the independent confirmation paths (`None` without an objective).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<Evaluation>,
}

/// Paths and seeds of both stages.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathsInfo {
    pub source: String,
    pub search: usize,
    pub confirm: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_seed: Option<u64>,
    /// The confirmation runs on other paths than the search.
    pub independent: bool,
    /// #326: Split year of the test outside the sample: search on the years before it, confirmation from it on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdout: Option<i32>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExperimentResult {
    pub method: Method,
    /// Variants evaluated in the search.
    pub variants: usize,
    /// The best `top` variants, best first (with an objective).
    pub ranking: Vec<Ranked>,
    /// Without an objective: the variants in their order (at most [`MAX_LISTED`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub listed: Vec<Ranked>,
    #[serde(skip_serializing_if = "is_zero")]
    pub omitted: usize,
    /// Hints, e.g. the best value at the edge of the grid.
    pub hints: Vec<Message>,
    pub paths: PathsInfo,
    /// The complete experiment with all defaults.
    pub experiment: Experiment,
    /// Version of the engine.
    pub version: String,
    pub elapsed_ms: f64,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}
