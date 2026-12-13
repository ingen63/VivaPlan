//! #216: The experiment as JSON: changes, space of variations, metrics, constraints, objective, search and
//! budget, and its JSON schema (#401: module of `experiment`).

use super::*;

/// An experiment on a plan. Field paths as in `vivaplan set` (#207): `wealth.stockShare`, with a point in time
/// `wealth.stockShare@retire`, `@age:70` or `@2035-01`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Experiment {
    /// Changes for all variants: field path → value.
    #[serde(default)]
    pub set: BTreeMap<String, Value>,
    /// Variations, combined each with each. The members of a group are not combined with each other.
    #[serde(default)]
    pub vary: Vec<Variation>,
    /// Metrics, each with a `name`. Metrics of the measurement layer; constraints and objective use the `name`.
    #[serde(default)]
    pub metrics: Vec<Metric>,
    /// #440: Each {metric, op, value}, op le, lt, ge or gt. A variant is feasible if it meets all of
    /// them; the search adds the margin of `budget`.
    #[serde(default)]
    pub constraints: Vec<Constraint>,
    /// Optional; without it all variants, no ranking. Without an objective all variants are listed (no ranking and
    /// no confirmation).
    #[serde(default)]
    pub objective: Option<ExperimentObjective>,
    /// #440: Method grid, pattern or cma, with settings. `pattern` and `cma` search within the
    /// ranges and simplexes, per combination of the other values.
    #[serde(default)]
    pub search: ExperimentSearch,
    #[serde(default)]
    pub budget: ExperimentBudget,
    /// Compute even if the estimated duration is 60 s or more.
    #[serde(default)]
    pub confirm: bool,
}

/// A variation: a field path with a list of values, a range or a coupling, a group, or weights on a simplex.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Variation {
    /// Field path, with a point in time if needed (not with `group`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Values as a list (numbers, texts, objects).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<Value>>,
    /// Range [from, to, step]; the grid takes from, from + step, … up to to; the pattern search the interval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 3]>,
    /// Coupled value: the value of this set or varied field path plus `offset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<f64>,
    /// Group: alternatives that are not combined with each other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Vec<GroupMember>>,
    /// #326: Weights on a simplex: field paths whose values add up to `total` (without `path`). The grid takes all
    /// combinations of multiples of `step`; the searches stay on the simplex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simplex: Option<Vec<String>>,
    /// Sum of the weights of `simplex` (default 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<f64>,
    /// Step of the weights of `simplex` in the grid; `total` must be a multiple of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
}

/// A member of a group: its own changes and variations.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupMember {
    #[serde(default)]
    pub set: BTreeMap<String, Value>,
    #[serde(default)]
    pub vary: Vec<Variation>,
}

/// Constraint on a metric: `{"metric": "ruin", "op": "le", "value": 0.02}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Constraint {
    /// Name of a metric.
    pub metric: String,
    pub op: Op,
    pub value: f64,
}

/// Objective: exactly one of `maximize`, `minimize` (name of a metric), `weighted` (maximize the weighted sum; a
/// negative weight counts against) or `score` (the objective of the optimization).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExperimentObjective {
    /// #440: Maximize this metric. The value is the `name` of a metric.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximize: Option<String>,
    /// #440: Minimize this metric. The value is the `name` of a metric.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimize: Option<String>,
    /// #440: Maximize the weighted sum. The sum of the metrics times their weights; a negative weight counts against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weighted: Option<Vec<Weight>>,
    /// #440: Maximize the score of optimize. The score of the optimization: consumption from retirement, risk of
    /// ruin and fluctuation as in `vivaplan optimize`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<Score>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Weight {
    pub metric: String,
    pub weight: f64,
}

/// The objective of the optimization (`vivaplan optimize`), with the same defaults: its metrics and its score
/// (consumption from retirement, risk of ruin, fluctuation).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Score {
    pub max_ruin: f64,
    pub goal: crate::model::Goal,
    pub min_consumption: f64,
    pub ruin_age: Option<f64>,
    pub weight_median: f64,
    pub vol_weight: f64,
    pub max_vol: Option<f64>,
}

impl Default for Score {
    fn default() -> Self {
        let o = Objective::default();
        Score {
            max_ruin: o.max_ruin,
            goal: o.goal,
            min_consumption: o.min_consumption,
            ruin_age: o.ruin_age,
            weight_median: o.weight_median,
            vol_weight: o.vol_weight,
            max_vol: o.max_vol,
        }
    }
}

impl Score {
    pub(super) fn objective(&self) -> Objective {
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// All variants (ranges in steps).
    #[default]
    Grid,
    /// Pattern search in the ranges (as optimize). Pattern search within the ranges (as the optimization), per
    /// combination of the other values.
    Pattern,
    /// #326: CMA-ES evolution strategy in the ranges. CMA-ES (evolution strategy with an adapted covariance) within
    /// the ranges and simplexes, up to 30 continuous dimensions, per combination of the other values.
    Cma,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ExperimentSearch {
    pub method: Method,
    /// Pattern search: random starting points in addition to the plan's value and the middle.
    pub samples: usize,
    /// Pattern search: seed of the random starting points; `cma`: seed of the random samples.
    pub seed: u64,
    /// #326: `cma`: most generations (default 40).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generations: Option<usize>,
}

impl Default for ExperimentSearch {
    fn default() -> Self {
        ExperimentSearch {
            method: Method::Grid,
            samples: 30,
            seed: 1,
            generations: None,
        }
    }
}

/// Budget of the two stages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ExperimentBudget {
    /// Paths of the search (Monte Carlo; fixed paths of the plan stay as they are).
    pub paths: usize,
    /// Margin on the constraints in the search, in standard errors.
    pub margin: f64,
    /// Number of best variants confirmed.
    pub top: usize,
    /// Paths of the confirmation, with another seed than the search.
    pub confirm_paths: usize,
    /// #326: Most runs of search and confirmation (default and upper limit: the limit of the optimization).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_runs: Option<u64>,
    /// #326: Test outside the sample: search on the paths of the years before `splitYear`, confirm on the years from
    /// then on (returns from a series only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holdout: Option<Holdout>,
}

/// #326: Split of the series for the test outside the sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Holdout {
    /// First year of the confirmation; the search uses the years before it.
    pub split_year: i32,
}

/// #326: Default number of generations of `cma`.
pub const CMA_GENERATIONS: usize = 40;

/// #326: Most continuous dimensions of `cma` per branch.
pub const CMA_MAX_DIMENSIONS: usize = 30;

impl Default for ExperimentBudget {
    fn default() -> Self {
        ExperimentBudget {
            paths: 1000,
            margin: 2.0,
            top: 5,
            confirm_paths: 10_000,
            max_runs: None,
            holdout: None,
        }
    }
}

/// JSON schema of the experiment.
pub fn schema() -> &'static Value {
    static SCHEMA: OnceLock<Value> = OnceLock::new();
    SCHEMA.get_or_init(|| serde_json::to_value(schemars::schema_for!(Experiment)).expect("schema is serializable"))
}
