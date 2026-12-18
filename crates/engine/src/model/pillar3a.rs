//! Pillar 3a: accounts, tranches, payout and its use (#398: module of `model`).

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PayoutUse {
    /// Repays the mortgage.
    #[default]
    Repay,
    /// Goes to the liquid wealth.
    Wealth,
    /// #301: Early withdrawal for owner-occupied home ownership (purchase, renovation); goes to the liquid wealth.
    Home,
}

impl PayoutUse {
    /// #301: Usages for which the law permits an early withdrawal at any age (BVV 3 Art. 3 para. 3): home ownership
    /// and repayment of the mortgage.
    pub fn allows_early(self) -> bool {
        matches!(self, PayoutUse::Home | PayoutUse::Repay)
    }
}

/// #301: Months between two early withdrawals for home ownership (BVV 3 Art. 3 para. 4: every five years).
pub const EARLY_WITHDRAWAL_GAP_MONTHS: i32 = 60;

/// #341: Months before the reference age from which the pillar 3a may be drawn, and the longest deferral after it while
/// the person is gainfully employed (BVV 3 Art. 3 para. 1).
pub const PILLAR3A_WINDOW_MONTHS: i32 = 60;

/// #341: Earliest ordinary payout of the pillar 3a: 5 years before the reference age.
pub fn pillar3a_earliest(birth: YearMonth) -> YearMonth {
    birth.plus(crate::ahv::REFERENCE_AGE_MONTHS - PILLAR3A_WINDOW_MONTHS)
}

/// #341: End of the pillar 3a (last month of the payout of the remainder; contributions and indirect amortization run
/// until before it): the reference age; with earned income in that month the first month without earned income, at
/// the latest 5 years after the reference age. `earning(m)`: the person has earned income in month `m`.
pub fn pillar3a_end(birth: YearMonth, earning: impl Fn(YearMonth) -> bool) -> YearMonth {
    let reference = birth.plus(crate::ahv::REFERENCE_AGE_MONTHS);
    (0..PILLAR3A_WINDOW_MONTHS)
        .map(|k| reference.plus(k))
        .find(|&m| !earning(m))
        .unwrap_or(reference.plus(PILLAR3A_WINDOW_MONTHS))
}

/// #478: End of the contributions to the pillar 3a: they need earned income, so they stop with it. Returns the first
/// month in `[from, end)` without earned income after a month with earned income (the last month with income is the
/// last one with a contribution; the month in which the income ends gets none). `None`: the income lasts until `end`
/// or there is no earned income at all in the period (plans without income keep their contributions).
pub fn pillar3a_contribution_end(
    from: YearMonth,
    end: YearMonth,
    earning: impl Fn(YearMonth) -> bool,
) -> Option<YearMonth> {
    let mut m = from;
    let mut earned = false;
    while m < end {
        if earning(m) {
            earned = true;
        } else if earned {
            return Some(m);
        }
        m = m.plus(1);
    }
    None
}

/// Deprecated pillar 3a on the mortgage (before #52); only for loading older files.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3a {
    pub balance: f64,
    pub rate: f64,
    pub payout: TimeRef,
    #[serde(rename = "use", default)]
    pub usage: PayoutUse,
}

fn wealth_use() -> PayoutUse {
    PayoutUse::Wealth
}

/// Pillar 3a of a person (#52): balance at the simulation start, contribution and payout plan. The remainder is
/// paid out at the latest in the month of the person's milestone «AHV-Bezug».
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aAccount {
    /// Person (id from `household.persons`).
    pub person: String,
    /// Balance at the simulation start.
    #[serde(default)]
    pub balance: f64,
    /// Interest or return per year.
    #[serde(default)]
    pub rate: f64,
    /// Contribution per year (0 to the maximum), monthly one twelfth, until before the AHV payout. Counts as spending.
    #[serde(default)]
    pub contribution: f64,
    /// #306: The contribution is in prices of the simulation start and rises with inflation, at most to the maximum of
    /// the year; `false`: nominal. Missing: yes with `indexedByDefault`, otherwise no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribution_indexed: Option<bool>,
    /// Planned payouts, at the earliest 5 years before the AHV payout; #301: with the usage `home` or `repay` at any
    /// age (early withdrawal). Ignored while `tranches.enabled` is on, except early withdrawals before that limit.
    #[serde(default)]
    pub payouts: Vec<Pillar3aPayout>,
    /// #300: Payout in yearly tranches instead of the payout plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranches: Option<Pillar3aTranches>,
    /// Usage of the remainder at the AHV payout (and of tranches).
    #[serde(rename = "use", default = "wealth_use")]
    pub usage: PayoutUse,
}

impl Pillar3aAccount {
    /// #300: The tranches when switched on.
    pub fn tranches_on(&self) -> Option<&Pillar3aTranches> {
        self.tranches.as_ref().filter(|t| t.enabled)
    }
}

/// #300: Payout of pillar 3a in yearly tranches, each in the birth month of the account holder. A tranche is the
/// balance of that month divided by the number of tranches left; the last one is the remainder. Simplification: one
/// account with partial payouts instead of one account per tranche (same taxes).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aTranches {
    /// Tranches instead of the payout plan.
    #[serde(default)]
    pub enabled: bool,
    /// Age of the first tranche.
    #[serde(default = "tranches_from_age")]
    pub from_age: u32,
    /// Tranches, one per year.
    #[serde(default = "tranches_count")]
    pub count: u32,
}

fn tranches_from_age() -> u32 {
    60
}

fn tranches_count() -> u32 {
    5
}

impl Pillar3aTranches {
    /// Month of tranche `n` (0-based): the birth month at the age `from_age + n`.
    pub fn month(&self, birth: YearMonth, n: u32) -> YearMonth {
        birth.plus(((self.from_age + n) * 12) as i32)
    }
}

/// Point in time of a 3a payout (#55): fixed date or age of the account holder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PayoutAt {
    /// Fixed date (`date`).
    #[default]
    Date,
    /// Age of the account holder (`years`).
    Age,
}

impl PayoutAt {
    fn is_date(&self) -> bool {
        *self == PayoutAt::Date
    }
}

/// Planned payout from pillar 3a.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Pillar3aPayout {
    /// «date» (default, also for older plans) or «age».
    #[serde(default, skip_serializing_if = "PayoutAt::is_date")]
    pub kind: PayoutAt,
    /// Month of the payout with `kind = date`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<YearMonth>,
    /// Age in decimal years with `kind = age` (61.5 = 61 years 6 months).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<f64>,
    /// Amount; missing: the whole balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(rename = "use", default = "wealth_use")]
    pub usage: PayoutUse,
}

impl Pillar3aPayout {
    /// Month of the payout; `None` if date or age is missing or the age is not between 0 and 150 years.
    pub fn month(&self, birth: Option<YearMonth>) -> Option<YearMonth> {
        match self.kind {
            PayoutAt::Date => self.date,
            PayoutAt::Age => {
                let y = self.years.filter(|y| (0.0..=150.0).contains(y))?;
                Some(birth?.plus((y * 12.0).round() as i32))
            }
        }
    }
}
