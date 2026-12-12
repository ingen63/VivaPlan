//! Withdrawal: strategies and their parameters (#398: module of `model`).

use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Withdrawal {
    #[serde(default)]
    pub strategy: Strategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buckets: Option<Buckets>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed_rate: Option<FixedRate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guardrails: Option<Guardrails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vpw: Option<Vpw>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endowment: Option<Endowment>,
    /// #323: Own rule of the strategy «Eigene Regel» (`custom`): expression trees with named parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<CustomRule>,
    /// Floor of the living costs (share of the planned spending, 0 = none); strategies with a withdrawal rate. #334:
    /// With spending including housing a share of the spending including housing, as entered: living plus the actual
    /// housing costs of the month.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<f64>,
    /// Ceiling of the living costs (share of the planned spending, 0 = none). #334: With spending including housing a
    /// share of the spending including housing, as entered; it never cuts the housing costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<f64>,
}

/// Fixed withdrawal rate: from retirement, every January this share of liquid wealth is
/// spent (living costs + housing costs − income and pensions, before taxes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FixedRate {
    pub rate: f64,
}

impl Default for FixedRate {
    fn default() -> Self {
        FixedRate { rate: 0.04 }
    }
}

/// Guardrails after Guyton-Klinger: initial withdrawal in percent of wealth at retirement, afterwards
/// adjusted annually with inflation. If the current rate exceeds the initial rate by `upper`, it is
/// cut by `adjust`; if it falls below the initial rate by `lower`, it is raised by `adjust`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Guardrails {
    pub initial_rate: f64,
    /// Upper guardrail: relative upward deviation of the rate (0.2 = 20 %).
    pub upper: f64,
    pub lower: f64,
    /// Adjustment of spending when a guardrail is reached (0.1 = 10 %).
    pub adjust: f64,
}

impl Default for Guardrails {
    fn default() -> Self {
        Guardrails {
            initial_rate: 0.05,
            upper: 0.2,
            lower: 0.2,
            adjust: 0.1,
        }
    }
}

/// Variable percentage withdrawal (VPW): every January the share of liquid wealth is withdrawn
/// that uses it up evenly by the planning age (annuity with the assumed real return).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Vpw {
    /// Age of the main person up to which wealth should last.
    pub horizon_age: f64,
    /// Assumed real annual return of wealth (0.02 = 2 %).
    pub real_return: f64,
}

impl Default for Vpw {
    fn default() -> Self {
        Vpw {
            horizon_age: 100.0,
            real_return: 0.02,
        }
    }
}

/// Endowment rule (Yale/Tobin): withdrawal = (1 − `smoothing`) × previous year's withdrawal with inflation
/// + `smoothing` × `rate` × current wealth. Smooths fluctuations of wealth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Endowment {
    pub rate: f64,
    /// Weight of current wealth (0 = previous year with inflation only, 1 = fixed rate).
    pub smoothing: f64,
}

impl Default for Endowment {
    fn default() -> Self {
        Endowment {
            rate: 0.04,
            smoothing: 0.3,
        }
    }
}

/// #323: Own spending rule: `budget` gives the annual withdrawal from the liquid wealth (nominal, currency of the
/// plan), like the other strategies with a withdrawal rate; computed at the start of the withdrawal, every January and
/// when the strategy is applied at once. `memory` (optional) gives a value that the next computation reads as the
/// variable `memory`. Trees as described in [`crate::expr`]; variables in [`crate::custom::VARS`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomRule {
    /// Named parameters of the trees (`"$name"` in a tree), at most 20.
    #[serde(default)]
    pub params: std::collections::BTreeMap<String, f64>,
    /// Tree of the annual withdrawal.
    #[schemars(schema_with = "crate::custom::schema")]
    pub budget: serde_json::Value,
    /// Tree of the value kept for the next year (variable `memory`, at first 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "crate::custom::schema_opt")]
    pub memory: Option<serde_json::Value>,
}

/// 3-bucket strategy from retirement. Targets in years of uncovered spending (spending − income).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Buckets {
    /// Bucket 1: cash.
    pub cash_years: f64,
    /// Bucket 2: bonds.
    pub bond_years: f64,
    /// Return criterion: in the January refill bucket 3 is sold only if the stock return of the last 12 months is at least this high.
    #[serde(default)]
    pub refill_threshold: f64,
    /// Refill of bucket 1 during the year (case C): after the month's expenses at least this many monthly needs
    /// minus one remain in bucket 1 (at most the months until January).
    #[serde(default = "default_reserve_months")]
    pub reserve_months: f64,
    /// #6: Spending from retirement as planned or steered by guardrails (parameters from `withdrawal.guardrails`,
    /// limits from `withdrawal.floor` and `withdrawal.ceiling`).
    #[serde(default, skip_serializing_if = "BucketSpending::is_planned")]
    pub spending: BucketSpending,
}

/// Spending rule of the 3-bucket strategy (#6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum BucketSpending {
    /// Planned spending.
    #[default]
    Planned,
    /// Guardrails after Guyton-Klinger.
    Guardrails,
}

impl BucketSpending {
    pub fn is_planned(&self) -> bool {
        *self == BucketSpending::Planned
    }
}

fn default_reserve_months() -> f64 {
    3.0
}

impl Default for Buckets {
    fn default() -> Self {
        Buckets {
            cash_years: 2.0,
            bond_years: 6.0,
            refill_threshold: 0.0,
            reserve_months: 3.0,
            spending: BucketSpending::Planned,
        }
    }
}

impl Withdrawal {
    /// #6: 3-bucket strategy whose spending is steered by the guardrails.
    pub fn buckets_with_guardrails(&self) -> bool {
        self.strategy == Strategy::ThreeBuckets
            && self
                .buckets
                .as_ref()
                .is_some_and(|b| b.spending == BucketSpending::Guardrails)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    /// Cash reserve, the rest invested by stock share, monthly rebalancing.
    #[default]
    Standard,
    /// Three buckets: cash, bonds and stocks, refilled from the stocks by a rule (`withdrawal.buckets`).
    ThreeBuckets,
    /// Guyton-Klinger: initial rate on the wealth, spending adjusted when the rate leaves the guardrails.
    Guardrails,
    /// A fixed rate of the liquid wealth every year (`withdrawal.fixedRate.rate`).
    FixedRate,
    /// Variable percentage withdrawal: annuity rate up to an age with an assumed real return.
    Vpw,
    /// Endowment rule (Yale): target rate, smoothed with the spending of the previous year.
    Endowment,
    /// #323: Own rule from expression trees (`withdrawal.custom`).
    Custom,
}
