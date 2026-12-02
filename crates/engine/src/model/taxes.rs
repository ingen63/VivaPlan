//! Taxes: tables, location, deductions, property gain tax (#398: module of `model`).

use super::*;

/// Tax tables: pairs `[from amount, rate]`, interpolated linearly, multiplied by `multiplier`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Taxes {
    /// Tax multiplier (canton + municipality).
    #[serde(default = "one")]
    pub multiplier: f64,
    pub income: Vec<(f64, f64)>,
    pub wealth: Vec<(f64, f64)>,
    /// Lump sums (PK, 3a); payouts in the same year are added together.
    pub capital: Vec<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property_gain: Option<PropertyGainTax>,
    /// Tables for married couples; apply if the plan has a second person and `household.married`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub couple: Option<TaxTables>,
    /// #66: The amounts of the tables for income, wealth and lump sums grow with the cumulative simulated inflation
    /// since the simulation start (compensation of bracket creep), as do the ongoing deductions; the rates stay the
    /// same. `false`: nominal. #306: Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed: Option<bool>,
    /// #306: The maximum pillar 3a contribution (settings) rises with inflation; `false`: nominal. Missing: yes with
    /// `indexedByDefault`, otherwise like `indexed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pillar3a_max_indexed: Option<bool>,
    /// #306: The one-off deductions from income are in prices of the simulation start and rise with inflation until
    /// their tax year; `false`: nominal. Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_off_indexed: Option<bool>,
    /// #306: The same for the one-off deductions from wealth. Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_off_wealth_indexed: Option<bool>,
    /// #63: Source of the income and wealth tax: own tables (default, not written) or the place of residence (#272: new
    /// plans).
    #[serde(default, skip_serializing_if = "TaxMode::is_own")]
    pub mode: TaxMode,
    /// #63: Place of residence for the mode `location`; missing details are reported by the validation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<TaxLocation>,
    /// #151: Further places of residence in the mode `location`, each from its point in time until the next row;
    /// `location` is the first row (from the start). Missing: one place of residence for the whole plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relocations: Vec<Relocation>,
    /// #65: In the mode «Wohnort», own rules for the property gain tax (`property_gain`) instead of the rule set of
    /// the canton in which the property lies. Missing: no.
    #[serde(default, skip_serializing_if = "is_false")]
    pub property_gain_own: bool,
    /// #131: Deduct the contributions to pillar 3a of a year from the taxable income, at most the maximum per person
    /// (settings, `limits.pillar3aMax`). Missing: no.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deduct_pillar3a: bool,
    /// #131: Deductions from income, time-dependent (a row applies from its point in time until the next row).
    /// Missing: as before #131 – in the mode «Wohnort» the proposal of the canton throughout, with own tables none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deductions: Option<Vec<IncomeDeduction>>,
    /// #230: One-off deductions from income: each counts in its tax year in addition to the row that applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_off_deductions: Vec<OneOffDeduction>,
    /// #231: Deductions from taxable wealth, time-dependent (a row applies from its point in time until the next row;
    /// the row of 31 December counts). In the mode «Wohnort» in addition to the social deductions of the canton in
    /// the wealth curves; with own tables the whole deduction. Missing: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wealth_deductions: Vec<WealthDeduction>,
    /// #231: One-off deductions from taxable wealth: each counts on 31 December of its tax year (#306: with inflation
    /// as `oneOffWealthIndexed` says).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_off_wealth_deductions: Vec<OneOffDeduction>,
    /// #149: Taxable yield of the wealth per asset class (share of the balance per year): dividends of the stocks,
    /// coupons of the bonds. Part of the return, not an additional inflow; counts to the taxable income. Missing: 0.
    #[serde(default, skip_serializing_if = "InvestmentYield::is_zero")]
    pub investment_yield: InvestmentYield,
}

/// #149: Taxable yield per asset class as a share of the average balance per year (0.02 = 2 %).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct InvestmentYield {
    /// Distribution yield of the stocks (dividends).
    #[serde(default)]
    pub stocks: f64,
    /// Coupon yield of the bonds (interest).
    #[serde(default)]
    pub bonds: f64,
}

impl InvestmentYield {
    pub fn is_zero(&self) -> bool {
        self.stocks == 0.0 && self.bonds == 0.0
    }
}

/// #231: Row of the deductions from wealth: amount per year in prices of the simulation start (grows with «tariffs
/// with inflation», #66), for example debts other than the mortgage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WealthDeduction {
    pub from: TimeRef,
    #[serde(default)]
    pub amount: f64,
}

/// #230: One-off deduction from income in a tax year, nominal (for example a pension fund buy-in or a renovation).
/// #231: also from wealth (on 31 December of the tax year).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct OneOffDeduction {
    pub year: i32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub amount: f64,
}

/// #131: Origin of a row of the deductions from income.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum DeductionKind {
    /// Proposal of the canton: the deduction rules of the tax data file (#63), only in the mode «Wohnort».
    Canton,
    /// Own value: `amount` per year plus `rate` × income, for canton and federal tax.
    #[default]
    Own,
}

/// #131: Row of the deductions from income.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct IncomeDeduction {
    pub from: TimeRef,
    #[serde(default)]
    pub kind: DeductionKind,
    /// Own value: amount per year in prices of the simulation start (grows with «tariffs with inflation», #66).
    #[serde(default)]
    pub amount: f64,
    /// Own value: additionally this share of the income (0.1 = 10 %).
    #[serde(default)]
    pub rate: f64,
    /// #230: Proposal of the canton: additional amount per year in prices of the simulation start (grows with «tariffs
    /// with inflation», #66), for canton and federal tax. `amount` is not reused, old plans may hold values there.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub extra: f64,
    /// #274: The row was taken over from the tax bill of this tax year (origin «aus Steuerrechnung <year>» in the
    /// tooltips and the parameters of a run). Missing: entered by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_bill: Option<i32>,
}

/// #63: Source of the income and wealth tax.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TaxMode {
    /// Own tables with tax multiplier.
    #[default]
    Own,
    /// Canton, municipality and church tax; tariffs, deductions and multipliers from the tax data file.
    Location,
}

impl TaxMode {
    pub fn is_own(&self) -> bool {
        *self == TaxMode::Own
    }
}

/// #63: Denomination (church tax).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Church {
    /// No church tax.
    #[default]
    None,
    /// Evangelical reformed church.
    Reformed,
    /// Roman catholic church.
    Catholic,
    /// Christ catholic church.
    ChristCatholic,
}

/// #63: Place of residence for the tax.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaxLocation {
    /// Canton abbreviation, e.g. «ZH».
    #[serde(default)]
    pub canton: String,
    /// BFS number of the municipality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub municipality: Option<u32>,
    #[serde(default)]
    pub church: Church,
    /// #285: tax multipliers entered by hand («laut meiner Steuerrechnung»); each one given replaces that of the tax
    /// data, for income and wealth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multipliers: Option<ManualMultipliers>,
}

/// #285: Tax multipliers of a place of residence entered by hand, as shares (0.95 = 95 %, units such as 2.975 as
/// they are); a missing one comes from the tax data. `church` applies to the chosen denomination.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ManualMultipliers {
    /// Canton.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canton: Option<f64>,
    /// Municipality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub municipal: Option<f64>,
    /// Church.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub church: Option<f64>,
}

/// #151: Change of the place of residence: from `from` the place `place` applies (until the next row).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Relocation {
    pub from: TimeRef,
    #[serde(flatten)]
    pub place: TaxLocation,
}

/// #63: Rule of a deduction from the income: `base + rate × reference`, at least `min`, at most `max` (0 = no
/// maximum). The reference is the income before deductions, for the flat deduction for professional expenses the
/// earned income. Amounts in prices of the tax year of the data; with «tariffs with inflation» (#66) they grow with
/// the price index.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeductionRule {
    #[serde(default)]
    pub base: f64,
    #[serde(default)]
    pub rate: f64,
    #[serde(default)]
    pub min: f64,
    #[serde(default)]
    pub max: f64,
}

impl DeductionRule {
    /// Deduction for the reference amount `reference`; `index` scales the amounts (1.0 = prices of the data).
    pub fn amount(&self, reference: f64, index: f64) -> f64 {
        let v = (self.base * index + self.rate * reference).max(self.min * index);
        if self.max > 0.0 {
            v.min(self.max * index)
        } else {
            v
        }
    }

    /// Flat deduction for professional expenses on the earned income of a year: no deduction without earned income,
    /// at most the earned income.
    pub fn earned_amount(&self, earned: f64, index: f64) -> f64 {
        if earned <= 0.0 {
            return 0.0;
        }
        self.amount(earned, index).min(earned)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TaxTables {
    pub income: Vec<(f64, f64)>,
    pub wealth: Vec<(f64, f64)>,
    pub capital: Vec<(f64, f64)>,
}

/// Model of the property gain tax.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum GainModel {
    /// Bracket tariff on the gain, then surcharge or reduction by holding period (canton of Zurich).
    #[default]
    Zurich,
    /// Direct tax rate on the gain by holding period (canton of Aargau, § 109 StG).
    Aargau,
    /// #65: Rate by the amount of the gain, interpolated linearly between the points of `rate_curve`
    /// (canton BL); the rate applies to the whole gain.
    Curve,
    /// #65: Rate = return per year (gain / investment costs / years held), limited by `return_bounds` (Zug).
    Return,
}

/// Property gain tax. Zurich model: brackets `[width of the bracket, rate]`, then surcharge or
/// reduction by holding period. Aargau model: rate per holding period. #65: models «curve» and «return» and
/// supplements for the rule sets of all cantons (tax data file); the order of the computation is described at
/// [`crate::tax::property_gain_tax_full`]. The rules differ per canton.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PropertyGainTax {
    #[serde(default)]
    pub model: GainModel,
    /// Aargau model: pairs `[from full years, tax rate on the gain]`. The last row whose years are reached
    /// applies. Without a purchase date the highest rate applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub duration_rates: Vec<(f64, f64)>,
    /// Additionally multiply the tax by the tax multiplier (`taxes.multiplier`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub use_multiplier: bool,
    #[serde(default)]
    pub brackets: Vec<(f64, f64)>,
    /// Fixed reduction of the tax, independent of the holding period (0.5 = 50 %).
    #[serde(default)]
    pub reduction: f64,
    /// Surcharges and reductions by holding period: pairs `[from full years, change of the tax]`
    /// (0.5 = surcharge of 50 %, −0.2 = reduction of 20 %). The last row whose years are reached
    /// applies. Without a purchase date of the property nothing is adjusted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub duration: Vec<(f64, f64)>,
    /// Gains below this amount stay tax-free (0 = no exemption limit).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub exempt_below: f64,
    /// #65: Allowance, always deducted from the gain (0 = none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub allowance: f64,
    /// #65: From this gain one rate applies to the whole gain: `[from gain, rate]` (Zurich model).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uniform_above: Option<(f64, f64)>,
    /// #65: Model «curve»: pairs `[gain, rate]`; the rate applies to the whole gain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rate_curve: Vec<(f64, f64)>,
    /// #65: Model «return»: lowest and highest rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_bounds: Option<(f64, f64)>,
    /// #65: Model «return»: highest rate by holding period, pairs `[from years, highest rate]` (replaces the highest
    /// rate of `return_bounds`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub return_max_duration: Vec<(f64, f64)>,
    /// #65: Change of the gain by holding period: pairs `[from years, change]` (−0.1 = gain 10 % lower).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gain_duration: Vec<(f64, f64)>,
    /// #65: Maximum burden as a share of the gain (0 = none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_share: f64,
    /// #65: Surcharge on the part of the gain above a threshold for a short holding period:
    /// `[threshold, surcharge on the tax, holding period in years]` (Fribourg: 400 000, 0.4, 5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_surcharge: Option<(f64, f64, f64)>,
    /// #65: From this holding period in years other brackets apply (Zurich model): `(from years, brackets)` (Valais).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_brackets: Option<(f64, Vec<(f64, f64)>)>,
    /// #65: Surcharges and reductions for the part of the gain above a threshold: `(threshold, rows as in
    /// `duration`)`. The tax is split in proportion to the parts of the gain (St. Gallen: reduction up to 500 000
    /// francs different from above).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_above: Option<(f64, Vec<(f64, f64)>)>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}
