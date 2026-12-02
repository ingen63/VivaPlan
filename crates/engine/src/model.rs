//! The data model of a plan (project file `.vplan`, JSON).
//!
//! Amounts are monthly, rates annual as decimals (0.05 = 5 %), unless noted otherwise.
//!
//! #398: Here the plan as a whole (`Plan`, format, goal, optimizer settings, project, series, scenarios); one module
//! per area under `model/`, re-exported so that every path `model::…` stays the same: `household` (persons,
//! milestones, pension fund, AHV, income and spending), `wealth` (wealth and returns), `withdrawal` (strategies),
//! `taxes` (taxes and deductions), `real_estate` (properties and mortgages), `pillar3a` (pillar 3a).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::time::{TimeRef, YearMonth};

mod household;
mod pillar3a;
mod real_estate;
mod taxes;
mod wealth;
mod withdrawal;

pub use household::*;
pub use pillar3a::*;
pub use real_estate::*;
pub use taxes::*;
pub use wealth::*;
pub use withdrawal::*;

pub const FORMAT: &str = "vivaplan/1";
/// legacy: RetirementPlanner – identifier of older files; valid when reading, [`FORMAT`] is written.
pub const LEGACY_FORMAT: &str = "pensionsplaner/1";

fn default_format() -> String {
    FORMAT.to_string()
}

/// #144: Message for a format identifier this version does not know (the same text as `unknownFormatText` in
/// `crates/app/ui/util.js`).
pub fn unknown_format(format: &str) -> crate::message::Message {
    msg!(format_unknown, format = format)
}

/// #144: Checks the format identifier of a plan. Valid are [`FORMAT`], [`LEGACY_FORMAT`] and no identifier; any other
/// comes from a newer version (or is not a plan) and is rejected.
pub fn check_format(plan: &serde_json::Value) -> Result<(), crate::Error> {
    match plan.get("format") {
        None => Ok(()),
        Some(serde_json::Value::String(f)) if f == FORMAT || f == LEGACY_FORMAT => Ok(()),
        Some(serde_json::Value::String(f)) => Err(crate::Error::Invalid(unknown_format(f))),
        Some(other) => Err(crate::Error::Invalid(unknown_format(&other.to_string()))),
    }
}
fn one() -> f64 {
    1.0
}
fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    #[serde(default = "default_format")]
    pub format: String,
    pub project: Project,
    pub household: Household,
    pub milestones: Vec<Milestone>,
    pub pension: Pension,
    /// Second person (double income): own income, pension fund and AHV.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner: Option<Partner>,
    pub flows: Flows,
    pub wealth: Wealth,
    pub returns: Returns,
    #[serde(default)]
    pub withdrawal: Withdrawal,
    pub taxes: Taxes,
    #[serde(default)]
    pub realestate: RealEstate,
    #[serde(default)]
    pub scenarios: Scenarios,
    /// Saved settings of the optimization (user interface and `optimize`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimization: Option<OptimizerSettings>,
    /// Pillar 3a, at most one account per person (#52).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pillar3a: Vec<Pillar3aAccount>,
    /// #306: Amounts follow inflation as in reality: every amount that grows with inflation in reality is in prices
    /// of the simulation start, a missing inflation flag means «with inflation», and a flag `false` is an exception
    /// «nominal, without inflation» (see [`crate::indexation`]). New plans and plans brought up to date by
    /// [`crate::upgrade`] have it. Missing (older plans): every flag keeps its earlier default.
    #[serde(default, skip_serializing_if = "is_false")]
    pub indexed_by_default: bool,
    /// Application-wide limits from the settings (#25). The user interface passes them with every call; they
    /// do not belong to the plan and are never saved. If they are missing, the default values apply.
    #[serde(default, skip_serializing)]
    #[schemars(skip)]
    pub limits: crate::settings::Limits,
}

/// Goal of the optimization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Goal {
    /// Goal 1: consumption with a limited risk of ruin.
    #[default]
    Consumption,
    /// Goal 2: no emergency sale of properties, i.e. as few unplanned sales (emergency sales) as possible.
    KeepProperty,
}

/// #197: Which property setting the optimization and the comparison of strategies use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum PropertyMode {
    /// As in the plan (switch «Immobilien nie verkaufen» as set there).
    #[default]
    Planned,
    /// With the switch «Immobilien nie verkaufen» on (#196).
    NeverSell,
    /// Every strategy twice: as planned and with «Immobilien nie verkaufen».
    Both,
}

impl PropertyMode {
    fn is_planned(&self) -> bool {
        *self == PropertyMode::Planned
    }
}

/// Settings of the optimization. Shares as numbers (0.05 = 5 %); `strategies` empty = all.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct OptimizerSettings {
    /// Highest allowed probability of ruin.
    pub max_ruin: f64,
    /// Goal of the optimization (default: consumption).
    pub goal: Goal,
    /// Goal «Kein Notverkauf von Immobilien»: the median annual consumption is at least this share of the planned spending.
    pub min_consumption: f64,
    /// Ruin counts only up to this age of the main person (`None` = until the end of the simulation).
    pub ruin_age: Option<f64>,
    /// Weight of the median in the consumption goal (0 to 1); the rest goes to the 10 % percentile.
    pub weight_median: f64,
    /// Penalty for the fluctuation of consumption.
    pub vol_weight: f64,
    /// Highest allowed fluctuation (`None` = no limit).
    pub max_vol: Option<f64>,
    /// Paths of the search and of the check, random starting points per strategy.
    pub paths: usize,
    pub check_paths: usize,
    pub samples: usize,
    /// Keys of the strategies (`guardrails`, `vpw` …).
    pub strategies: Vec<String>,
    /// Ranges of the parameters per strategy (key of the strategy, then of the parameter).
    /// Without an entry the default ranges apply.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ranges: std::collections::BTreeMap<String, std::collections::BTreeMap<String, ParamRange>>,
    /// #197: Property setting of the runs (as planned, never sell, both); not written if «as planned».
    #[serde(skip_serializing_if = "PropertyMode::is_planned")]
    pub property: PropertyMode,
}

/// Range of a parameter in the optimization, in the parameter's unit
/// (years in years, shares as numbers: 0.05 = 5 %).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct ParamRange {
    /// The parameter stays at the plan's value and is not varied.
    pub fixed: Option<bool>,
    /// Lower and upper limit of the search; if not given, the default range.
    pub lo: Option<f64>,
    pub hi: Option<f64>,
}

impl Default for OptimizerSettings {
    fn default() -> Self {
        OptimizerSettings {
            max_ruin: 0.05,
            goal: Goal::Consumption,
            min_consumption: 0.9,
            ruin_age: None,
            weight_median: 0.5,
            vol_weight: 1.0,
            max_vol: None,
            paths: 5000,
            check_paths: 10_000,
            samples: 30,
            strategies: vec![],
            ranges: Default::default(),
            property: PropertyMode::Planned,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub name: String,
    #[serde(default = "default_currency")]
    pub currency: String,
}
fn default_currency() -> String {
    "CHF".into()
}

/// A value that is constant or changes from certain points in time.
/// A plain number counts as a constant value.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Series {
    Number(f64),
    Def(SeriesDef),
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum SeriesDef {
    Const {
        value: f64,
    },
    /// Steps: every row applies from its point in time on, 0 before the first row.
    Timed {
        rows: Vec<SeriesRow>,
    },
    /// #217: straight line from `start` to `end`; the start value before it, the end value after it.
    Linear {
        start: SeriesPoint,
        end: SeriesPoint,
    },
    /// #217: support points by age, date or milestone; in between linear or as steps, the first value before the
    /// first point, the last value after the last point.
    Table {
        #[serde(default)]
        interpolation: Interpolation,
        points: Vec<SeriesPoint>,
    },
    /// #217: base value times a course of factors (for example spending 100 % up to 80, 80 % after it).
    Factor {
        base: f64,
        factor: Box<Series>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SeriesRow {
    pub from: TimeRef,
    pub value: f64,
}

/// #217: support point of a course: a point in time (`at`: date `YYYY-MM` or milestone) or an age (`age`, decimal
/// years, of `person`; the first person if missing), exactly one of the two.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SeriesPoint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<TimeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    pub value: f64,
}

/// #217: values between the support points of a table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Interpolation {
    #[default]
    Linear,
    Step,
}

impl Default for Series {
    fn default() -> Self {
        Series::Number(0.0)
    }
}

/// A parameter that is either a course over time or a characteristic curve over a state variable (#218).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum StateSeries {
    Curve(StateCurve),
    Series(Series),
}

impl StateSeries {
    /// The course over time (`None` for a characteristic curve).
    pub fn as_series(&self) -> Option<&Series> {
        match self {
            StateSeries::Series(s) => Some(s),
            StateSeries::Curve(_) => None,
        }
    }
}

impl From<Series> for StateSeries {
    fn from(s: Series) -> Self {
        StateSeries::Series(s)
    }
}

/// Characteristic curve (#218): support points `[input value, parameter value]` over a state variable, linear in
/// between, the first value below the first point and the last value above the last point. It is evaluated when the
/// portfolio is rebalanced, once per calendar year (`yearly`, the default) or every month (`monthly`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StateCurve {
    pub mode: CurveMode,
    pub input: StateInput,
    pub points: Vec<(f64, f64)>,
    #[serde(default)]
    pub eval: CurveEval,
}

/// The only value of the field `mode` of a characteristic curve (#218).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CurveMode {
    Curve,
}

/// State variables of a characteristic curve (#218).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum StateInput {
    /// Age of the first person in years.
    Age,
    /// Liquid wealth (cash, bonds, stocks) in prices of the start month.
    LiquidReal,
    /// Withdrawal of the last 12 months / liquid wealth (in the first year the months so far extrapolated to 12).
    WithdrawalRate,
    /// Liquid wealth / sum of the remaining gap until the end (spending minus earned income and pensions, in
    /// prices of the start month, without discounting).
    FundedRatio,
    /// Stock return of the last 12 months (0.1 = 10 %).
    StockReturn12m,
    /// Distance of the stock index below its highest level so far (0 at the peak, 0.3 = 30 % below it).
    Drawdown,
}

/// When a characteristic curve is evaluated (#218).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CurveEval {
    #[default]
    Yearly,
    Monthly,
}

impl Series {
    pub fn constant(v: f64) -> Self {
        Series::Def(SeriesDef::Const { value: v })
    }
    pub fn timed(rows: Vec<(TimeRef, f64)>) -> Self {
        Series::Def(SeriesDef::Timed {
            rows: rows
                .into_iter()
                .map(|(from, value)| SeriesRow { from, value })
                .collect(),
        })
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Scenarios {
    #[serde(default)]
    pub sweeps: Vec<serde_json::Value>,
}

impl Plan {
    pub fn from_json(text: &str) -> Result<Plan, crate::Error> {
        let v: serde_json::Value = serde_json::from_str(text)
            .map_err(|e| crate::Error::Invalid(msg!(plan_file_invalid, detail = e.to_string())))?;
        check_format(&v)?;
        serde_json::from_value(v).map_err(|e| crate::Error::Invalid(msg!(plan_file_invalid, detail = e.to_string())))
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Plan ist immer serialisierbar")
    }

    /// #393: Entered earned income, pension fund and AHV of person `i`: the first person from `flows` and `pension`,
    /// the second from `partner` (like [`person_milestones`], every index from 1 counts as the second person). `None` for
    /// the second person without a partner.
    pub fn person_inputs(&self, i: usize) -> Option<PersonInputs<'_>> {
        match i {
            0 => Some(PersonInputs {
                income: &self.flows.income,
                income_ends_at_retirement: self.flows.income_ends_at_retirement,
                pk: &self.pension.pk,
                ahv: &self.pension.ahv,
            }),
            _ => self.partner.as_ref().map(|q| PersonInputs {
                income: &q.income,
                income_ends_at_retirement: q.income_ends_at_retirement,
                pk: &q.pk,
                ahv: &q.ahv,
            }),
        }
    }
}

/// #393: Entered earned income, pension fund and AHV of one person (see [`Plan::person_inputs`]).
#[derive(Clone, Copy, Debug)]
pub struct PersonInputs<'p> {
    pub income: &'p Series,
    pub income_ends_at_retirement: bool,
    pub pk: &'p PensionFund,
    pub ahv: &'p Ahv,
}

#[cfg(test)]
mod tests;
