//! The monthly step of the simulation (#319): the order of the steps is the one in the module documentation.

use super::*;

impl<'a> Run<'a> {
    pub(super) fn execute(mut self, mut observer: Option<&mut dyn MonthObserver>) -> SimResult {
        self.initial_split();
        self.start_summary();
        self.ahv13_lead_in();
        for k in 0..self.s.months {
            if let Some(record) = self.month(k, observer.is_some()) {
                if let Some(o) = observer.as_deref_mut() {
                    o.month(&record, &self.summary);
                }
                if self.record {
                    self.records.push(record);
                }
            }
        }
        SimResult {
            label: self.path.label.clone(),
            summary: self.summary,
            events: self.events,
            renewals: self.renewals,
            property_events: self.property_events,
            bucket_refills: self.bucket_refills,
            records: self.records,
            pillar3a: self.p3a_view,
            wealth_tax: self.wealth_tax,
        }
    }

    /// Initial split with the values of the start month.
    fn initial_split(&mut self) {
        let s = self.s;
        let m = s.start;
        let mut running = 0.0;
        for (i, p) in s.props.iter().enumerate() {
            if !self.props[i].active {
                continue;
            }
            running += p.fix_costs;
            for (j, t) in p.tranches.iter().enumerate() {
                if let Some(x) = t.periods.iter().find(|x| x.start <= m && m < x.end) {
                    running +=
                        self.props[i].balances[j] * x.rate(self.path.saron[0], self.env()) / 12.0 + x.amort_q / 3.0;
                }
            }
        }
        // #54: Before retirement no withdrawal strategy applies; the holdings at the simulation start are
        // taken over unchanged. If someone is already retired, the strategy splits as before.
        if s.people.iter().any(|p| p.pk_at.is_some_and(|a| a <= m)) {
            // #368: uncovered spending as in the month: care home costs in, pensions (AHV, PK) out
            let (ahv, pk) = self.pensions_at(m);
            let gap =
                (s.planned_living(m) + running + s.care_cost(m, self.infl_idx) - s.earned(m, self.infl_idx) - ahv - pk)
                    .max(0.0);
            let share = self.stock_share(m, 0, gap);
            self.rebalance(gap * s.reserve.at(m), share);
        }
    }

    fn start_summary(&mut self) {
        let liquid = self.cash + self.stocks + self.bonds;
        let p3a: f64 = self.p3a.iter().sum();
        let pk: f64 = self.people.iter().map(|p| p.pk).sum();
        self.summary.start_liquid = liquid;
        self.summary.start_total = liquid + self.equity() + pk + p3a;
    }

    /// #190/AK3: The months of the start year before the simulation start count for the 13th AHV pension with the
    /// pensions due then (amounts at the start).
    fn ahv13_lead_in(&mut self) {
        let s = self.s;
        if s.start.year() >= AHV13_FROM_YEAR {
            for month in 1..s.start.month() {
                let (a, _) = self.pensions_at(YearMonth::new(s.start.year(), month));
                self.ahv13_centimes += ahv13_share_centimes(a);
            }
        }
    }

    /// Month `k`; returns its record if it is recorded or observed.
    fn month(&mut self, k: usize, observed: bool) -> Option<MonthRecord> {
        let m = self.s.start.plus(k as i32);
        let leftover = self.begin_month(k, m);
        // Events
        let mut f = MonthFlows {
            extras_out: self.book_extras(m),
            ..Default::default()
        };
        self.pk_payouts(m, &mut f.tax);
        self.care_entries(m);
        self.ahv_starts(m, k);
        (f.prop_cost, f.prop_running) = self.properties(k, m);
        // #52: The pillar 3a contribution counts as spending (like housing costs).
        f.p3a_in = self.pillar3a(m);
        self.month_p3a_in = f.p3a_in;
        if leftover {
            self.release_reservation();
        }
        // Order within the month: inflows, purchases/sales (above), then the strategy; once per month, also in January.
        self.apply_now = !self.apply_reasons.is_empty();
        self.cash_flows(k, m, &mut f);
        self.returns(k, m);
        self.pension_fund(m);
        self.taxes(k, m, &mut f);
        f.shortfall = self.check_emergency(m, &f);
        self.withdraw(k, m, &f);
        self.late_bookings(m, &mut f);
        let totals = self.evaluate(m, f.shortfall);
        (self.record || observed).then(|| self.month_record(m, f, &totals))
    }

    /// New month: collect occasions for applying the withdrawal strategy at once; sale proceeds reserved in the
    /// previous month are applied to the surplus after the purchase (`true`, then the strategy). Inflation monthly
    /// with the previous month's inflation. Amounts are in prices of the start month. The withdrawal budget follows in
    /// January with the accrued inflation, the AHV by the mixed index (#284).
    fn begin_month(&mut self, k: usize, m: YearMonth) -> bool {
        self.apply_reasons.clear();
        self.a_reasons.clear();
        self.month_out = 0.0;
        self.ledger = Ledger::default();
        self.inflow_log.clear();
        self.strategy_started = false;
        self.reserved_cash = 0.0;
        let mut leftover = false;
        if self.reserved_sale == Some(m.plus(-1)) {
            self.apply_reasons.push(msg!(reason_sale_surplus));
            self.reserved_sale = None;
            leftover = true;
        }
        self.month_capital_tax = 0.0;
        self.month_gain_tax = 0.0;
        if k > 0 {
            let before = self.active_worth();
            self.infl_idx *= (1.0 + self.path.inflation[k - 1]).max(0.0).powf(1.0 / 12.0);
            self.ledger.revaluation += self.active_worth() - before;
        }
        if m.month() == 1 && k > 0 {
            let factor = self.infl_idx / self.infl_idx_jan;
            self.infl_idx_jan = self.infl_idx;
            // #284: AHV by the mixed index every two years, also before the payout (#145: the cap once, not per person).
            self.ahv.index(m.year(), k as f64 / 12.0, factor);
        }
        leftover
    }

    /// One-off amounts of the month; returns the expenses among them.
    fn book_extras(&mut self, m: YearMonth) -> f64 {
        let s = self.s;
        let mut extras_out = 0.0;
        for (em, amount, label) in &s.extras {
            if *em == m {
                // #306: in prices of the start until the month of the amount (otherwise nominal)
                let amount = &(amount * if s.extras_indexed { self.infl_idx } else { 1.0 });
                self.cash += amount;
                self.ledger.extras += amount;
                if *amount < 0.0 {
                    extras_out -= amount;
                }
                if *amount > 0.0 {
                    self.mark_inflow(*amount, msg!(why_extra, label = label));
                    self.apply_reasons.push(msg!(reason_extra_inflow, label = label));
                }
                let text = msg!(
                    event_extra,
                    label = label,
                    amount = (*amount),
                    currency = self.s.currency
                );
                self.event(m, EventKind::Extra, text);
            }
        }
        extras_out
    }

    /// Suffix of an event for person `pi` (only with two persons).
    fn person_suffix(&self, pi: usize) -> crate::message::Arg {
        if self.s.people.len() > 1 {
            crate::message::arg(&msg!(suffix_person, n = pi + 1))
        } else {
            crate::message::Arg::Null
        }
    }

    /// Retirement: payout of the pension fund (lump sum, pension); the capital tax is added to `month_tax`.
    fn pk_payouts(&mut self, m: YearMonth, month_tax: &mut f64) {
        for pi in 0..self.people.len() {
            if !self.people[pi].retired && self.s.people[pi].pk_at.is_some_and(|a| m >= a) {
                self.pk_payout(pi, m, month_tax);
            }
        }
    }

    fn pk_payout(&mut self, pi: usize, m: YearMonth, month_tax: &mut f64) {
        let c = &self.s.people[pi];
        let (pk, accrued) = {
            let st = &mut self.people[pi];
            st.retired = true;
            let accrued = std::mem::take(&mut st.pk_accrued);
            st.pk += accrued;
            (st.pk, accrued)
        };
        self.ledger.pk_interest += accrued;
        let lump = pk * c.pk_lumpsum;
        let t = self.capital_tax(pi, m, lump);
        self.ledger.taxes += t;
        self.ledger.annuity += pk - lump;
        *month_tax += t;
        self.month_capital_tax += t;
        self.cash += lump - t;
        if lump - t > 0.0 {
            self.apply_reasons.push(msg!(reason_pk_payout));
            self.a_reasons.push(msg!(reason_pk_lump_sum));
            self.mark_inflow(lump - t, msg!(reason_pk_lump_sum));
        }
        let pension = pk * (1.0 - c.pk_lumpsum) * c.pk_conversion / 12.0;
        self.people[pi].pk_pension = pension;
        self.people[pi].pk = 0.0;
        self.summary.lumpsum_net += lump - t;
        self.summary.lumpsum_tax += t;
        self.summary.pension_fund_monthly += pension;
        // #444: without pension fund assets the event only names the retirement (no amounts of zero)
        let text = if pk <= 0.0 {
            msg!(event_retirement, who = self.person_suffix(pi))
        } else {
            msg!(
                event_pk_payout,
                who = self.person_suffix(pi),
                lump = lump,
                tax = t,
                pension = pension,
                currency = self.s.currency
            )
        };
        self.event(m, EventKind::Retirement, text);
    }

    /// #271: entry into the care home (before the start: in the start month)
    fn care_entries(&mut self, m: YearMonth) {
        let s = self.s;
        for &(entry, monthly, pi, indexed) in &s.care_homes.care {
            if entry.max(s.start) == m {
                let text = msg!(
                    event_care_home,
                    who = self.person_suffix(pi),
                    amount = (monthly * if indexed { self.infl_idx } else { 1.0 }),
                    currency = self.s.currency
                );
                self.event(m, EventKind::CareHome, text);
            }
        }
    }

    /// #191: AHV of the month (cap, reduction, supplement) and the start of a payout
    fn ahv_starts(&mut self, m: YearMonth, k: usize) {
        for pi in self.ahv.step(m, k == 0) {
            let pension = self.ahv.paid(pi);
            let text = msg!(
                event_ahv_start,
                who = self.person_suffix(pi),
                pension = pension,
                currency = self.s.currency
            );
            self.event(m, EventKind::AhvStart, text);
        }
    }

    /// Surplus of the reservation after the purchase: into bucket 3. #372: proceeds reserved in this month for a
    /// purchase in the following month stay reserved.
    fn release_reservation(&mut self) {
        let keep = self.reserved.min(self.reserved_cash);
        let rest = self.reserved - keep;
        self.reserved = keep;
        self.mark_inflow_from(4, rest, msg!(why_reservation_surplus));
    }

    /// Cash flows: income, pensions, inflows minus living costs, housing costs, care home costs and the pillar 3a
    /// contribution → cash.
    fn cash_flows(&mut self, k: usize, m: YearMonth, f: &mut MonthFlows) {
        let s = self.s;
        f.earned = s.earned(m, self.infl_idx);
        f.pk_pension = self.pk_pension();
        let ahv_monthly = self.ahv();
        // #190: the 13th AHV pension in December counts as AHV income (also for the income tax).
        f.ahv = ahv_monthly + self.thirteenth_ahv(m, ahv_monthly);
        f.income = f.earned + f.pk_pension + f.ahv;
        f.planned = s.living_at(m, self.infl_idx);
        // #271: care home costs with inflation (#306: or nominal)
        f.care = s.care_cost(m, self.infl_idx);
        // #6/#47: The spending rule applies from the retirement of the first person.
        (f.living, f.at_floor) = match s.dynamic {
            Some(d) if self.any_retired() => {
                self.update_budget(&d, m, k);
                // #370: the limits count the housing costs paid without amortization
                let housing_paid = (f.prop_cost - self.month_amort_paid).max(0.0);
                self.rule_living_bound(&d, m, f.income, f.prop_cost + f.p3a_in + f.care, housing_paid)
            }
            _ => (f.planned, false),
        };
        self.month_running = f.prop_running;
        self.cash += s.savings.at(m) + f.income - f.living - f.prop_cost - f.care - f.p3a_in;
        self.ledger.income += f.income;
        self.ledger.savings += s.savings.at(m);
        self.ledger.living += f.living;
        self.ledger.housing += f.prop_cost;
        self.ledger.care += f.care;
        self.year_ded.care += f.care;
        self.year_income += f.income;
        s.add_deduction_month(&mut self.year_ded, m, f.income);
        // #63 proposal of the canton, #152 large pillar 3a: earned income per person of the tax year.
        for (i, e) in self.year_earned.iter_mut().enumerate().take(s.people.len()) {
            *e += s.person_earned(i, m, self.infl_idx);
        }
    }

    /// Returns on stocks and bonds (as long as the portfolio is positive) and the indices.
    fn returns(&mut self, k: usize, m: YearMonth) {
        let wealth = self.cash + self.stocks + self.bonds;
        if wealth > 0.0 {
            // #149: taxable yield on the balances that earn this month's return (a part of it, no inflow)
            let y = self.s.tax.taxes.investment_yield;
            self.year_yield += (self.stocks * y.stocks + self.bonds * y.bonds) / 12.0;
            self.ledger.market += self.stocks * self.path.stocks[k] + self.bonds * self.path.bonds[k];
            self.stocks *= 1.0 + self.path.stocks[k];
            self.bonds *= 1.0 + self.path.bonds[k];
        }
        self.stock_idx *= 1.0 + self.path.stocks[k];
        self.stock_hist.push(self.stock_idx);
        self.bond_idx *= 1.0 + self.path.bonds[k];
        self.stock_year *= 1.0 + self.path.stocks[k];
        if m.is_december() {
            self.stock_prev_year = self.stock_year - 1.0;
            self.stock_year = 1.0;
        }
    }

    /// Pension fund: interest monthly on the balance at the start of the month, credited in December
    fn pension_fund(&mut self, m: YearMonth) {
        let s = self.s;
        for (st, c) in self.people.iter_mut().zip(&s.people) {
            if !st.retired {
                st.pk_accrued += st.pk * c.pk_interest.at(m) / 12.0;
                // #306: contributions in prices of the start (otherwise nominal)
                let contribution =
                    c.pk_contribution.at(m) * if c.pk_contribution_indexed { self.infl_idx } else { 1.0 };
                st.pk += contribution;
                self.ledger.pk_contributions += contribution;
                if m.is_december() {
                    self.ledger.pk_interest += st.pk_accrued;
                    st.pk += st.pk_accrued;
                    st.pk_accrued = 0.0;
                }
            }
        }
    }

    /// Taxes: assessed in December, paid in May of the following year (an open tax in the last month of the plan).
    /// #430: a plan ending before December assesses its last part year in its last month and pays it at once.
    fn taxes(&mut self, k: usize, m: YearMonth, f: &mut MonthFlows) {
        if m.month() == 5 {
            self.pay_pending(f);
        }
        let last = k + 1 == self.s.months;
        if m.is_december() || last {
            self.assess_year(m, f);
        }
        if last {
            self.pay_pending(f);
        }
        self.cash -= f.paid;
        self.ledger.taxes += f.paid;
        f.tax += f.paid;
        f.tax += std::mem::take(&mut self.event_tax);
        self.summary.taxes_total += f.tax;
    }

    fn pay_pending(&mut self, f: &mut MonthFlows) {
        f.paid += std::mem::take(&mut self.tax_pending);
        f.paid_income += std::mem::take(&mut self.pending_income);
        f.paid_wealth += std::mem::take(&mut self.pending_wealth);
    }

    /// December (#430: or the last month of the plan): assess the year's income and wealth tax. A part year (start or
    /// end of the plan) pays the share m/12 of the tax of a whole year, the income converted to 12 months for the rate.
    fn assess_year(&mut self, m: YearMonth, f: &mut MonthFlows) {
        let s = self.s;
        // #360: liquid wealth of 31 December, after this month's returns
        let wealth = self.cash + self.stocks + self.bonds;
        // #229: the wealth tax uses the tax value of the properties instead of the market value
        let taxable_wealth = wealth + self.tax_equity();
        let idx = self.tax_index();
        // #306: one-off deductions in prices of the start until their tax year (otherwise nominal)
        self.year_ded.one_off = s.one_off_deduction(m.year()) * if s.one_off_indexed { self.infl_idx } else { 1.0 };
        self.year_ded.pillar3a_index = Some(self.pillar3a_index());
        // #149: the taxable yield of the wealth counts to the income (both modes, before the deductions)
        f.assessed_yield = std::mem::take(&mut self.year_yield);
        let (ti, mut basis) = s.income_tax_of_year(
            m,
            self.year_income + f.assessed_yield,
            &self.year_earned[..s.people.len().min(2)],
            &self.year_ded,
            idx,
        );
        // #231: minus the deductions from wealth (in the mode «Wohnort» in addition to those of the canton)
        let one_off_idx = if s.one_off_wealth_indexed { self.infl_idx } else { 1.0 };
        let (taxable_wealth, wealth_basis) = s.taxable_wealth(m, taxable_wealth, idx, one_off_idx);
        // #430: the wealth tax of a part year: the share m/12 of the tax on the wealth at its end
        let tw = s.wealth_tax(m, taxable_wealth, idx) * taxes::part_year_share(self.year_ded.months);
        f.assessed_taxable = basis.taxable_canton;
        if s.tax.tax_basis && self.record {
            if s.tax.tax_values {
                basis.property_tax_value = Some(self.property_tax_value());
            }
            basis.wealth = wealth_basis;
            f.tax_basis = Some(basis);
        }
        if self.record {
            let wealth_tax = self.wealth_tax_year(m.year(), wealth, wealth_basis, taxable_wealth);
            self.wealth_tax.push(wealth_tax);
        }
        self.tax_pending += ti + tw;
        self.pending_income += ti;
        self.pending_wealth += tw;
        (f.assessed_income, f.assessed_wealth) = (ti, tw);
        self.year_income = 0.0;
        self.year_earned = [0.0; 2];
        self.year_ded = YearDeductions::default();
        self.year_capital.fill(0.0);
    }

    /// Check for an emergency sale (with the pensions after any indexing); returns the shortfall of the month.
    fn check_emergency(&mut self, m: YearMonth, f: &MonthFlows) -> f64 {
        let s = self.s;
        let liquid = self.cash + self.stocks + self.bonds;
        let shortfall = self.emergency_shortfall(m, f.living, f.prop_running, f.p3a_in);
        if !s.never_sell
            && liquid - s.emergency.at(m) * shortfall < 0.0
            && !self.props.iter().any(|p| p.emergency_pending)
        {
            // #407: the trigger with its values, shown with the emergency sale.
            let reason = msg!(
                reason_emergency_reserve,
                months = super::mortgage::threshold_months(s.emergency.at(m)),
                liquid = liquid,
                available = super::mortgage::covered_months(liquid, shortfall),
                gap = shortfall,
                currency = s.currency
            );
            if let Some(ps) = self.props.iter_mut().find(|p| p.active) {
                ps.emergency_pending = true;
                ps.emergency_reason = Some(reason);
            }
        }
        shortfall
    }

    /// Withdrawal strategy: «3-Topf» from retirement, otherwise «Standard».
    fn withdraw(&mut self, k: usize, m: YearMonth, f: &MonthFlows) {
        let s = self.s;
        // #218: withdrawal of the month for the characteristic curve (expenses minus income).
        if let Some(t) = &mut self.share {
            t.push_withdrawal(f.living + f.prop_cost + f.care + f.paid - f.income - s.savings.at(m));
        }
        match &s.buckets {
            Some(b) if self.any_retired() => {
                let one_off = f.extras_out + self.month_out;
                let pay = f.living + f.prop_cost + f.care + f.p3a_in + f.paid + one_off;
                let housing_now = (f.prop_running - self.month_amort).max(0.0);
                self.bucket_step(b, m, k, pay, one_off, housing_now);
            }
            _ => {
                // #54: Before retirement the app keeps the plan's cash amount (with inflation); the
                // surplus goes into the portfolio, a shortfall is refilled from the portfolio. From
                // retirement: the strategy's reserve («Standard» as entered, otherwise 3 months).
                // Sale proceeds reserved for the purchase in the following month stay liquid (not invested).
                let target = if self.any_retired() {
                    s.reserve.at(m) * f.shortfall.max(0.0)
                } else {
                    s.cash0 * self.infl_idx
                };
                let reserve = target + self.reserved_cash;
                let share = self.stock_share(m, k, 0.0);
                self.rebalance(reserve, share);
            }
        }
    }

    /// #367: an emergency sale in the look-ahead C comes after the taxes and housing costs of the month were booked:
    /// its gain tax and interest still belong to this month. Logs an additional application of the strategy outside
    /// January (in January the strategy applies anyway).
    fn late_bookings(&mut self, m: YearMonth, f: &mut MonthFlows) {
        let late_tax = std::mem::take(&mut self.event_tax);
        f.tax += late_tax;
        self.summary.taxes_total += late_tax;
        let late_interest = std::mem::take(&mut self.interest_late);
        f.prop_cost += late_interest;
        self.ledger.housing += late_interest;
        if self.apply_now && m.month() != 1 && !self.strategy_started && self.s.dynamic.is_some() && self.any_retired()
        {
            let text = msg!(event_strategy_applied, reasons = self.apply_reasons);
            self.event(m, EventKind::Withdrawal, text);
        }
    }

    /// Evaluation at the end of the month (an emergency sale in the 3-bucket strategy has changed the cash).
    fn evaluate(&mut self, m: YearMonth, shortfall: f64) -> Totals {
        let s = self.s;
        let liquid = self.cash + self.stocks + self.bonds;
        let equity = self.equity();
        let p3a: f64 = self.p3a.iter().sum();
        let pk: f64 = self.people.iter().map(|p| p.pk).sum();
        let total = liquid + equity + pk + p3a;
        if liquid < self.summary.min_liquid {
            self.summary.min_liquid = liquid;
            self.summary.min_liquid_month = Some(m);
        }
        // Depleted: debt or no more funds for uncovered expenses.
        if (liquid < -0.005 || (liquid <= 0.005 && shortfall > 0.0))
            && self.summary.depleted.is_none()
            && (s.never_sell || !self.props.iter().any(|p| p.active))
        {
            self.summary.depleted = Some(m);
            self.event(m, EventKind::Depleted, msg!(event_depleted));
        }
        // #340: warning when the liquid wealth falls below zero without depletion (an owned home is kept because
        // the emergency criterion does not apply, for example a tax payment while the income covers the costs).
        // #366: no warning if an emergency sale is triggered (it follows in the next month).
        if liquid < -0.005
            && self.summary.depleted.is_none()
            && !self.liquid_negative_noted
            && !self.props.iter().any(|p| p.emergency_pending)
        {
            self.liquid_negative_noted = true;
            let text = msg!(event_liquid_negative, amount = -liquid, currency = self.s.currency);
            self.event(m, EventKind::LiquidNegative, text);
        }
        if s.retire_at() == Some(m) {
            self.summary.total_at_retirement = Some(total);
        }
        self.summary.end_total = total;
        self.summary.end_total_real = total / self.infl_idx;
        self.summary.end_liquid = liquid;
        Totals {
            liquid,
            equity,
            pk,
            p3a,
            total,
        }
    }

    fn month_record(&self, m: YearMonth, f: MonthFlows, t: &Totals) -> MonthRecord {
        MonthRecord {
            month: m,
            age: self.s.age_at(m),
            cash: self.cash,
            stocks: self.stocks,
            bonds: self.bonds,
            liquid: t.liquid,
            property_equity: t.equity,
            pension_fund: t.pk,
            pillar3a: t.p3a,
            total: t.total,
            pillar3a_in: f.p3a_in,
            income: f.income,
            spending: f.living + f.prop_cost + f.care + f.p3a_in,
            taxes: f.tax,
            tax_income: f.paid_income,
            tax_wealth: f.paid_wealth,
            tax_capital: self.month_capital_tax,
            tax_gain: self.month_gain_tax,
            assessed_income: f.assessed_income,
            assessed_wealth: f.assessed_wealth,
            assessed_yield: f.assessed_yield,
            assessed_taxable: f.assessed_taxable,
            tax_basis: f.tax_basis,
            planned_spending: f.planned,
            withdrawal: f.living + f.prop_cost + f.care + f.p3a_in - f.income,
            earned: f.earned,
            pk_pension: f.pk_pension,
            ahv: f.ahv,
            housing: f.prop_cost,
            care: f.care,
            property_value: (0..self.props.len())
                .filter(|&i| self.props[i].active)
                .map(|i| self.worth(i))
                .sum(),
            mortgage: self
                .props
                .iter()
                .filter(|p| p.active)
                .map(|p| p.balances.iter().sum::<f64>())
                .sum(),
            price_index: self.infl_idx,
            stock_index: self.stock_idx,
            bond_index: self.bond_idx,
            ledger: self.ledger,
            at_floor: f.at_floor,
        }
    }
}

/// Amounts of one month (#319: passed between the steps of [`Run::month`]).
#[derive(Default)]
struct MonthFlows {
    /// Taxes paid this month (all kinds).
    tax: f64,
    /// Expenses among the one-off amounts.
    extras_out: f64,
    /// Housing costs (including amortization) and smoothed ongoing housing costs.
    prop_cost: f64,
    prop_running: f64,
    p3a_in: f64,
    earned: f64,
    pk_pension: f64,
    ahv: f64,
    income: f64,
    planned: f64,
    care: f64,
    living: f64,
    at_floor: bool,
    /// Income and wealth tax paid this month and their shares.
    paid: f64,
    paid_income: f64,
    paid_wealth: f64,
    /// Taxes assessed in December.
    assessed_income: f64,
    assessed_wealth: f64,
    assessed_yield: f64,
    assessed_taxable: f64,
    tax_basis: Option<TaxBasis>,
    /// Uncovered spending of the month (emergency criterion, reserve).
    shortfall: f64,
}

/// Wealth at the end of the month.
struct Totals {
    liquid: f64,
    equity: f64,
    pk: f64,
    p3a: f64,
    total: f64,
}
