//! Wealth and returns: assets, investment, sources and parameters of the returns (#398: module of `model`).

use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Wealth {
    pub stocks: f64,
    pub bonds: f64,
    pub cash: f64,
    /// Stock share of the invested wealth 0..1; #218: also a characteristic curve over a state variable.
    pub stock_share: StateSeries,
    /// Cash reserve in months of uncovered spending (no taxes).
    #[serde(default)]
    pub reserve_months: Series,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ReturnSource {
    /// Fixed returns per year from `returns.fixed`, one path.
    Fixed,
    /// The historical series from one start point in time on, one path.
    Historical,
    /// The historical series from every start month, one path per start month.
    Rolling,
    /// Monte Carlo: random paths from blocks of the historical series.
    Bootstrap,
    /// Monte Carlo: random paths from a statistical model of the returns.
    Parametric,
}

/// #69: Index for the stocks of the investment strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum StockIndex {
    /// Swiss stocks (JST), annual from 1900.
    ChJst,
    /// World stock index (JST, weighted by GDP), annual from 1900.
    WorldJst,
    /// World with custom weights of the regions (JST), annual from 1900.
    WorldCustom,
    /// S&P 500 (Shiller) in CHF, monthly from 1922.
    Sp500,
    /// #424: Swiss stocks (Pictet Wealth Management, table 3), annual 1926–2024.
    ChPictet,
}

/// #69: Index for the bonds of the investment strategy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum BondIndex {
    /// 10-year Swiss Confederation bonds (JST until 1988, SNB afterwards).
    Ch,
    /// 10-year US Treasury bonds (Shiller) in CHF.
    Usa,
    /// #76: short-term Swiss Confederation paper (about 3 months): JST until 2020, SARON afterwards.
    ChShort,
    /// #424: Swiss bonds (Pictet Wealth Management, table 3), annual 1926–2024.
    ChPictet,
}

/// #69: Weights of the regions for «Welt individuell» (shares, together 1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegionWeights {
    pub ch: f64,
    pub usa: f64,
    /// Germany, France, Italy, Spain, Netherlands, Belgium, United Kingdom (weighted by GDP among themselves).
    pub eu: f64,
    /// Japan and Australia (weighted by GDP among themselves).
    pub apac: f64,
}

impl Default for RegionWeights {
    fn default() -> Self {
        RegionWeights {
            ch: 0.2,
            usa: 0.4,
            eu: 0.3,
            apac: 0.1,
        }
    }
}

/// #69: Investment strategy: where the returns of stocks and bonds come from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Investment {
    pub stocks: StockIndex,
    pub bonds: BondIndex,
    /// Only for [`StockIndex::WorldCustom`].
    #[serde(default)]
    pub weights: RegionWeights,
}

impl Default for Investment {
    fn default() -> Self {
        Investment {
            stocks: StockIndex::WorldJst,
            bonds: BondIndex::Ch,
            weights: RegionWeights::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Returns {
    pub source: ReturnSource,
    pub fixed: FixedReturns,
    /// #69: Investment strategy; applies if `series` is missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<Investment>,
    /// Series (path to the CSV file, relative to the project file); older plans (before #69).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saron_series: Option<String>,
    /// Historical start month (source `historical`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<YearMonth>,
    /// Extrapolation if the series ends before the end of the simulation.
    #[serde(default)]
    pub extrapolation: Extrapolation,
    /// Monte Carlo from history (source `bootstrap`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bootstrap: Option<BootstrapParams>,
    /// Monte Carlo with a stock model (source `parametric`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parametric: Option<ParametricParams>,
    /// #284: Assumed real wage growth per year (fraction) for the wage index of the AHV mixed index. Missing: 0.5 %
    /// ([`crate::ahv::REAL_WAGE_GROWTH_DEFAULT`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_wage_growth: Option<f64>,
}

impl Returns {
    /// #284: Real wage growth of the plan, otherwise the default.
    pub fn real_wage_growth(&self) -> f64 {
        self.real_wage_growth.unwrap_or(crate::ahv::REAL_WAGE_GROWTH_DEFAULT)
    }
}

fn default_paths() -> usize {
    10_000
}
fn default_seed() -> u64 {
    42
}
fn default_block() -> f64 {
    12.0
}

/// Stationary bootstrap: blocks of random length from the series.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapParams {
    #[serde(default = "default_paths")]
    pub paths: usize,
    /// Mean block length in months.
    #[serde(default = "default_block")]
    pub block: f64,
    /// Seed of the random number generator (same value ⇒ same paths).
    #[serde(default = "default_seed")]
    pub seed: u64,
}

impl Default for BootstrapParams {
    fn default() -> Self {
        BootstrapParams {
            paths: default_paths(),
            block: default_block(),
            seed: default_seed(),
        }
    }
}

/// Stock model of the previous program: Student-t shocks and price jumps, daily steps. With a series
/// (investment strategy) bonds and inflation are random and correlated with the stocks (#101), otherwise they follow
/// the fixed values like SARON.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParametricParams {
    #[serde(default = "default_paths")]
    pub paths: usize,
    /// Expected annual return (drift).
    pub mu: f64,
    /// Annual volatility.
    pub sigma: f64,
    /// Degrees of freedom of the Student-t distribution (0 = normal distribution).
    pub df: f64,
    /// Expected number of price jumps per year.
    #[serde(default)]
    pub jump_lambda: f64,
    /// Mean logarithmic jump size (−0.3 ≈ −26 %).
    #[serde(default)]
    pub jump_mu: f64,
    #[serde(default)]
    pub jump_sigma: f64,
    #[serde(default = "default_seed")]
    pub seed: u64,
    /// #100: The model parameters follow the suggested values of the stock index (not changed by hand). If the
    /// flag is missing (older plans), the saved values apply.
    #[serde(default)]
    pub auto: bool,
    /// #132: Sampling method with which the plan was last saved. If it is missing (0), the plan dates
    /// from before #132, and `upgrade` mentions the changed computation on opening. The computation always uses the current
    /// method [`crate::montecarlo::SAMPLER`].
    #[serde(default)]
    pub sampler: u32,
    /// #307: real short-term rate (SARON minus inflation) of the model; missing: the suggested value of the series
    /// ([`crate::calibrate::Joint::real_short`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_short_rate: Option<f64>,
}

impl Default for ParametricParams {
    fn default() -> Self {
        ParametricParams {
            paths: default_paths(),
            mu: 0.07,
            sigma: 0.15,
            df: 6.0,
            jump_lambda: 0.05,
            jump_mu: -0.3,
            jump_sigma: 0.15,
            seed: default_seed(),
            auto: false,
            sampler: crate::montecarlo::SAMPLER,
            real_short_rate: None,
        }
    }
}

/// Annual values. In `fixed` mode the returns; otherwise substitute values (e.g. SARON without a series).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FixedReturns {
    pub stocks: Series,
    pub bonds: Series,
    pub inflation: Series,
    #[serde(default)]
    pub saron: Series,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Extrapolation {
    pub method: ExtrapolationMethod,
    /// Number of years for averages.
    pub range: usize,
}

impl Default for Extrapolation {
    fn default() -> Self {
        Extrapolation {
            method: ExtrapolationMethod::Fixed,
            range: 30,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExtrapolationMethod {
    /// Fixed values from `returns.fixed`.
    Fixed,
    /// Moving arithmetic average.
    Average,
    /// Moving geometric average.
    Geometric,
}
