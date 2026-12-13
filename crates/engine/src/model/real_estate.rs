//! Real estate and mortgages: properties, affordability, tax value, tranches (#398: module of `model`).

use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RealEstate {
    /// #196: Never sell a property: no planned sale, no emergency sale, no sale for lack of affordability at a
    /// renewal (the mortgage is renewed in full). Purchases and rents «nach Verkauf» do not take place.
    #[serde(default, skip_serializing_if = "is_false")]
    pub never_sell: bool,
    /// Emergency sale below months of uncovered costs (no taxes). Liquid wealth below this number of months of
    /// spending minus earned income and pensions (without taxes) triggers the sale.
    #[serde(default)]
    pub emergency_months: Series,
    #[serde(default)]
    pub properties: Vec<Property>,
    /// #273: Properties (owned, planned) without an own tax value use the default share
    /// [`DEFAULT_TAX_VALUE_RATE`] of the market value. New plans set it; without it (existing plans) the market
    /// value applies.
    #[serde(default, skip_serializing_if = "is_false")]
    pub default_tax_value: bool,
    /// Affordability for purchases «nach Verkauf».
    #[serde(default)]
    pub affordability: Affordability,
}

/// Banks' affordability calculation: (imputed rate × mortgage + fix costs) at most
/// `sustainability` × annual income (earned income and pensions; with `wealth_drawdown` also a share of the free
/// wealth, #266); mortgage at most 80 %, once everyone is retired at most `max_loan_to_value_retired`.
/// If that is not enough, the mortgage is reduced (one-off repayment from wealth).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Affordability {
    pub sustainability: f64,
    pub imputed_rate: f64,
    /// Fix costs per year in percent of the purchase price.
    pub fix_costs: f64,
    /// No longer used (affordability only uses income); kept for older files. #266 uses `wealth_drawdown_rate`.
    pub wealth_contribution: f64,
    pub max_loan_to_value: f64,
    /// #266: count `wealth_drawdown_rate` × free wealth (cash, stocks, bonds) per year as income.
    #[serde(default)]
    pub wealth_drawdown: bool,
    /// #266: share of the free wealth per year counted as income when `wealth_drawdown` is on.
    #[serde(default = "default_wealth_drawdown_rate")]
    pub wealth_drawdown_rate: f64,
    /// #266: maximum loan-to-value once every person of the household is retired (purchase and renewal).
    #[serde(default = "default_max_loan_to_value_retired")]
    pub max_loan_to_value_retired: f64,
    /// #307: suggested margin of a new SARON period (the user interface takes it over; each period keeps its own).
    /// Not part of the schema: the engine does not use it.
    #[serde(default = "default_saron_margin")]
    #[schemars(skip)]
    pub saron_margin: f64,
    /// #307: margin of a fixed-rate period «from the interest environment» over the yield of 10-year Swiss
    /// Confederation bonds.
    #[serde(default = "default_fixed_margin")]
    pub fixed_margin: f64,
}

/// #307: default of [`Affordability::saron_margin`] (average of Swiss banks, 11/2026).
pub const DEFAULT_SARON_MARGIN: f64 = 0.01;
/// #307: default of [`Affordability::fixed_margin`] (banks price on the swap rate, which lies above the yield of the
/// federal bonds; estimate).
pub const DEFAULT_FIXED_MARGIN: f64 = 0.012;

fn default_saron_margin() -> f64 {
    DEFAULT_SARON_MARGIN
}

fn default_fixed_margin() -> f64 {
    DEFAULT_FIXED_MARGIN
}

fn default_wealth_drawdown_rate() -> f64 {
    0.03
}

fn default_max_loan_to_value_retired() -> f64 {
    0.65
}

impl Default for Affordability {
    fn default() -> Self {
        Affordability {
            sustainability: 1.0 / 3.0,
            imputed_rate: 0.05,
            fix_costs: 0.01,
            wealth_contribution: 0.03,
            max_loan_to_value: 0.8,
            wealth_drawdown: false,
            wealth_drawdown_rate: default_wealth_drawdown_rate(),
            max_loan_to_value_retired: default_max_loan_to_value_retired(),
            saron_margin: DEFAULT_SARON_MARGIN,
            fixed_margin: DEFAULT_FIXED_MARGIN,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PropertyStatus {
    /// Owned at the simulation start.
    Owned,
    /// Purchase planned at a later point in time.
    Planned,
    /// Rented home: rent instead of a property.
    Rent,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    /// Unique id, so that other objects can refer to it («nach Verkauf von …»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub status: PropertyStatus,
    /// Purchase price (owned: price paid, for the property gain tax).
    #[serde(default)]
    pub price: f64,
    /// Market value today (owned only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worth: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy: Option<TimeRef>,
    /// Purchase date (owned): determines the holding period for the property gain tax.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bought: Option<YearMonth>,
    /// #65: Canton in which the property lies, for the property gain tax in the mode «Wohnort» (missing or empty:
    /// canton of residence).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canton: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell: Option<TimeRef>,
    /// Rent from (status `rent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<TimeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<TimeRef>,
    /// Rent per month in prices at the simulation start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rent: Option<f64>,
    #[serde(default)]
    pub fix_costs: f64,
    /// Adjust value and fix costs with inflation (older field; applies where the individual choice is missing and
    /// the plan has no `indexedByDefault`).
    #[serde(default)]
    pub inflation: bool,
    /// Adjust the value with inflation; `false`: nominal. Missing: yes with `indexedByDefault`, otherwise `inflation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inflation_value: Option<bool>,
    /// Adjust fix costs with inflation; `false`: nominal. Missing: yes with `indexedByDefault`, otherwise `inflation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inflation_fix_costs: Option<bool>,
    /// Rent and inflation. #306 with `indexedByDefault`: missing = the rent (prices of today) rises with inflation
    /// until the month of moving in, then stays nominal; `true` = rises with inflation throughout (older plans);
    /// `false` = nominal throughout. Without `indexedByDefault`: missing or `true` = throughout, `false` = nominal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inflation_rent: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mortgage: Option<Mortgage>,
    /// #229: Tax value for the wealth tax (owned and planned only); missing: the market value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_value: Option<TaxValue>,
}

/// #273: Default tax value of a property as a share of the market value, the same for all cantons. It is not
/// stored in the plan: the flag `realestate.defaultTaxValue` refers to it.
pub const DEFAULT_TAX_VALUE_RATE: f64 = 0.5;

/// #229: How the tax value of a property is entered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TaxValueKind {
    /// Amount in francs, relative to the market value today (owned) or the purchase price (planned).
    #[default]
    Amount,
    /// Share of the market value (0.65 = 65 %).
    Rate,
}

/// #229: Tax value of a property (wealth tax value). It keeps its ratio to the market value: if the market value
/// grows with inflation, the tax value grows in the same ratio. Only the wealth tax uses it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaxValue {
    #[serde(default)]
    pub kind: TaxValueKind,
    /// Amount in francs (`amount`) or share (`rate`).
    pub value: f64,
}

impl TaxValue {
    /// Ratio of the tax value to the market value; `base` is the market value today (owned) or the purchase price
    /// (planned). An amount on a base of 0 has no ratio; the market value then applies.
    pub fn ratio(&self, base: f64) -> f64 {
        match self.kind {
            TaxValueKind::Rate => self.value,
            TaxValueKind::Amount if base > 0.0 => self.value / base,
            TaxValueKind::Amount => 1.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Mortgage {
    /// Mortgage at purchase: entered amounts or maximum loan-to-value (minimum equity).
    #[serde(default)]
    pub amount_mode: AmountMode,
    pub tranches: Vec<Tranche>,
    /// Deprecated (before #52): pillar 3a on the mortgage. Taken over into [`Plan::pillar3a`] when loading
    /// (see [`crate::upgrade`]) and not used afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pillar3a: Option<Pillar3a>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum AmountMode {
    /// Amounts of the tranches as entered.
    #[default]
    Fixed,
    /// Maximum loan-to-value (`affordability.maxLoanToValue`, i.e. minimum equity), reduced
    /// if not affordable. The amounts of the tranches then count as shares.
    MaxLoan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AfterLast {
    /// Renew the last period on the same terms.
    #[default]
    Renew,
    /// Repay the remaining debt from wealth.
    Repay,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Tranche {
    #[serde(default)]
    pub name: String,
    /// Amount today (owned) or at purchase (planned).
    pub amount: f64,
    /// Start of the current period (owned only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<YearMonth>,
    #[serde(default)]
    pub after: AfterLast,
    pub periods: Vec<Period>,
    /// Person (id) whose pillar 3a receives the indirect amortization (#52); missing: first person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pillar3a: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RateKind {
    /// Fixed interest rate for the period.
    #[default]
    Fixed,
    /// SARON plus margin.
    Saron,
    /// #307: Fixed rate that a period starting after the simulation start (renewal or purchase) takes from the
    /// interest environment of the path: yield of 10-year Swiss Confederation bonds in its first month plus
    /// [`Affordability::fixed_margin`]. A period already running at the start keeps `rate`.
    Market,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AmortMode {
    /// Amortization reduces the debt.
    #[default]
    Direct,
    /// Contribution into pillar 3a instead of reducing the debt.
    Indirect,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    #[serde(rename = "type", default)]
    pub kind: RateKind,
    /// Term in years.
    pub term: f64,
    /// Fixed interest p.a. (kind `fixed`; with `market` until the first renewal).
    #[serde(default)]
    pub rate: f64,
    /// Margin p.a. on SARON (kind `saron`).
    #[serde(default)]
    pub margin: f64,
    /// Amortization per quarter (due March, June, September, December).
    #[serde(default)]
    pub amort: f64,
    #[serde(default)]
    pub amort_mode: AmortMode,
}
