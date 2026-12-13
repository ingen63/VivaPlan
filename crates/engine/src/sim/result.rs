//! Results of a run: events, monthly records, summary (#319).

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EventKind {
    Extra,
    Retirement,
    AhvStart,
    Purchase,
    RentStart,
    /// #271: Entry of a person into the care home.
    CareHome,
    Sale,
    EmergencySale,
    MortgageRenewal,
    MortgageRepayment,
    /// Switch from indirect to direct amortization at the end of the pillar 3a (#50, #341).
    AmortizationSwitch,
    Pillar3aPayout,
    Buckets,
    Withdrawal,
    Depleted,
    /// #340: Liquid wealth negative for the first time while a property is kept (no emergency sale, not depleted).
    LiquidNegative,
}

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub month: YearMonth,
    pub kind: EventKind,
    /// #171: Serialized as `text` (German), `code` and `params`.
    #[serde(flatten)]
    pub text: Message,
}

/// #133: Cash flows and valuation changes of one month. The change in total wealth against the previous month
/// is exactly [`Ledger::sum`]; all other bookings (buying and selling investments, refilling cash, repaying the
/// mortgage, paying into and out of pillar 3a, buying and selling property) are transfers and leave the total unchanged.
/// Internal only (checked in the tests), not part of the result.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ledger {
    /// Earned income, PK pension and AHV.
    pub income: f64,
    /// One-off amounts (positive: inflow, negative: expense).
    pub extras: f64,
    /// Savings from the plan.
    pub savings: f64,
    /// Living costs (outflow, counted positive).
    pub living: f64,
    /// Housing costs as paid: rent, fix costs, mortgage interest, amortization (outflow, counted positive).
    pub housing: f64,
    /// Amortization within housing costs: lowers the mortgage or raises pillar 3a, so it stays in wealth.
    pub amortization: f64,
    /// #271: Care home costs (outflow, counted positive).
    pub care: f64,
    /// All taxes paid (outflow, counted positive).
    pub taxes: f64,
    /// Returns on stocks and bonds.
    pub market: f64,
    /// Contributions to the pension fund.
    pub pk_contributions: f64,
    /// Interest credited by the pension fund (in December and at payout).
    pub pk_interest: f64,
    /// Pillar 3a interest.
    pub p3a_interest: f64,
    /// Change in property value (inflation).
    pub revaluation: f64,
    /// PK capital converted into a pension (leaves wealth, counted positive).
    pub annuity: f64,
}

impl Ledger {
    /// Change in total wealth according to the ledger.
    pub fn sum(&self) -> f64 {
        self.income + self.extras + self.savings - self.living - self.housing - self.care + self.amortization
            - self.taxes
            + self.market
            + self.pk_contributions
            + self.pk_interest
            + self.p3a_interest
            + self.revaluation
            - self.annuity
    }
}

/// Deserializable for the evaluation of saved results (#209); fields missing in older results are 0.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MonthRecord {
    pub month: YearMonth,
    pub age: f64,
    pub cash: f64,
    pub stocks: f64,
    pub bonds: f64,
    pub liquid: f64,
    pub property_equity: f64,
    pub pension_fund: f64,
    pub pillar3a: f64,
    pub total: f64,
    /// Pillar 3a contribution this month (counts as spending, #52).
    pub pillar3a_in: f64,
    /// Income including pensions.
    pub income: f64,
    /// Spending: living costs, housing costs, care home costs and the pillar 3a contribution (#378).
    pub spending: f64,
    pub taxes: f64,
    /// Breakdown of the month's taxes: income, wealth, lump sum (PK, 3a), property gain.
    pub tax_income: f64,
    pub tax_wealth: f64,
    pub tax_capital: f64,
    pub tax_gain: f64,
    /// #109: Income and wealth tax assessed in December for the tax year (paid in May of the
    /// following year, see `tax_income`/`tax_wealth`). The yearly values show it in the row of the tax year.
    /// #430: a plan ending before December assesses its last partial year in its last month.
    pub assessed_income: f64,
    pub assessed_wealth: f64,
    /// #149: Taxable yield of the wealth (stocks, bonds) of the tax year, part of the income of `assessed_income`;
    /// only in the month of the assessment, missing without a yield.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub assessed_yield: f64,
    /// #281: Taxable income of the tax year for the canton (after the deductions, never negative); only in the month of
    /// the assessment, missing in years without taxable income. Federal tax: `tax_basis`. #430: in a partial year
    /// the taxable income of its months.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub assessed_taxable: f64,
    /// #131: Income, deductions by origin and taxable income of the tax year; only in the month of the assessment
    /// (December) of plans with deductions (mode «Wohnort», `taxes.deductions` or `taxes.deductPillar3a`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_basis: Option<TaxBasis>,
    /// Planned living costs from the plan (nominal, without housing costs).
    pub planned_spending: f64,
    /// Withdrawal from wealth: actual living costs and housing costs minus income (before taxes).
    /// With guardrails and similar strategies the strategy sets it, otherwise it follows the planned spending.
    pub withdrawal: f64,
    /// Breakdown: earned income, PK pension, AHV, housing costs (interest, amortization, fix costs, rent).
    pub earned: f64,
    pub pk_pension: f64,
    pub ahv: f64,
    pub housing: f64,
    /// #271: Care home costs of the household (part of `spending`); missing in plans without a care home.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub care: f64,
    /// Market value of the properties and mortgages.
    pub property_value: f64,
    pub mortgage: f64,
    /// Price index since the start (1 = prices of the start month); value / index = today's purchasing power.
    pub price_index: f64,
    /// Performance of stocks and bonds since the start (1 = start month), nominal.
    pub stock_index: f64,
    pub bond_index: f64,
    /// #133: Ledger of the month (internal only, not part of the result).
    #[serde(skip)]
    pub ledger: Ledger,
    /// #205: The floor of the spending rule sets the living costs this month (internal only, not part of the result).
    #[serde(skip)]
    pub at_floor: bool,
}

/// #131: Basis of the income tax of a year: income, deductions by origin, taxable income for canton and federal tax.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TaxBasis {
    /// Income of the year (earned income + PK pension + AHV + taxable yield of the wealth, #149).
    pub income: f64,
    /// Proposal of the canton as applied (share of the year with a row «Vorschlag des Kantons»).
    pub proposal_canton: f64,
    pub proposal_federal: f64,
    /// Share of the year's months with a row «Vorschlag des Kantons» (0 to 1).
    pub proposal_share: f64,
    /// Proposal of the canton for the whole year, split by kind (`social`, `insurance`, `savingsInterest`,
    /// `professional`); empty without a proposal in the year.
    pub parts_canton: Vec<(String, f64)>,
    pub parts_federal: Vec<(String, f64)>,
    /// Own value (amount and share of the income), for canton and federal tax.
    pub own: f64,
    /// #230: Additional amount to the proposal of the canton (share of the year with such a row), for canton and
    /// federal tax.
    pub extra: f64,
    /// #230: One-off deductions of the tax year, for canton and federal tax.
    pub one_off: f64,
    /// Pillar 3a contributions, at most the maximum per person.
    pub pillar3a: f64,
    /// #271: Care home costs of the year and their deduction as costs of illness (the part above
    /// [`CARE_SELF_SHARE`] of the net income) for canton and federal tax; missing without a care home.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub care: f64,
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub care_canton: f64,
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub care_federal: f64,
    /// Taxable income, never negative; with own tables both are the same.
    pub taxable_canton: f64,
    pub taxable_federal: f64,
    /// #151: Place of residence of the tax year (on 31 December); only if the place changes during the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residence: Option<crate::model::TaxLocation>,
    /// #229: Tax value of the owned properties on 31 December; only if a property has a tax value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_tax_value: Option<f64>,
    /// #231: Wealth, deductions from wealth by origin and taxable wealth on 31 December; only if the plan has
    /// deductions from wealth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wealth: Option<WealthBasis>,
    /// #274: Tax year of the tax bill a row of the year was taken over from (origin in the tooltip); missing for rows
    /// entered by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_bill: Option<i32>,
}

/// #231: Basis of the wealth tax of a year with deductions from wealth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WealthBasis {
    /// Wealth before the deductions (properties at their tax value, #229).
    pub wealth: f64,
    /// Row of the deductions from wealth on 31 December (prices of the start × index).
    pub ongoing: f64,
    /// One-off deductions from wealth of the tax year (nominal).
    pub one_off: f64,
    /// Wealth minus deductions, never negative. In the mode «Wohnort» the social deductions of the canton are applied
    /// on top inside the wealth curves.
    pub taxable: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PropertyEventKind {
    Purchase,
    Sale,
    EmergencySale,
    /// Renewal of a mortgage period (also with a lump sum, or not renewed because of an emergency sale).
    Renewal,
}

/// Property event with its amounts: purchase, sale, emergency sale and mortgage renewal in one list.
/// Amounts that do not apply are missing.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PropertyEvent {
    pub month: YearMonth,
    pub kind: PropertyEventKind,
    pub property: String,
    /// Purchase: price, equity (price − mortgage) and mortgage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mortgage: Option<f64>,
    /// Sale, emergency sale: sale proceeds (market value), mortgage paid off, property gain tax, net proceeds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proceeds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_repaid: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_tax: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net: Option<f64>,
    /// Renewal: affordability, mortgage before and after, lump sum, rate of the new period (average of the tranches).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affordable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_before: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debt_after: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lump_sum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    /// Sale other than the planned one (#407): its trigger with the values (emergency sale threshold, affordability
    /// at a renewal, buckets, care home); for a renewal, why it did not happen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Message>,
    /// Sale: what happens to the proceeds («Verkaufserlös reserviert für Kauf im Folgemonat» or withdrawal strategy applied at once).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Message>,
}

impl PropertyEvent {
    pub(super) fn new(month: YearMonth, kind: PropertyEventKind, property: &str) -> Self {
        PropertyEvent {
            month,
            kind,
            property: property.to_string(),
            price: None,
            equity: None,
            mortgage: None,
            proceeds: None,
            debt_repaid: None,
            gain_tax: None,
            net: None,
            affordable: None,
            debt_before: None,
            debt_after: None,
            lump_sum: None,
            rate: None,
            reason: None,
            note: None,
        }
    }
}

/// Basis of the bucket sizes in the 3-bucket strategy: net need per year = living costs + housing +
/// income tax − regular income (AHV, PK pension, earned income). Not included: one-off expenses,
/// amortization, property purchases, special taxes (property gain, lump sum and wealth tax).
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeedBasis {
    /// Reference year of the values.
    pub year: i32,
    /// «Januar, geplant» or «ab <Monat>, auf 12 Monate hochgerechnet».
    pub source: Message,
    /// Source of the living costs: «geplant» or «Guardrails» (#6).
    pub living_source: String,
    pub living: f64,
    pub housing: f64,
    /// #271: Care home costs; missing without a care home.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub care: f64,
    /// Income tax on the (extrapolated) annual income and the taxable yield of the wealth.
    pub income_tax: f64,
    /// #149: Taxable yield of the wealth per year (current balances × rates); raises the income tax, but is no
    /// receipt (it is part of the return). Missing without a yield.
    #[serde(skip_serializing_if = "is_zero_amount")]
    pub investment_yield: f64,
    /// AHV pension.
    pub ahv: f64,
    /// PK pension.
    pub pk: f64,
    /// Earned income.
    pub earned: f64,
    /// Pillar 3a contributions (#52).
    pub pillar3a: f64,
    /// Number of months the values were extrapolated from (12 = full year).
    pub months: u32,
}

impl NeedBasis {
    pub fn expenses(&self) -> f64 {
        self.living + self.housing + self.care + self.income_tax + self.pillar3a
    }
    /// Regular income: pensions and earned income.
    pub fn receipts(&self) -> f64 {
        self.ahv + self.pk + self.earned
    }
    /// Net need per year; never negative.
    pub fn need(&self) -> f64 {
        (self.expenses() - self.receipts()).max(0.0)
    }
}

/// Transfer between the buckets (1 = cash, 2 = bonds, 3 = stocks; 0 = from outside, e.g. an inflow).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BucketMove {
    pub from: u8,
    pub to: u8,
    pub amount: f64,
}

/// One application of the 3-bucket strategy (January refill, special case A, B or C) with derivation, return
/// criterion, transfers and bucket balances.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BucketRefill {
    pub month: YearMonth,
    /// Description of the occasion.
    pub reason: Message,
    /// Case triggered: «Januar», «A», «B» or «C».
    pub trigger: String,
    /// For A: months of the year already past, by which the target sizes are reduced (otherwise 0).
    pub passed_months: u32,
    pub basis: NeedBasis,
    pub need: f64,
    pub target1: f64,
    pub target2: f64,
    /// Stock return for the return condition (last 12 months, including the lead-in before the start) and its basis.
    pub stock_return: f64,
    pub return_basis: Message,
    pub threshold: f64,
    /// Stock return ≥ threshold (sales from bucket 3 are allowed). For A and C the criterion is ignored.
    pub condition_met: bool,
    /// The criterion was ignored (A, B and C).
    pub condition_ignored: bool,
    pub moves: Vec<BucketMove>,
    /// This month's expenses (ongoing and one-off), paid from bucket 1 after the refill.
    pub payment: f64,
    /// Balance of bucket 1 (cash), bucket 2 (bonds), bucket 3 (stocks) before and after the refill, each before the
    /// month's expenses.
    pub before: [f64; 3],
    pub after: [f64; 3],
}

/// Affordability check at the renewal of a mortgage period.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Renewal {
    pub month: YearMonth,
    pub property: String,
    /// The mortgage was affordable (no action needed).
    pub affordable: bool,
    /// Lump sum from wealth (0 if none was needed or none was possible).
    pub lump_sum: f64,
    pub debt_before: f64,
    /// Mortgage after the renewal (unchanged on an emergency sale; the property is sold in the following month).
    pub debt_after: f64,
    /// Trigger of the emergency sale with its values (#407): wealth too small for the lump sum or the emergency sale
    /// threshold undercut after it; `None`: no emergency sale.
    pub emergency_sale: Option<Message>,
}

fn is_zero_amount(v: &f64) -> bool {
    *v == 0.0
}

pub(crate) fn is_zero_count(n: &usize) -> bool {
    *n == 0
}

/// #214: Receives the months of a run in order (see [`Simulator::run_observed`] and `measure`). `summary` is the state
/// after the month: counters and the month of depletion so far.
pub trait MonthObserver {
    fn month(&mut self, record: &MonthRecord, summary: &Summary);
}

/// Deserializable for the evaluation of saved results (#209); fields missing in older results are 0.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Summary {
    /// Emergency sales in this run (for any reason).
    pub emergency_sales: usize,
    /// Lump sums because of insufficient affordability at renewals.
    pub lump_sums: usize,
    /// Emergency sales because of insufficient affordability at renewals.
    pub affordability_sales: usize,
    /// Renewals that were not affordable and were renewed in full only because of «Immobilien nie verkaufen» (#199).
    /// Missing in the JSON when 0.
    #[serde(skip_serializing_if = "is_zero_count")]
    pub unaffordable_renewals: usize,
    pub end_total: f64,
    pub end_liquid: f64,
    /// Total wealth and liquid wealth at the start of the simulation (before the first month), nominal.
    pub start_total: f64,
    pub start_liquid: f64,
    /// First month without liquid wealth and without property.
    pub depleted: Option<YearMonth>,
    pub total_at_retirement: Option<f64>,
    pub min_liquid: f64,
    pub min_liquid_month: Option<YearMonth>,
    pub pension_fund_monthly: f64,
    pub lumpsum_net: f64,
    pub lumpsum_tax: f64,
    pub taxes_total: f64,
    /// Total wealth at the end in prices of the start month.
    pub end_total_real: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimResult {
    pub label: Message,
    pub summary: Summary,
    pub events: Vec<Event>,
    /// All renewals of mortgage periods with the result of the affordability check.
    pub renewals: Vec<Renewal>,
    /// All property events (purchase, sale, emergency sale, renewal) in chronological order.
    pub property_events: Vec<PropertyEvent>,
    /// Applications of the 3-bucket strategy with derivation (empty for other strategies).
    pub bucket_refills: Vec<BucketRefill>,
    /// Only filled when computed with `record = true`.
    pub records: Vec<MonthRecord>,
    /// Pillar 3a payout plan per account (#55); only with `record = true`. Not part of the saved
    /// results; the preview passes it on separately.
    #[serde(skip)]
    pub pillar3a: Vec<Pillar3aView>,
    /// #249: Taxable wealth per tax year with the properties; only with `record = true`. Not part of the saved
    /// results; the preview passes it on separately.
    #[serde(skip)]
    pub wealth_tax: Vec<WealthTaxYear>,
}

/// #249: Taxable wealth of a tax year on 31 December, built up as in the tax return: wealth without properties,
/// per property the tax value (market value without a tax value) minus the mortgage, minus the deductions from wealth.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WealthTaxYear {
    pub year: i32,
    /// Cash, bonds and stocks (without pension fund and pillar 3a).
    pub liquid: f64,
    /// Owned properties on 31 December.
    pub properties: Vec<PropertyTax>,
    /// Row of the deductions from wealth (prices of the start × index) and one-off deductions of the year.
    pub ongoing: f64,
    pub one_off: f64,
    /// Wealth minus deductions, never negative (as for the wealth tax; in the mode «Wohnort» without the social
    /// deductions of the canton inside the tariffs).
    pub taxable: f64,
}

/// #249: One property in [`WealthTaxYear`].
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PropertyTax {
    /// Index in `realestate.properties`.
    pub index: usize,
    pub name: String,
    /// Market value.
    pub worth: f64,
    /// Value for the wealth tax: the tax value, without one the market value.
    pub tax_value: f64,
    /// An own tax value or the default (#273) applies; otherwise the market value.
    pub has_tax_value: bool,
    /// #273: The tax value is the default share of the market value (origin «Vorgabe»).
    pub default_tax_value: bool,
    pub mortgage: f64,
}
