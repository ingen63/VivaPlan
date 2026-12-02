//! #191: Flexible AHV payout: reduction for an early payout, supplement for a deferred payout.
//!
//! The plan holds the expected monthly AHV pension at the reference age (65), as the pension forecast of the
//! compensation office states it. If the person's AHV payout lies before or after the reference age, the simulation
//! computes with the pension adjusted by the rates of this file, for the whole payout duration (the AHV fixes the
//! reduction or supplement as an amount and adjusts it with the pensions; with the same inflation this equals the
//! percentage over the whole payout).
//!
//! Source: leaflet 3.04 «Flexibler Rentenbezug» of the AHV/IV information office, edition November 2025, valid from
//! 1 January 2026 (order number 3.04/d, 3.04-26/01): item 4 (reduction table for an early payout) and item 14
//! (supplement table for a deferral). Not included: partial early payout or deferral (20–80 %), the reduced rates and
//! the early payout from 62 for women of the transitional generation (born 1961–1969) and their lower reference age.

use crate::time::YearMonth;

/// Year from which the rates of this file apply (leaflet 3.04, edition November 2025, valid from 1 January 2026).
pub const RATES_VALID_FROM: i32 = 2026;

/// #284: Assumed real wage growth per year for the wage index of the mixed index, if the plan has none.
pub const REAL_WAGE_GROWTH_DEFAULT: f64 = 0.005;

/// #284: A price rise of more than this share since the previous January also adjusts the pensions in an even year.
pub const REVIEW_PRICE_RISE: f64 = 0.04;

/// Reference age in months (65 years).
pub const REFERENCE_AGE_MONTHS: i32 = 65 * 12;

/// Reduction in percent for an early payout of 0 to 24 months before the reference age (leaflet 3.04, item 4:
/// 6.8 % per year, month by month; the earliest payout is at 63, i.e. at most 24 months, 13.6 %).
pub const EARLY_REDUCTION_PCT: [f64; 25] = [
    0.0, 0.6, 1.1, 1.7, 2.3, 2.8, 3.4, 4.0, 4.5, 5.1, 5.7, 6.2, // 0 years, 0–11 months
    6.8, 7.4, 7.9, 8.5, 9.1, 9.6, 10.2, 10.8, 11.3, 11.9, 12.5, 13.0, // 1 year, 0–11 months
    13.6, // 2 years
];

/// Supplement in percent for a deferral of 1 year to 5 years in quarter steps (leaflet 3.04, item 14): index 0 =
/// 1 year (12–14 months), index 1 = 1 year 3 months (15–17 months), …, index 16 = 5 years.
pub const DEFERRAL_SUPPLEMENT_PCT: [f64; 17] = [
    5.2, 6.6, 8.0, 9.4, // 1 year, 0–2, 3–5, 6–8, 9–11 months
    10.8, 12.3, 13.9, 15.5, // 2 years
    17.1, 18.8, 20.5, 22.2, // 3 years
    24.0, 25.8, 27.7, 29.6, // 4 years
    31.5, // 5 years
];

/// Shortest deferral in months (1 year); a later payout less than one year after the reference age gets no supplement.
pub const MIN_DEFERRAL_MONTHS: i32 = 12;

/// Adjustment rate for a payout `offset` months after the reference age (negative = early payout): −0.136 for 24
/// months early, +0.171 for 36 months deferral, 0 at the reference age. An early payout of more than 24 months counts
/// as 24 months (13.6 %), a deferral of more than 5 years as 5 years (31.5 %); a deferral under one year gets nothing.
pub fn rate(offset: i32) -> f64 {
    if offset < 0 {
        let months = offset.unsigned_abs().min(24) as usize;
        -EARLY_REDUCTION_PCT[months] / 100.0
    } else if offset < MIN_DEFERRAL_MONTHS {
        0.0
    } else {
        let quarters = ((offset - MIN_DEFERRAL_MONTHS) / 3).min(16) as usize;
        DEFERRAL_SUPPLEMENT_PCT[quarters] / 100.0
    }
}

/// Months from the reference age of a person born in `birth` to the payout `at` (negative = early payout).
pub fn offset(birth: YearMonth, at: YearMonth) -> i32 {
    birth.plus(REFERENCE_AGE_MONTHS).until(at)
}

/// Reduction (negative) or supplement in whole francs for the pension `monthly` and the rate `rate` (leaflet 3.04,
/// examples 24–26: the amounts are rounded to francs).
pub fn amount(monthly: f64, rate: f64) -> f64 {
    (monthly * rate).round()
}

/// Monthly pension of a single person (no cap) with a payout `offset` months from 65: the entered pension at 65 plus the
/// reduction or supplement in whole francs ([`amount`]).
pub fn adjusted(monthly: f64, offset: i32) -> f64 {
    monthly + amount(monthly, rate(offset))
}

/// #191 (upgrade of older plans): pension at the reference age from an amount already adjusted for the payout,
/// rounded to the centime.
pub fn at_reference_age(adjusted: f64, offset: i32) -> f64 {
    (adjusted / (1.0 + rate(offset)) * 100.0).round() / 100.0
}

/// AHV of one person for [`Calc`].
#[derive(Clone, Debug)]
pub struct Person {
    /// Entered monthly pension at the reference age (65).
    pub entered: f64,
    /// Payout (`None` = never).
    pub at: Option<YearMonth>,
    /// Month in which the person reaches the reference age.
    pub reference: YearMonth,
    /// Adjustment to the mixed index (#284), also before the payout; `false`: nominal.
    pub indexed: bool,
}

impl Person {
    pub fn new(birth: YearMonth, entered: f64, at: Option<YearMonth>, indexed: bool) -> Self {
        Person {
            entered,
            at,
            reference: birth.plus(REFERENCE_AGE_MONTHS),
            indexed,
        }
    }
    /// Months of the payout after the reference age (negative = early payout).
    pub fn offset(&self) -> i32 {
        self.at.map_or(0, |a| self.reference.until(a))
    }
    pub fn rate(&self) -> f64 {
        rate(self.offset())
    }
    /// From this month the person counts for the cap of married couples: payout (also early) or reference age
    /// (also during a deferral). Never without a payout.
    pub fn entitled_from(&self) -> Option<YearMonth> {
        self.at.map(|a| a.min(self.reference))
    }
}

/// #280: Nominal floor of an indexed amount. AHV pensions never fall nominally: in a year of deflation the amount
/// stays, and later it rises only by the part of the index above its highest level so far (#284: the mixed index).
#[derive(Clone, Copy, Debug)]
struct Floor {
    /// Index since the start of the adjustment.
    level: f64,
    /// Highest `level` so far.
    peak: f64,
}

impl Default for Floor {
    fn default() -> Self {
        Floor { level: 1.0, peak: 1.0 }
    }
}

impl Floor {
    /// Applies the change `factor` of the index and returns the factor for the amount: max(1, index / highest index
    /// so far).
    fn adjust(&mut self, factor: f64) -> f64 {
        self.level *= factor;
        let applied = (self.level / self.peak).max(1.0);
        self.peak = self.peak.max(self.level);
        applied
    }
}

#[derive(Clone, Debug, Default)]
struct State {
    entitled: bool,
    started: bool,
    /// Pension at 65 (nominal; from the entitlement, adjusted to the mixed index).
    base: f64,
    /// Fixed reduction (negative) or supplement from the reference age or the end of the deferral (nominal).
    fixed: Option<f64>,
    /// Sum and number of the (capped) pensions during the early payout or deferral.
    acc_sum: f64,
    acc_n: f64,
    paid: f64,
}

/// #191: AHV of the household month by month, as the AHV computes it (leaflet 3.04, items 4, 11–14, 24–26):
/// - The cap of married couples acts on the pensions at 65 (not reduced, not increased) as soon as both are entitled
///   ([`Person::entitled_from`]); both pensions are cut proportionally.
/// - During an early payout the (capped) pension is reduced by the rate each month. From the reference age a fixed
///   reduction applies: the rate times the average of the (capped) pensions during the early payout.
/// - A deferral of at least one year gets a fixed supplement from the payout: the rate times the average of the
///   (capped) deferred pension. Reduction and supplement lie outside the cap.
/// - Amounts in whole francs. #284: The entered pensions and the cap are in values of the simulation start; pension
///   (also before the payout), cap, reduction and supplement follow the mixed index alike ([`Calc::index`]), never
///   below the nominal amount of the previous adjustment (#280, [`Floor`]).
#[derive(Clone, Debug)]
pub struct Calc {
    people: Vec<Person>,
    cap: Option<f64>,
    /// #284: Assumed real wage growth per year (fraction) for the wage index.
    real_wage: f64,
    /// #284: Price index since the simulation start.
    price: f64,
    /// #284: Mixed index at the last adjustment.
    mix: f64,
    /// #280: Mixed index and its highest level since the simulation start.
    floor: Floor,
    /// Factor of the indexed amounts since the simulation start (product of the adjustments).
    scale: f64,
    st: Vec<State>,
}

impl Calc {
    /// `cap`: cap of married couples (`None` for one person or unmarried couples).
    pub fn new(people: Vec<Person>, cap: Option<f64>) -> Self {
        let st = vec![State::default(); people.len()];
        Calc {
            people,
            cap: cap.filter(|_| st.len() > 1),
            real_wage: REAL_WAGE_GROWTH_DEFAULT,
            price: 1.0,
            mix: 1.0,
            floor: Floor::default(),
            scale: 1.0,
            st,
        }
    }

    /// #284: Assumed real wage growth per year (fraction) for the wage index of [`Calc::index`].
    pub fn with_real_wage(mut self, real_wage: f64) -> Self {
        self.real_wage = real_wage;
        self
    }

    /// #284: January of `year`, `years` after the simulation start, with the price `factor` since the previous
    /// January. Price index since the start × `factor`; wage index = price index × (1 + real wage growth)^years; mixed
    /// index = mean of both (Art. 33ter AHVG). The pensions follow the mixed index in January of odd years, and in an
    /// even year if prices rose by more than 4 % since the previous January ([`Calc::adjust`]).
    pub fn index(&mut self, year: i32, years: f64, factor: f64) {
        self.price *= factor;
        if year % 2 == 0 && factor <= 1.0 + REVIEW_PRICE_RISE {
            return;
        }
        let wage = self.price * (1.0 + self.real_wage).max(0.0).powf(years);
        let mix = (self.price + wage) / 2.0;
        self.adjust(mix / self.mix);
        self.mix = mix;
    }

    /// Adjustment by the change `factor` of the mixed index: entered pensions (also before the entitlement), pensions,
    /// reduction and supplement of indexed persons and the cap (if at least one person is indexed, #145) follow it
    /// alike. #280: never below the nominal amount of the previous adjustment; after a fall only the part of the
    /// index above its highest level counts ([`Floor`]).
    pub fn adjust(&mut self, factor: f64) {
        let applied = self.floor.adjust(factor);
        self.scale *= applied;
        for (st, p) in self.st.iter_mut().zip(&self.people) {
            if st.entitled && p.indexed {
                st.base *= applied;
                if let Some(f) = st.fixed.as_mut() {
                    *f *= applied;
                }
            }
        }
    }

    /// Entered pension of person `p` in today's nominal amount (in values of the start, adjusted if indexed).
    fn entered_now(&self, p: &Person) -> f64 {
        p.entered * if p.indexed { self.scale } else { 1.0 }
    }

    /// Factor of the cap since the simulation start: adjusted if at least one person is indexed.
    fn cap_scale(&self) -> f64 {
        if self.people.iter().any(|p| p.indexed) {
            self.scale
        } else {
            1.0
        }
    }

    /// Pensions at 65 after the cap, for the entitlements `entitled` and the pensions `base`.
    fn capped(&self, entitled: &[bool], base: &[f64]) -> Vec<f64> {
        let b: Vec<f64> = base
            .iter()
            .zip(entitled)
            .map(|(b, e)| if *e { *b } else { 0.0 })
            .collect();
        let sum: f64 = b.iter().sum();
        let cap_scale = self.cap_scale();
        match self.cap {
            Some(cap) if entitled.iter().all(|e| *e) && sum > cap * cap_scale => {
                b.iter().map(|x| x * cap * cap_scale / sum).collect()
            }
            _ => b,
        }
    }

    /// Month `m`: updates entitlement, payout, the cap and the reduction or supplement; returns the persons whose
    /// payout starts in `m`. `first`: first month of the simulation; the months of an early payout or deferral before
    /// it count with the pensions of `m` (#191/AK22).
    pub fn step(&mut self, m: YearMonth, first: bool) -> Vec<usize> {
        let mut started = vec![];
        let entered: Vec<f64> = self.people.iter().map(|p| self.entered_now(p)).collect();
        for (i, (st, p)) in self.st.iter_mut().zip(&self.people).enumerate() {
            if !st.entitled && p.entitled_from().is_some_and(|e| m >= e) {
                st.entitled = true;
                st.base = entered[i];
            }
            if !st.started && p.at.is_some_and(|a| m >= a) {
                st.started = true;
                started.push(i);
            }
        }
        let entitled: Vec<bool> = self.st.iter().map(|s| s.entitled).collect();
        let base: Vec<f64> = self.st.iter().map(|s| s.base).collect();
        let b = self.capped(&entitled, &base);
        for ((st, p), b) in self.st.iter_mut().zip(&self.people).zip(b) {
            st.paid = 0.0;
            let Some(at) = p.at.filter(|_| st.entitled) else {
                continue;
            };
            let rate = p.rate();
            // phase of the early payout (payout .. reference age) or of the deferral (reference age .. payout)
            let (from, to) = if at < p.reference {
                (at, p.reference)
            } else {
                (p.reference, at)
            };
            if first && from < m {
                let before = from.until(m.min(to)).max(0) as f64;
                st.acc_sum += before * b;
                st.acc_n += before;
            }
            if m < to {
                st.acc_sum += b;
                st.acc_n += 1.0;
                if st.started {
                    st.paid = b + amount(b, rate); // early payout: reduced each month
                }
                continue;
            }
            let fixed = *st.fixed.get_or_insert_with(|| {
                let avg = if st.acc_n > 0.0 { st.acc_sum / st.acc_n } else { b };
                amount(avg, rate)
            });
            st.paid = b + fixed;
        }
        started
    }

    /// Pension of person `i` in the last month of [`Calc::step`].
    pub fn paid(&self, i: usize) -> f64 {
        self.st[i].paid
    }

    /// Household AHV in the last month of [`Calc::step`].
    pub fn total(&self) -> f64 {
        self.st.iter().map(|s| s.paid).sum()
    }

    /// Estimated household AHV in a later month `m` (planning of the current year): today's amounts, pensions not yet
    /// due from their entitlement with the entered pension as adjusted so far, the cap and the reduction or supplement
    /// as known today.
    pub fn projected(&self, m: YearMonth) -> f64 {
        let entitled: Vec<bool> = self
            .st
            .iter()
            .zip(&self.people)
            .map(|(s, p)| s.entitled || p.entitled_from().is_some_and(|e| m >= e))
            .collect();
        let base: Vec<f64> = self
            .st
            .iter()
            .zip(&self.people)
            .map(|(s, p)| if s.entitled { s.base } else { self.entered_now(p) })
            .collect();
        let b = self.capped(&entitled, &base);
        self.st
            .iter()
            .zip(&self.people)
            .zip(b)
            .map(|((s, p), b)| match p.at {
                Some(at) if m >= at => {
                    if at < p.reference && m < p.reference {
                        b + amount(b, p.rate())
                    } else {
                        b + s.fixed.unwrap_or_else(|| amount(b, p.rate()))
                    }
                }
                _ => 0.0,
            })
            .sum()
    }
}

#[cfg(test)]
mod tests;
