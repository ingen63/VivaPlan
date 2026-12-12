//! State of one run: its types, start values and helpers (#319, #394).

use super::*;

/// State of one property in the run.
pub(super) struct PropState {
    pub(super) active: bool,
    pub(super) done: bool,
    pub(super) price_paid: f64,
    /// Purchase month (for the holding period); unknown for owned property without a date.
    pub(super) bought: Option<YearMonth>,
    pub(super) balances: Vec<f64>,
    pub(super) emergency_pending: bool,
    /// Reason for the emergency sale that was initiated.
    pub(super) emergency_reason: Option<Message>,
    /// Periods of a purchase «nach Verkauf».
    pub(super) sched: Option<Vec<CTranche>>,
    /// Month of the sale.
    pub(super) sold: Option<YearMonth>,
    /// Purchase «nach Verkauf von …» was attempted.
    pub(super) attempted: bool,
    /// Accrued mortgage interest not yet paid (due at quarter end).
    pub(super) int_accr: f64,
    /// #306/AK3: Rent fixed at moving in (grows with inflation until then, nominal afterwards).
    pub(super) rent_fixed: Option<f64>,
}

/// State of one run of the simulation over all months.
pub(super) struct Run<'a> {
    pub(super) s: &'a Simulator,
    pub(super) path: &'a MarketPath,
    pub(super) record: bool,
    /// #340: the warning «liquid wealth negative» is logged (once per run).
    pub(super) liquid_negative_noted: bool,
    pub(super) cash: f64,
    pub(super) stocks: f64,
    pub(super) bonds: f64,
    pub(super) people: Vec<PersonState>,
    /// #191: AHV of the household (cap, reduction and supplement as the AHV computes them).
    pub(super) ahv: crate::ahv::Calc,
    /// #190: Monthly shares of the 13th AHV pension accrued in the current calendar year, in centimes.
    pub(super) ahv13_centimes: f64,
    /// Taxes from the month's events (3a payout, property gain).
    pub(super) event_tax: f64,
    pub(super) infl_idx: f64,
    /// Price index at the last January or the start (basis of the annual adjustments).
    pub(super) infl_idx_jan: f64,
    /// Mortgage interest that fell due on a sale in the middle of a quarter.
    pub(super) interest_settled: f64,
    /// #367: Mortgage interest of an emergency sale in the look-ahead C, already paid from `cash`; counts as
    /// housing costs of the same month.
    pub(super) interest_late: f64,
    /// Assessed income and wealth tax not yet paid.
    pub(super) tax_pending: f64,
    /// Shares of `tax_pending` (income and wealth tax) and of the current month's taxes by kind.
    pub(super) pending_income: f64,
    pub(super) pending_wealth: f64,
    pub(super) month_capital_tax: f64,
    pub(super) month_gain_tax: f64,
    pub(super) year_income: f64,
    /// #149: Taxable yield of the wealth of the calendar year (part of the return, counts to the taxable income).
    pub(super) year_yield: f64,
    /// #63: Earned income of the calendar year per person (mode «Wohnort»: deductions).
    pub(super) year_earned: [f64; 2],
    /// #131: Deductions of the calendar year (rows, pillar 3a).
    pub(super) year_ded: YearDeductions,
    /// Lump sums of the calendar year per taxpayer: one entry for the household, or one per person
    /// for unmarried couples (#150).
    pub(super) year_capital: Vec<f64>,
    pub(super) props: Vec<PropState>,
    /// Pillar 3a balance per person and whether the remainder has already been paid out (#52).
    pub(super) p3a: Vec<f64>,
    pub(super) p3a_done: Vec<bool>,
    /// Pillar 3a payout plan per account for display (#55), only with `record`.
    pub(super) p3a_view: Vec<Pillar3aView>,
    /// #249: taxable wealth per tax year (only with `record`).
    pub(super) wealth_tax: Vec<WealthTaxYear>,
    /// Pillar 3a contribution in this month.
    pub(super) month_p3a_in: f64,
    /// Month in which, after the sale of the last property, a property is bought or rented.
    pub(super) after_sale: Option<YearMonth>,
    pub(super) renting: bool,
    pub(super) events: Vec<Event>,
    pub(super) renewals: Vec<Renewal>,
    pub(super) property_events: Vec<PropertyEvent>,
    pub(super) bucket_refills: Vec<BucketRefill>,
    /// Basis of the bucket sizes of the current year (set in January or at trigger A).
    pub(super) basis: Option<NeedBasis>,
    /// External inflows of this month that are booked into bucket 3 after the returns (until then in `cash`).
    pub(super) inflow3: f64,
    /// Booking journal of this month's inflows (from, to, amount, occasion); 0 = external, 4 = reservation. Written to
    /// the log by `flush_inflow`.
    pub(super) inflow_log: Vec<(u8, u8, f64, Message)>,
    /// One-off expenses of this month outside the events (rest of the equity at a purchase, lump sums and
    /// mortgage repayments). They belong to the month's expenses and are paid only after the look-ahead.
    pub(super) month_out: f64,
    /// #133: Ledger of the current month.
    pub(super) ledger: Ledger,
    /// Reasons for special case A in this month.
    pub(super) a_reasons: Vec<Message>,
    /// Reserved sale proceeds for a planned purchase; held in `cash`, but belongs to no bucket.
    pub(super) reserved: f64,
    /// All buckets empty, no property left: bucket 1 may be negative, buckets 2 and 3 are shut down.
    pub(super) phase8: bool,
    /// Stock index at the end of every month (for the return of the last 12 months), starting with the path's lead-in
    /// (#103): first the level before the first lead-in month, then one per lead-in month; the level at the end of
    /// month `k` is at `hist_off + k`.
    pub(super) stock_hist: Vec<f64>,
    pub(super) hist_off: usize,
    /// Amortization share of this month's ongoing housing costs (not part of the need).
    pub(super) month_amort: f64,
    /// #370: Amortization paid in this month (at quarter end), part of the housing costs paid but not counted against
    /// floor and ceiling.
    pub(super) month_amort_paid: f64,
    /// Occasions on which the withdrawal strategy is applied at once in this month (inflows, sale without a follow-up purchase).
    pub(super) apply_reasons: Vec<Message>,
    /// The withdrawal strategy is applied this month in addition to the January application.
    pub(super) apply_now: bool,
    /// The strategy started for the first time this month (retirement); this is already in the log.
    pub(super) strategy_started: bool,
    /// Month in which sale proceeds were reserved for a purchase in the following month.
    pub(super) reserved_sale: Option<YearMonth>,
    /// Reserved sale proceeds of the current month (stay liquid, are not invested).
    pub(super) reserved_cash: f64,
    pub(super) records: Vec<MonthRecord>,
    pub(super) summary: Summary,
    /// «3-Topf»: buckets are split (from retirement).
    pub(super) buckets_on: bool,
    /// Stock return in the current calendar year (factor) and in the previous year.
    pub(super) stock_year: f64,
    pub(super) stock_prev_year: f64,
    pub(super) stock_idx: f64,
    pub(super) bond_idx: f64,
    /// Ongoing housing costs of this month (for the living costs of the spending rule in the net need, #6).
    pub(super) month_running: f64,
    /// Fixed rate or guardrails: annual withdrawal (nominal), initial rate and whether it applies.
    pub(super) budget: f64,
    pub(super) budget_rate0: f64,
    pub(super) budget_on: bool,
    /// #361: inflation index at which the budget was last set or adjusted (start of the strategy, then each January).
    pub(super) budget_infl_idx: f64,
    /// #218: state for the characteristic curve of the stock share (only if the plan has one).
    pub(super) share: Option<crate::state::Tracker>,
    /// #323: Own rule: month of the start of the withdrawal, annual withdrawal then and the value of the tree `memory`.
    pub(super) budget_from: YearMonth,
    pub(super) budget0: f64,
    pub(super) memory: f64,
}

/// Pension fund and AHV of one person in the run.
#[derive(Clone, Debug, Default)]
pub(super) struct PersonState {
    pub(super) pk: f64,
    /// Accrued PK interest, credited in December or at payout.
    pub(super) pk_accrued: f64,
    pub(super) retired: bool,
    pub(super) pk_pension: f64,
}

impl<'a> Run<'a> {
    /// #307: interest environment of this run.
    pub(super) fn env(&self) -> RateEnv<'a> {
        RateEnv {
            path: self.path,
            start: self.s.start,
            fixed_margin: self.s.afford.fixed_margin,
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "constructor: initial state of every account of the run, one field after the other"
    )]
    pub(super) fn new(s: &'a Simulator, path: &'a MarketPath, record: bool) -> Self {
        Run {
            s,
            path,
            record,
            liquid_negative_noted: false,
            cash: s.cash0,
            stocks: s.stocks0,
            bonds: s.bonds0,
            people: s
                .people
                .iter()
                .map(|p| PersonState {
                    pk: p.pk_capital,
                    ..Default::default()
                })
                .collect(),
            ahv: crate::ahv::Calc::new(s.people.iter().map(|p| p.ahv.clone()).collect(), s.couple_cap)
                .with_real_wage(s.real_wage_growth),
            ahv13_centimes: 0.0,
            event_tax: 0.0,
            infl_idx: 1.0,
            infl_idx_jan: 1.0,
            interest_settled: 0.0,
            interest_late: 0.0,
            tax_pending: 0.0,
            pending_income: 0.0,
            pending_wealth: 0.0,
            month_capital_tax: 0.0,
            month_gain_tax: 0.0,
            year_income: 0.0,
            year_yield: 0.0,
            year_earned: [0.0; 2],
            year_ded: YearDeductions::default(),
            year_capital: vec![0.0; s.people.len().max(1)],
            props: s.props.iter().map(PropState::start).collect(),
            p3a: s.accounts.iter().map(|a| a.balance).collect(),
            p3a_done: vec![false; s.accounts.len()],
            wealth_tax: vec![],
            p3a_view: s.accounts.iter().map(Pillar3aView::start).collect(),
            month_p3a_in: 0.0,
            after_sale: None,
            renting: false,
            events: vec![],
            renewals: vec![],
            property_events: vec![],
            bucket_refills: vec![],
            basis: None,
            inflow3: 0.0,
            inflow_log: vec![],
            month_out: 0.0,
            ledger: Ledger::default(),
            a_reasons: vec![],
            reserved: 0.0,
            phase8: false,
            stock_hist: pre_levels(&path.pre_stocks, s.months),
            hist_off: path.pre_stocks.len() + 1,
            month_amort: 0.0,
            month_amort_paid: 0.0,
            apply_reasons: vec![],
            apply_now: false,
            strategy_started: false,
            reserved_sale: None,
            reserved_cash: 0.0,
            records: if record { Vec::with_capacity(s.months) } else { vec![] },
            summary: Summary {
                min_liquid: f64::INFINITY,
                ..Default::default()
            },
            buckets_on: false,
            stock_year: 1.0,
            stock_prev_year: 0.0,
            stock_idx: 1.0,
            bond_idx: 1.0,
            month_running: 0.0,
            budget: 0.0,
            budget_rate0: 0.0,
            budget_on: false,
            budget_infl_idx: 1.0,
            share: (s.share_curve.is_some() || s.custom_tracks()).then(crate::state::Tracker::default),
            budget_from: s.start,
            budget0: 0.0,
            memory: 0.0,
        }
    }

    pub(super) fn pk_pension(&self) -> f64 {
        self.people.iter().map(|p| p.pk_pension).sum()
    }

    /// AHV pensions of the household; for married couples together at most the cap.
    pub(super) fn ahv(&self) -> f64 {
        self.ahv.total()
    }

    /// #190: Accrues the share of the 13th AHV pension for month `m` (one twelfth of the household AHV `monthly`,
    /// rounded to the centime) and returns the 13th pension in December: the year's shares, rounded to whole francs.
    /// Not before [`AHV13_FROM_YEAR`]; nothing without a pension in December.
    pub(super) fn thirteenth_ahv(&mut self, m: YearMonth, monthly: f64) -> f64 {
        if m.year() < AHV13_FROM_YEAR {
            return 0.0;
        }
        self.ahv13_centimes += ahv13_share_centimes(monthly);
        if !m.is_december() {
            return 0.0;
        }
        let centimes = std::mem::take(&mut self.ahv13_centimes);
        if monthly > 0.0 {
            (centimes / 100.0).round()
        } else {
            0.0
        }
    }

    /// At least one person with a payout date is retired (start of the withdrawal phase for all strategies except
    /// «Standard», #6/#47).
    pub(super) fn any_retired(&self) -> bool {
        self.people
            .iter()
            .zip(&self.s.people)
            .any(|(p, c)| c.pk_at.is_some() && p.retired)
    }

    pub(super) fn event(&mut self, month: YearMonth, kind: EventKind, text: Message) {
        self.events.push(Event { month, kind, text });
    }

    pub(super) fn worth(&self, i: usize) -> f64 {
        let p = &self.s.props[i];
        let base = if p.status == PropertyStatus::Owned {
            p.worth
        } else {
            p.price
        };
        if p.infl_value {
            base * self.infl_idx
        } else {
            base
        }
    }

    /// #133: Market value of the owned properties.
    pub(super) fn active_worth(&self) -> f64 {
        (0..self.props.len())
            .filter(|&i| self.props[i].active)
            .map(|i| self.worth(i))
            .sum()
    }

    pub(super) fn equity(&self) -> f64 {
        (0..self.props.len())
            .filter(|&i| self.props[i].active)
            .map(|i| self.worth(i) - self.props[i].balances.iter().sum::<f64>())
            .sum()
    }

    /// #229: Tax value of the owned properties (market value × ratio of the tax value).
    pub(super) fn property_tax_value(&self) -> f64 {
        (0..self.props.len())
            .filter(|&i| self.props[i].active)
            .map(|i| self.worth(i) * self.s.props[i].tax_ratio)
            .sum()
    }

    /// #249: Taxable wealth of the tax year with the properties (preview).
    pub(super) fn wealth_tax_year(
        &self,
        year: i32,
        liquid: f64,
        basis: Option<WealthBasis>,
        taxable: f64,
    ) -> WealthTaxYear {
        let properties = (0..self.props.len())
            .filter(|&i| self.props[i].active)
            .map(|i| {
                let p = &self.s.props[i];
                let worth = self.worth(i);
                PropertyTax {
                    index: i,
                    name: p.name.clone(),
                    worth,
                    tax_value: worth * p.tax_ratio,
                    has_tax_value: p.has_tax_value,
                    default_tax_value: p.default_tax_value,
                    mortgage: self.props[i].balances.iter().sum(),
                }
            })
            .collect();
        let (ongoing, one_off) = basis.map_or((0.0, 0.0), |b| (b.ongoing, b.one_off));
        WealthTaxYear {
            year,
            liquid,
            properties,
            ongoing,
            one_off,
            taxable,
        }
    }

    /// #229: Taxable property wealth: tax value minus mortgage (without a tax value the same as [`Self::equity`]).
    pub(super) fn tax_equity(&self) -> f64 {
        (0..self.props.len())
            .filter(|&i| self.props[i].active)
            .map(|i| self.worth(i) * self.s.props[i].tax_ratio - self.props[i].balances.iter().sum::<f64>())
            .sum()
    }

    /// Lump sums in the same calendar year are added together for the rate: for the household, or per
    /// person (`person`) for unmarried couples (#150). #64: In the mode «Wohnort» the table of the place of residence
    /// applies (multipliers included); unmarried couples pay per person with the tariff for single persons.
    /// #151: place of residence in the month `m` of the payout (StHG Art. 4b para. 1).
    pub(super) fn capital_tax(&mut self, person: usize, m: YearMonth, amount: f64) -> f64 {
        let idx = self.tax_index();
        let (table, multiplier) = match self.s.location_at(m) {
            Some(l) => (&l.resolved.capital, 1.0),
            None => (&self.s.tax.taxes.capital, self.s.tax.taxes.multiplier),
        };
        let k = if self.s.capital_per_person {
            person.min(self.year_capital.len() - 1)
        } else {
            0
        };
        let before = tax::tax_indexed(table, self.year_capital[k], multiplier, idx);
        let after = tax::tax_indexed(table, self.year_capital[k] + amount, multiplier, idx);
        self.year_capital[k] += amount;
        // #134: With a table whose tax falls (warning of the validation) the increment would be negative.
        (after - before).max(0.0)
    }

    /// #306: Price index for the pillar 3a maximum (cumulative inflation since the start), 1.0 if it stays nominal.
    pub(super) fn pillar3a_index(&self) -> f64 {
        if self.s.pillar3a_max_indexed {
            self.infl_idx
        } else {
            1.0
        }
    }

    /// #66: Price index for the amounts of the tax tables (cumulative inflation since the simulation start) if the
    /// plan chose «tariffs with inflation»; otherwise 1.0 (tables in nominal francs).
    pub(super) fn tax_index(&self) -> f64 {
        if self.s.tax_indexed {
            self.infl_idx
        } else {
            1.0
        }
    }
}

/// Index levels of the lead-in (#103): the level before the first lead-in month, then one per lead-in month; the last is 1
/// (level at the start). Room for `months` further months.
pub(super) fn pre_levels(pre: &[f64], months: usize) -> Vec<f64> {
    let mut levels = Vec::with_capacity(pre.len() + 1 + months);
    levels.push(1.0);
    for r in pre.iter().rev() {
        let last = *levels.last().unwrap_or(&1.0);
        levels.push(last / (1.0 + r).max(1e-9));
    }
    levels.reverse();
    levels
}

impl PropState {
    /// State at the start: an owned property is active with its mortgage.
    pub(super) fn start(p: &CProp) -> Self {
        let owned = p.status == PropertyStatus::Owned;
        PropState {
            active: owned,
            done: false,
            price_paid: p.price,
            bought: if owned { p.bought } else { None },
            balances: p.tranches.iter().map(|t| if owned { t.amount } else { 0.0 }).collect(),
            emergency_pending: false,
            emergency_reason: None,
            sched: None,
            sold: None,
            attempted: false,
            int_accr: 0.0,
            rent_fixed: None,
        }
    }
}

impl Pillar3aView {
    /// Empty payout plan of an account (#55).
    fn start(a: &CAccount) -> Self {
        Pillar3aView {
            person: a.person.clone(),
            end: a.end,
            ..Default::default()
        }
    }
}
