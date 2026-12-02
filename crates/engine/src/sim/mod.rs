//! The monthly simulation.
//!
//! Order per calendar month:
//! 1. Inflation: every month by (1 + inflation)^(1/12) (spending, rents, property values); AHV
//!    follows in January with the inflation accrued since the previous January.
//! 2. Events: one-off amounts, retirement (lump sum, pension), AHV start, properties
//!    (emergency sale from the previous month, purchase or rent after a sale, purchase, mortgage periods,
//!    amortization, sale), pillar 3a.
//! 3. Cash flows: income, pensions, inflows minus living costs and housing costs → cash.
//!    Living costs include neither rent nor mortgage interest; interest accrues monthly and
//!    is paid together with amortization at quarter end (March, June, September, December).
//! 4. Returns on stocks and bonds (as long as the portfolio is positive).
//! 5. Pension fund: contributions; interest in December.
//! 6. December: assess the year's income and wealth tax; paid in May of the following year
//!    (an open tax is settled in the last month of the plan).
//! 7. Check for an emergency sale (carried out in the following month).
//! 8. Withdrawal strategy: «Standard» (cash reserve, the rest by stock share, monthly) or from
//!    retirement «3-Topf» (cash, bonds, stocks; refill in January).
//!
//! Second person: income, pension fund and AHV run per person; taxes, wealth and
//! spending apply to the household. The withdrawal strategies (except «Standard») start as soon as the first
//! person with a payout date is retired. Once both are entitled to an AHV pension, their pensions at 65 are capped for
//! married couples at `household.ahvCoupleCap` (#191: before the reduction or supplement, see [`crate::ahv::Calc`]).
//!
//! #191: The AHV pension is entered at the reference age (65); an early payout reduces it, a deferral increases it
//! by the rates of [`crate::ahv`] as fixed amounts in francs, for the whole payout duration and after the cap for married
//! couples (leaflet 3.04); the 13th pension rests on the pensions paid.
//!
//! #190: From 2026 the AHV pays a 13th pension in December: one twelfth of the (capped) household AHV paid
//! from January to December, each monthly share rounded to the centime, the sum to whole francs (circular
//! «13. Altersrente», margin numbers 4001–4005). It is only paid if a pension is due in December.
//!
//! Fixed withdrawal rate, guardrails, VPW and endowment determine living costs from the first person's retirement:
//! annual withdrawal = living costs + housing costs + pillar 3a contributions − income and pensions (before taxes). Sale proceeds reserved
//! for a purchase do not count towards the wealth used for withdrawals. With «3-Topf» and guardrails (#6) the
//! guardrails steer spending and the buckets steer investment; the buckets' net need is then based on the
//! guardrails' living costs.

use serde::{Deserialize, Serialize};

use crate::indexation::{Indexation, PropertyIndexation, RentIndexation};
use crate::market::MarketPath;
use crate::message::Message;
use crate::model::{
    Affordability, AfterLast, AmortMode, AmountMode, Buckets, PayoutUse, Plan, Property, PropertyStatus, RateKind,
    ReturnSource, StateInput, StateSeries, Strategy, Tranche, DEFAULT_TAX_VALUE_RATE,
};
use crate::resolve::{Curve, Resolver};
use crate::tax;
use crate::time::YearMonth;
use crate::validate::{self, Severity};
use crate::{Error, Result};

mod buckets;
mod compile;
mod month;
mod mortgage;
mod pillar3a;
mod property;
mod result;
mod run;
mod taxes;
#[cfg(test)]
mod tests;
mod views;
mod withdrawal;

pub use result::*;
pub use views::*;

/// Fixed cash reserve (months) for all strategies except «Standard».
pub const FIXED_RESERVE_MONTHS: f64 = 3.0;

/// #65: Rules of the property gain tax for one property.
#[derive(Clone, Debug)]
struct GainRule {
    def: Option<crate::model::PropertyGainTax>,
    /// Tax multiplier; it only has an effect if the rules set `use_multiplier`.
    multiplier: f64,
    /// Holding period in months (rule set of the canton); otherwise in full years (own rules).
    months: bool,
}

/// #131: Deductions of a tax year collected month by month: months with a proposal of the canton, own value and
/// pillar 3a contributions per person.
#[derive(Clone, Copy, Debug, Default)]
struct YearDeductions {
    months: u32,
    canton_months: u32,
    /// Sum of the own amounts per year over the months (divided by `months` at the end of the year).
    own_amount: f64,
    /// Sum of share × income of the months.
    own_rate: f64,
    /// #230: Sum of the additional amounts per year of the months with a proposal of the canton (divided by `months`).
    extra: f64,
    /// #344: Amounts per year of the rows that start in the tax year: counted in full, not per month.
    own_fixed: f64,
    /// #344: Additional amounts per year of the rows with a proposal of the canton that start in the tax year.
    extra_fixed: f64,
    /// #344: Start (`from`) of the row of the last month added, to count a row starting in the year only once.
    row_from: Option<i32>,
    /// #230: One-off deductions of the tax year (nominal); set at the assessment, not in the estimate of the net need.
    one_off: f64,
    pillar3a: [f64; 2],
    /// #306: Price index for the pillar 3a maximum (1 if it stays nominal); missing: the index of the tax tables.
    pillar3a_index: Option<f64>,
    /// #271: Care home costs of the tax year (nominal).
    care: f64,
    /// #274: Tax year of the tax bill of a row applied in the year (the last one).
    tax_bill: Option<i32>,
}

/// #271: Costs of illness (care home) are deductible as far as they exceed this share of the net income (simplified
/// rule for the federal tax and every canton).
pub const CARE_SELF_SHARE: f64 = 0.05;

/// #271: Deduction of the care home costs `care` from the net income `net` (income minus the other deductions).
pub fn care_deduction(care: f64, net: f64) -> f64 {
    (care - CARE_SELF_SHARE * net.max(0.0)).max(0.0)
}

/// #151: Compiled place of residence: applies from month `from` (index of `YearMonth`) until the next row.
#[derive(Clone, Debug)]
struct CLocation {
    from: i32,
    place: crate::model::TaxLocation,
    resolved: crate::taxdata::Resolved,
}

/// #131: Compiled row of the deductions from income.
#[derive(Clone, Copy, Debug)]
struct CDeduction {
    from: i32,
    kind: crate::model::DeductionKind,
    amount: f64,
    rate: f64,
    extra: f64,
    tax_bill: Option<i32>,
}

// ---------------------------------------------------------------------------------------------
// Compiled plan
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct SPeriod {
    start: YearMonth,
    end: YearMonth,
    index: usize,
    kind: RateKind,
    rate: f64,
    margin: f64,
    amort_q: f64,
    direct: bool,
}

/// #307: Interest environment of a run for the rates of the periods.
#[derive(Clone, Copy)]
struct RateEnv<'a> {
    path: &'a MarketPath,
    start: YearMonth,
    /// Margin of a period «from the interest environment» over the 10-year federal bonds.
    fixed_margin: f64,
}

impl RateEnv<'_> {
    /// Yield of the 10-year federal bonds (at least 0) in month `m` if it lies after the simulation start.
    fn yield_at(&self, m: YearMonth) -> Option<f64> {
        let k = m.0 - self.start.0;
        if k <= 0 {
            return None;
        }
        self.path
            .yield10
            .get(k as usize)
            .copied()
            .filter(|v| !v.is_nan())
            .map(|v| v.max(0.0))
    }
}

impl SPeriod {
    /// Rate p.a. with the SARON of the month; a period «from the interest environment» that starts after the simulation
    /// start takes the yield of its first month plus the margin, otherwise the entered rate.
    fn rate(&self, saron: f64, env: RateEnv) -> f64 {
        self.priced(saron, env).0
    }

    /// #307/AK4: Rate p.a. and where it comes from.
    fn priced(&self, saron: f64, env: RateEnv) -> (f64, Message) {
        match self.kind {
            RateKind::Fixed => (self.rate, msg!(rate_origin_fixed)),
            RateKind::Saron => {
                let base = saron.max(0.0);
                (
                    base + self.margin,
                    msg!(rate_origin_saron, base = base, margin = self.margin),
                )
            }
            RateKind::Market => match env.yield_at(self.start) {
                Some(base) => (
                    base + env.fixed_margin,
                    msg!(rate_origin_market, base = base, margin = env.fixed_margin),
                ),
                None => (self.rate, msg!(rate_origin_fixed)),
            },
        }
    }
}

#[derive(Clone, Debug)]
struct CTranche {
    name: String,
    amount: f64,
    periods: Vec<SPeriod>,
    repay_at: Option<YearMonth>,
    /// Person (index) whose pillar 3a receives the indirect amortization (#52), clamped to the existing accounts (#373).
    account: usize,
}

/// Point in time that results from a sale during the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trigger {
    None,
    /// After the sale of the last owned property.
    LastSale,
    /// After the sale of a specific property (index).
    SaleOf(usize),
}

/// #171: Basis of the stock return of the 3-bucket strategy as a message («last 12 months», «since start»).
fn return_basis(basis: &str) -> Message {
    if basis == "since start" {
        msg!(return_since_start)
    } else {
        msg!(return_last_12_months)
    }
}

/// Pillar 3a of one person (#52).
#[derive(Clone, Debug, Default)]
struct CAccount {
    /// Suffix for event texts with two persons (` (name)` as a message, otherwise empty).
    who: crate::message::Arg,
    balance: f64,
    rate_m: f64,
    /// Contribution per month (one twelfth of the annual contribution), until before the end of the pillar 3a.
    contribution_m: f64,
    /// #306: The contribution is in prices of the start and grows with inflation, at most to the maximum of the year.
    indexed: bool,
    /// #306: Maximum contribution per year in prices of the start (large pillar 3a without a pension fund).
    max: f64,
    /// Person (id), for displaying the payout plan.
    person: String,
    /// Planned payouts: month, amount (missing: whole balance), repay mortgage, row in the plan.
    payouts: Vec<(YearMonth, Option<f64>, bool, usize)>,
    /// #341: End of the pillar 3a (reference age, with earned income up to 5 years later): end of contributions and of
    /// indirect amortization, payout of the remainder.
    end: Option<YearMonth>,
    rest_repay: bool,
    /// #300: Payout in tranches instead of the payout plan: months of all tranches (the last one gets the remainder).
    tranches: Vec<YearMonth>,
}

#[derive(Clone, Debug)]
struct CProp {
    name: String,
    status: PropertyStatus,
    price: f64,
    bought: Option<YearMonth>,
    worth: f64,
    /// #229: Ratio of the tax value to the market value (1.0 without a tax value).
    tax_ratio: f64,
    /// #249: A tax value is entered or the default applies (otherwise the wealth tax uses the market value).
    has_tax_value: bool,
    /// #273: The tax value is the default share of the market value.
    default_tax_value: bool,
    infl_value: bool,
    infl_fix_costs: bool,
    /// #306: rent with inflation throughout, until moving in or nominal.
    infl_rent: RentIndexation,
    fix_costs: f64,
    buy: Option<YearMonth>,
    sell: Option<YearMonth>,
    rent_from: Option<YearMonth>,
    rent_until: Option<YearMonth>,
    rent: f64,
    /// Purchase or rent «nach Verkauf».
    buy_trigger: Trigger,
    rent_trigger: Trigger,
    /// Mortgage at purchase: maximum loan-to-value instead of the entered amounts.
    max_loan: bool,
    /// Periods, if the purchase date is known in advance (owned, planned purchase with date).
    tranches: Vec<CTranche>,
    /// Definition for purchases «nach Verkauf»; the periods are created only at the purchase.
    tranche_defs: Vec<Tranche>,
}

/// Income and pension of one person.
struct PersonCfg {
    birth: YearMonth,
    income: Curve,
    /// #58: Income in prices of the start, extrapolated with the path's price index.
    income_indexed: bool,
    /// #236: First month without earned income (milestone «Bezug Pensionskasse» of the person), if the switch is on.
    income_end: Option<YearMonth>,
    pk_contribution: Curve,
    /// #306: The contributions are in prices of the start (grow with the path's price index).
    pk_contribution_indexed: bool,
    pk_interest: Curve,
    pk_capital: f64,
    pk_lumpsum: f64,
    pk_conversion: f64,
    pk_at: Option<YearMonth>,
    /// #191: AHV of the person (entered pension at 65, payout, reference age; see [`crate::ahv::Calc`]).
    ahv: crate::ahv::Person,
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    Fixed {
        rate: f64,
    },
    Guardrails {
        initial: f64,
        upper: f64,
        lower: f64,
        adjust: f64,
    },
    Vpw {
        horizon_age: f64,
        real_return: f64,
    },
    Endowment {
        rate: f64,
        smoothing: f64,
    },
}

/// Share of wealth that uses it up evenly in `years` years at real return `r`.
fn vpw_rate(r: f64, years: f64) -> f64 {
    let n = years.max(1.0);
    let rate = if r.abs() < 1e-9 {
        1.0 / n
    } else {
        r / (1.0 - (1.0 + r).powf(-n))
    };
    rate.clamp(0.0, 1.0)
}

/// Fixed withdrawal rate or guardrails.
#[derive(Clone, Copy, Debug)]
struct Dynamic {
    rule: Rule,
    floor: Option<f64>,
    ceiling: Option<f64>,
}

pub struct Simulator {
    currency: String,
    pub start: YearMonth,
    pub end: YearMonth,
    months: usize,
    /// Main person, then (if present) the second person.
    people: Vec<PersonCfg>,
    /// Cap on a married couple's AHV pensions per month.
    couple_cap: Option<f64>,
    /// #284: Assumed real wage growth per year for the mixed index of the AHV.
    real_wage_growth: f64,
    /// #150: Unmarried couples pay the lump-sum tax per person; otherwise the household's lump sums add up.
    capital_per_person: bool,
    spending: Curve,
    /// #306: The living costs grow with inflation (otherwise nominal, exception).
    spending_indexed: bool,
    /// #306: One-off amounts, one-off deductions from income and from wealth grow with inflation.
    extras_indexed: bool,
    one_off_indexed: bool,
    one_off_wealth_indexed: bool,
    /// #66/#306: Tax tables and ongoing deductions grow with inflation; the pillar 3a maximum.
    tax_indexed: bool,
    pillar3a_max_indexed: bool,
    /// #53: Housing share of the entered living costs (prices of the start month) and factor of the variation (#362:
    /// 1 with a withdrawal rate, there it scales floor and ceiling).
    housing_share: f64,
    spending_factor: f64,
    /// #334: The entered spending includes housing: floor and ceiling refer to living plus actual housing costs.
    spending_includes_housing: bool,
    savings: Curve,
    stock_share: Curve,
    /// #218: the stock share as a characteristic curve over a state variable (then `stock_share` is not used).
    share_curve: Option<crate::state::StateLine>,
    /// #218: remaining spending minus earned income from month `k` until the end (prices of the start month), only
    /// with a curve over `fundedRatio`.
    need_rest: Vec<f64>,
    reserve: Curve,
    emergency: Curve,
    /// #196: Never sell a property (switch «Immobilien nie verkaufen»).
    never_sell: bool,
    /// #271: Care homes of the household.
    care_homes: CareHomes,
    stocks0: f64,
    bonds0: f64,
    cash0: f64,
    extras: Vec<(YearMonth, f64, String)>,
    props: Vec<CProp>,
    /// Pillar 3a per person (index as in `people`).
    accounts: Vec<CAccount>,
    /// Ids of the persons (for assigning the tranches to pillar 3a).
    person_ids: Vec<String>,
    /// Tax rules (tables, places of residence, deductions).
    tax: TaxRules,
    pub fixed: crate::market::FixedCurves,
    pub source: ReturnSource,
    afford: Affordability,
    /// 3-bucket strategy from retirement.
    buckets: Option<Buckets>,
    dynamic: Option<Dynamic>,
}

/// #319: Tax rules of the plan, compiled (part of [`Simulator`]).
struct TaxRules {
    taxes: crate::model::Taxes,
    /// #63: Tables and deductions of the place of residence (mode «Wohnort»); empty: own tables. #151: one row per
    /// place of residence, sorted by month; the first applies from the start.
    locations: Vec<CLocation>,
    /// #65: Property gain tax per property (index as in `props`); #151: per place of residence (index as in
    /// `locations`), with own rules a single entry.
    gain_rules: Vec<Vec<GainRule>>,
    /// #131: Rows of the deductions from income, sorted by month; pillar 3a deduction and its maximum per person.
    deductions: Vec<CDeduction>,
    /// #230: One-off deductions from income per tax year (nominal).
    one_off: Vec<(i32, f64)>,
    /// #231: Rows of the deductions from wealth (month, amount in prices of the start), sorted by month; one-off
    /// deductions from wealth per tax year (nominal). Both empty: wealth tax as before.
    wealth_deductions: Vec<(i32, f64)>,
    one_off_wealth: Vec<(i32, f64)>,
    deduct_pillar3a: bool,
    pillar3a_max: f64,
    /// #152: Persons without a pension fund (large pillar 3a) and its maximum.
    pillar3a_large: [bool; 2],
    pillar3a_max_large: f64,
    /// #131: Record the basis of the income tax (plans with deductions).
    tax_basis: bool,
    /// #229: A property (owned or planned) has a tax value; the basis then also shows the tax value of the properties.
    tax_values: bool,
}

/// #271: Care homes of the household, compiled (part of [`Simulator`]).
struct CareHomes {
    /// #271: Care home per person (index as in `people`): month of the entry and costs per month in prices of the start;
    /// #306: with inflation (otherwise nominal).
    care: Vec<(YearMonth, f64, usize, bool)>,
    /// #271: First month in which every person of the household lives in a care home (housing of the household ends).
    all_in_care: Option<YearMonth>,
    /// #271: Month of the sale of the properties because of the care home (`sell`, not with «Immobilien nie verkaufen»).
    care_sale: Option<YearMonth>,
}

impl Simulator {
    /// #218: fills `need_rest` if the stock share is a curve over `fundedRatio` (sum from the back).
    fn with_need_rest(mut self) -> Self {
        if self
            .share_curve
            .as_ref()
            .is_some_and(|c| c.input == StateInput::FundedRatio)
        {
            let mut rest = vec![0.0; self.months + 1];
            for k in (0..self.months).rev() {
                let m = self.start.plus(k as i32);
                rest[k] = rest[k + 1] + self.planned_living(m) + self.care_at(m) - self.earned(m, 1.0);
            }
            self.need_rest = rest;
        }
        self
    }

    /// Planned living costs without housing costs in month `m` in prices of the start month (#53): entered amount
    /// minus housing share, times the factor of the variation.
    fn planned_living(&self, m: YearMonth) -> f64 {
        (self.spending.at(m) - self.housing_share) * self.spending_factor
    }

    /// #271: Care home costs of the household in month `m` in prices of the start month.
    fn care_at(&self, m: YearMonth) -> f64 {
        self.care_homes.care.iter().filter(|c| m >= c.0).map(|c| c.1).sum()
    }

    /// #306: Planned living costs in month `m` as they are paid: with the price index `infl` or, as an exception,
    /// nominal.
    fn living_at(&self, m: YearMonth, infl: f64) -> f64 {
        self.planned_living(m) * if self.spending_indexed { infl } else { 1.0 }
    }

    /// #334: Reference of floor and ceiling in month `m` and the housing costs counted against it: with spending
    /// including housing the planned spending including the housing share (as entered, with inflation) and the actual
    /// housing costs `housing_paid` (#370: without amortization), otherwise the planned living costs and 0.
    fn bound_base(&self, m: YearMonth, infl: f64, housing_paid: f64) -> (f64, f64) {
        let planned = self.living_at(m, infl);
        if !self.spending_includes_housing {
            return (planned, 0.0);
        }
        let share = self.housing_share * if self.spending_indexed { infl } else { 1.0 };
        (planned + share, housing_paid)
    }

    /// #271/#306: Care home costs of the household in month `m` as they are paid (price index `infl`).
    fn care_cost(&self, m: YearMonth, infl: f64) -> f64 {
        self.care_homes
            .care
            .iter()
            .filter(|c| m >= c.0)
            .map(|c| c.1 * if c.3 { infl } else { 1.0 })
            .sum()
    }

    /// #271: Every person of the household lives in a care home in month `m`: no rent, no purchase or rent after a
    /// sale.
    fn in_care(&self, m: YearMonth) -> bool {
        self.care_homes.all_in_care.is_some_and(|a| m >= a)
    }

    /// Earned income of the household in this month; `infl_idx` is the path's price index since the start. If a
    /// person's income rises with inflation (#58), their amount is in prices of the start.
    fn earned(&self, m: YearMonth, infl_idx: f64) -> f64 {
        (0..self.people.len()).map(|i| self.person_earned(i, m, infl_idx)).sum()
    }

    /// Net earned income of person `i` in month `m`; #236: 0 from the end of the earned income on.
    fn person_earned(&self, i: usize, m: YearMonth, infl_idx: f64) -> f64 {
        let p = &self.people[i];
        if p.income_end.is_some_and(|end| m >= end) {
            return 0.0;
        }
        p.income.at(m) * if p.income_indexed { infl_idx } else { 1.0 }
    }

    /// #205: The spending rule has a floor (fixed rate, guardrails, VPW, endowment, 3 buckets with guardrails; floor > 0).
    pub fn has_floor(&self) -> bool {
        self.dynamic.is_some_and(|d| d.floor.is_some())
    }

    /// Last payout of a pension fund (retirement of the household).
    pub fn retire_at(&self) -> Option<YearMonth> {
        self.people.iter().filter_map(|p| p.pk_at).max()
    }

    /// #274: Index of the person whose pension fund payout is [`Simulator::retire_at`] (the last in the household).
    pub fn last_retiree(&self) -> Option<usize> {
        let at = self.retire_at()?;
        self.people.iter().position(|p| p.pk_at == Some(at))
    }

    /// #274: Tariffs and deduction rules of the place of residence of the tax year of month `m` (mode «Wohnort»).
    pub fn residence_of_year(&self, m: YearMonth) -> Option<&crate::taxdata::Resolved> {
        self.location_of_year(m).map(|l| &l.resolved)
    }

    pub fn months(&self) -> usize {
        self.months
    }

    /// Planned pillar 3a contributions in month `m` (until before the end of the person's pillar 3a, #341); `infl`, `infl_jan`: price
    /// index of the month and of January (#306).
    fn pillar3a_contribution(&self, m: YearMonth, infl: f64, infl_jan: f64) -> f64 {
        (0..self.accounts.len())
            .map(|i| self.pillar3a_contribution_of(i, m, infl, infl_jan))
            .sum()
    }

    /// #131: Planned pillar 3a contribution of person `i` in month `m`. #306/AK7: an indexed contribution grows with the
    /// price index `infl`, at most to the maximum of the year (maximum × price index of January `infl_jan`, if the
    /// maximum grows with inflation).
    fn pillar3a_contribution_of(&self, i: usize, m: YearMonth, infl: f64, infl_jan: f64) -> f64 {
        self.accounts
            .get(i)
            .filter(|a| a.end.is_none_or(|h| m < h))
            .map_or(0.0, |a| self.account_contribution(a, infl, infl_jan))
    }

    /// #306/AK7: Contribution of the account `a` in a month (see [`Self::pillar3a_contribution_of`]).
    fn account_contribution(&self, a: &CAccount, infl: f64, infl_jan: f64) -> f64 {
        if a.indexed {
            let max = a.max * if self.pillar3a_max_indexed { infl_jan } else { 1.0 };
            (a.contribution_m * infl).min(max / 12.0).max(0.0)
        } else {
            a.contribution_m
        }
    }

    pub fn age_at(&self, m: YearMonth) -> f64 {
        self.people[0].birth.until(m) as f64 / 12.0
    }

    pub fn run(&self, path: &MarketPath, record: bool) -> SimResult {
        self.run_observed(path, record, None)
    }

    /// #214: Like [`Simulator::run`]; `observer` receives every month as it is computed (also without `record`), so
    /// that metrics are collected without keeping the monthly records.
    pub fn run_observed(&self, path: &MarketPath, record: bool, observer: Option<&mut dyn MonthObserver>) -> SimResult {
        assert!(
            path.stocks.len() >= self.months,
            "Renditepfad ist kürzer als der Simulationszeitraum"
        );
        Run::new(self, path, record).execute(observer)
    }
}

// ---------------------------------------------------------------------------------------------
// One run
// ---------------------------------------------------------------------------------------------

struct PropState {
    active: bool,
    done: bool,
    price_paid: f64,
    /// Purchase month (for the holding period); unknown for owned property without a date.
    bought: Option<YearMonth>,
    balances: Vec<f64>,
    emergency_pending: bool,
    /// Reason for the emergency sale that was initiated.
    emergency_reason: Option<Message>,
    /// Periods of a purchase «nach Verkauf».
    sched: Option<Vec<CTranche>>,
    /// Month of the sale.
    sold: Option<YearMonth>,
    /// Purchase «nach Verkauf von …» was attempted.
    attempted: bool,
    /// Accrued mortgage interest not yet paid (due at quarter end).
    int_accr: f64,
    /// #306/AK3: Rent fixed at moving in (grows with inflation until then, nominal afterwards).
    rent_fixed: Option<f64>,
}

/// #190: First year with a 13th AHV pension (first payout December 2026).
pub const AHV13_FROM_YEAR: i32 = 2026;

/// #152: Large pillar 3a (without a pension fund): contributions and deduction up to this share of the earned income
/// (BVV 3 Art. 7 para. 1 lit. b).
pub const LARGE_PILLAR3A_SHARE: f64 = 0.2;

/// #190: Share of the 13th AHV pension of one month in centimes: one twelfth of the monthly pension, rounded to the
/// centime (half away from zero). #379: the pension is first rounded to whole centimes and then divided in integers,
/// so cases of half a centime round up (1'536.54 / 12 = 128.045 → 128.05).
fn ahv13_share_centimes(monthly: f64) -> f64 {
    let centimes = (monthly * 100.0).round() as i64;
    let share = (centimes.abs() + 6) / 12;
    (centimes.signum() * share) as f64
}

struct Run<'a> {
    s: &'a Simulator,
    path: &'a MarketPath,
    record: bool,
    /// #340: the warning «liquid wealth negative» is logged (once per run).
    liquid_negative_noted: bool,
    cash: f64,
    stocks: f64,
    bonds: f64,
    people: Vec<PersonState>,
    /// #191: AHV of the household (cap, reduction and supplement as the AHV computes them).
    ahv: crate::ahv::Calc,
    /// #190: Monthly shares of the 13th AHV pension accrued in the current calendar year, in centimes.
    ahv13_centimes: f64,
    /// Taxes from the month's events (3a payout, property gain).
    event_tax: f64,
    infl_idx: f64,
    /// Price index at the last January or the start (basis of the annual adjustments).
    infl_idx_jan: f64,
    /// Mortgage interest that fell due on a sale in the middle of a quarter.
    interest_settled: f64,
    /// #367: Mortgage interest of an emergency sale in the look-ahead C, already paid from `cash`; counts as
    /// housing costs of the same month.
    interest_late: f64,
    /// Assessed income and wealth tax not yet paid.
    tax_pending: f64,
    /// Shares of `tax_pending` (income and wealth tax) and of the current month's taxes by kind.
    pending_income: f64,
    pending_wealth: f64,
    month_capital_tax: f64,
    month_gain_tax: f64,
    year_income: f64,
    /// #149: Taxable yield of the wealth of the calendar year (part of the return, counts to the taxable income).
    year_yield: f64,
    /// #63: Earned income of the calendar year per person (mode «Wohnort»: deductions).
    year_earned: [f64; 2],
    /// #131: Deductions of the calendar year (rows, pillar 3a).
    year_ded: YearDeductions,
    /// Lump sums of the calendar year per taxpayer: one entry for the household, or one per person
    /// for unmarried couples (#150).
    year_capital: Vec<f64>,
    props: Vec<PropState>,
    /// Pillar 3a balance per person and whether the remainder has already been paid out (#52).
    p3a: Vec<f64>,
    p3a_done: Vec<bool>,
    /// Pillar 3a payout plan per account for display (#55), only with `record`.
    p3a_view: Vec<Pillar3aView>,
    /// #249: taxable wealth per tax year (only with `record`).
    wealth_tax: Vec<WealthTaxYear>,
    /// Pillar 3a contribution in this month.
    month_p3a_in: f64,
    /// Month in which, after the sale of the last property, a property is bought or rented.
    after_sale: Option<YearMonth>,
    renting: bool,
    events: Vec<Event>,
    renewals: Vec<Renewal>,
    property_events: Vec<PropertyEvent>,
    bucket_refills: Vec<BucketRefill>,
    /// Basis of the bucket sizes of the current year (set in January or at trigger A).
    basis: Option<NeedBasis>,
    /// External inflows of this month that are booked into bucket 3 after the returns (until then in `cash`).
    inflow3: f64,
    /// Booking journal of this month's inflows (from, to, amount, occasion); 0 = external, 4 = reservation. Written to
    /// the log by `flush_inflow`.
    inflow_log: Vec<(u8, u8, f64, Message)>,
    /// One-off expenses of this month outside the events (rest of the equity at a purchase, lump sums and
    /// mortgage repayments). They belong to the month's expenses and are paid only after the look-ahead.
    month_out: f64,
    /// #133: Ledger of the current month.
    ledger: Ledger,
    /// Reasons for special case A in this month.
    a_reasons: Vec<Message>,
    /// Reserved sale proceeds for a planned purchase; held in `cash`, but belongs to no bucket.
    reserved: f64,
    /// All buckets empty, no property left: bucket 1 may be negative, buckets 2 and 3 are shut down.
    phase8: bool,
    /// Stock index at the end of every month (for the return of the last 12 months), starting with the path's lead-in
    /// (#103): first the level before the first lead-in month, then one per lead-in month; the level at the end of
    /// month `k` is at `hist_off + k`.
    stock_hist: Vec<f64>,
    hist_off: usize,
    /// Amortization share of this month's ongoing housing costs (not part of the need).
    month_amort: f64,
    /// #370: Amortization paid in this month (at quarter end), part of the housing costs paid but not counted against
    /// floor and ceiling.
    month_amort_paid: f64,
    /// Occasions on which the withdrawal strategy is applied at once in this month (inflows, sale without a follow-up purchase).
    apply_reasons: Vec<Message>,
    /// The withdrawal strategy is applied this month in addition to the January application.
    apply_now: bool,
    /// The strategy started for the first time this month (retirement); this is already in the log.
    strategy_started: bool,
    /// Month in which sale proceeds were reserved for a purchase in the following month.
    reserved_sale: Option<YearMonth>,
    /// Reserved sale proceeds of the current month (stay liquid, are not invested).
    reserved_cash: f64,
    records: Vec<MonthRecord>,
    summary: Summary,
    /// «3-Topf»: buckets are split (from retirement).
    buckets_on: bool,
    /// Stock return in the current calendar year (factor) and in the previous year.
    stock_year: f64,
    stock_prev_year: f64,
    stock_idx: f64,
    bond_idx: f64,
    /// Ongoing housing costs of this month (for the living costs of the spending rule in the net need, #6).
    month_running: f64,
    /// Fixed rate or guardrails: annual withdrawal (nominal), initial rate and whether it applies.
    budget: f64,
    budget_rate0: f64,
    budget_on: bool,
    /// #361: inflation index at which the budget was last set or adjusted (start of the strategy, then each January).
    budget_infl_idx: f64,
    /// #218: state for the characteristic curve of the stock share (only if the plan has one).
    share: Option<crate::state::Tracker>,
}

/// Pension fund and AHV of one person in the run.
#[derive(Clone, Debug, Default)]
struct PersonState {
    pk: f64,
    /// Accrued PK interest, credited in December or at payout.
    pk_accrued: f64,
    retired: bool,
    pk_pension: f64,
}
