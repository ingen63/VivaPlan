//! State of one run: start values and helpers (#319).

use super::*;

impl<'a> Run<'a> {
    /// #307: interest environment of this run.
    pub(super) fn env(&self) -> RateEnv<'a> {
        RateEnv {
            path: self.path,
            start: self.s.start,
            fixed_margin: self.s.afford.fixed_margin,
        }
    }

    #[allow(clippy::too_many_lines, reason = "existing before #320, list in #315")]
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
            share: s.share_curve.as_ref().map(|_| crate::state::Tracker::default()),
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
