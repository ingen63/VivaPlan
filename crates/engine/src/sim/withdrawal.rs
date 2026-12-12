//! Stock share, rebalancing and spending rules of the withdrawal strategy (#319).

use super::*;

impl<'a> Run<'a> {
    /// Stock share for the rebalancing in month `m` (index `k`), between 0 and 1: the course over time or (#218) the
    /// characteristic curve with the state of the run; `first` is the withdrawal per month before the first recorded
    /// month (start of the simulation).
    pub(super) fn stock_share(&mut self, m: YearMonth, k: usize, first: f64) -> f64 {
        let s = self.s;
        // #323: the tracker may also serve the own rule: take it only for a curve
        let Some(c) = &s.share_curve else {
            return s.stock_share.at(m).clamp(0.0, 1.0);
        };
        let Some(mut t) = self.share.take() else {
            return s.stock_share.at(m).clamp(0.0, 1.0);
        };
        if t.due(m.year(), c.monthly) {
            let x = self.state_input(c.input, m, k, &mut t, first);
            t.value = c.at(x).clamp(0.0, 1.0);
        }
        let share = t.value;
        self.share = Some(t);
        share
    }

    /// #218: value of a state variable in month `m` (index `k`).
    pub(super) fn state_input(
        &self,
        input: StateInput,
        m: YearMonth,
        k: usize,
        t: &mut crate::state::Tracker,
        first: f64,
    ) -> f64 {
        use crate::state::ratio;
        let liquid = self.cash + self.stocks + self.bonds;
        match input {
            StateInput::Age => f64::from(self.s.people[0].birth.until(m)) / 12.0,
            StateInput::LiquidReal => liquid / self.infl_idx,
            StateInput::WithdrawalRate => ratio(t.withdrawal_year(first), liquid),
            StateInput::FundedRatio => ratio(liquid / self.infl_idx, self.remaining_gap(m, k)),
            StateInput::StockReturn12m => self.stock_return(k).0,
            StateInput::Drawdown => {
                let i = (self.hist_off + k).min(self.stock_hist.len() - 1);
                t.drawdown(&self.stock_hist, i)
            }
        }
    }

    /// #218: remaining gap from month `m` (index `k`) until the end in prices of the start month: spending minus
    /// earned income, minus the pensions as known today (AHV and PK, from their start), without discounting.
    pub(super) fn remaining_gap(&self, m: YearMonth, k: usize) -> f64 {
        let s = self.s;
        let end = s.start.plus(s.months as i32);
        let mut cuts = vec![m];
        for c in &s.people {
            for at in [c.pk_at, c.ahv.at, Some(c.ahv.reference)].into_iter().flatten() {
                if m < at && at < end {
                    cuts.push(at);
                }
            }
        }
        cuts.sort();
        cuts.dedup();
        let mut pensions = 0.0;
        for (j, &a) in cuts.iter().enumerate() {
            let b = cuts.get(j + 1).copied().unwrap_or(end);
            let (ahv, pk) = self.pensions_at(a);
            pensions += (ahv + pk) * f64::from(a.until(b));
        }
        s.need_rest[k] - pensions / self.infl_idx
    }

    pub(super) fn rebalance(&mut self, reserve: f64, share: f64) {
        let total = self.cash + self.stocks + self.bonds;
        if total - reserve < 0.0 {
            self.cash = total;
            self.stocks = 0.0;
            self.bonds = 0.0;
        } else {
            let invest = total - reserve;
            self.cash = reserve;
            self.stocks = invest * share;
            self.bonds = invest * (1.0 - share);
        }
    }

    /// AHV and PK pension in month `mm` for planning the current year: running pensions as today, those not yet
    /// started from their date (PK pension estimated from today's balance).
    pub(super) fn pensions_at(&self, mm: YearMonth) -> (f64, f64) {
        let mut pk = 0.0;
        for (st, c) in self.people.iter().zip(&self.s.people) {
            pk += if st.retired {
                st.pk_pension
            } else if c.pk_at.is_some_and(|a| mm >= a) {
                (st.pk + st.pk_accrued) * (1.0 - c.pk_lumpsum) * c.pk_conversion / 12.0
            } else {
                0.0
            };
        }
        (self.ahv.projected(mm), pk)
    }

    /// Net need from the planned values of the current year from month `m` until December (at most until the end of the plan),
    /// extrapolated to 12 months; from 2026 the AHV with the 13th pension (#198). `housing_now` are this month's ongoing housing costs without amortization.
    #[allow(
        clippy::too_many_lines,
        reason = "net need: one sum per kind of income and expense of the current year"
    )]
    pub(super) fn plan_basis(&self, m: YearMonth, housing_now: f64, source: Message) -> NeedBasis {
        let s = self.s;
        let last = s.start.plus(s.months as i32 - 1);
        let (mut living, mut housing, mut ahv, mut pk, mut earned, mut p3a) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut care = 0.0;
        let mut per_person = [0.0; 2];
        // #131: the same deductions as the assessment
        let mut ded = YearDeductions::default();
        let mut n = 0u32;
        // #6: If a spending rule (guardrails) steers spending, the living costs come from it.
        let rule = s.dynamic.filter(|_| self.budget_on);
        // #364: shares of the 13th AHV pension of the months counted so far; paid in December as in `execute`
        let mut ahv13 = 0.0;
        for i in 0..(13 - m.month() as i32) {
            let mm = m.plus(i);
            if mm > last {
                break;
            }
            let (a, p) = self.pensions_at(mm);
            let thirteenth = if mm.year() >= AHV13_FROM_YEAR {
                ahv13 += a / 12.0;
                if mm.is_december() {
                    std::mem::take(&mut ahv13)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let care_mm = s.care_cost(mm, self.infl_idx);
            care += care_mm;
            ded.care += care_mm;
            living += match &rule {
                Some(d) => self.rule_living(
                    d,
                    mm,
                    a + thirteenth + p + s.earned(mm, self.infl_idx),
                    self.month_running + care_mm + s.pillar3a_contribution(mm, self.infl_idx, self.infl_idx_jan),
                    // #370: the limits count the housing costs without amortization
                    (self.month_running - self.month_amort).max(0.0),
                ),
                None => s.living_at(mm, self.infl_idx),
            };
            housing += housing_now;
            p3a += s.pillar3a_contribution(mm, self.infl_idx, self.infl_idx_jan);
            ahv += a;
            pk += p;
            earned += s.earned(mm, self.infl_idx);
            for (i, e) in per_person.iter_mut().enumerate().take(s.people.len()) {
                *e += s.person_earned(i, mm, self.infl_idx);
            }
            // the share of the income includes the 13th AHV pension as in the assessment (#198)
            let a13 = if mm.year() >= AHV13_FROM_YEAR {
                a * 13.0 / 12.0
            } else {
                a
            };
            s.add_deduction_month(&mut ded, mm, a13 + p + s.earned(mm, self.infl_idx));
            for (i, y) in ded.pillar3a.iter_mut().enumerate().take(s.people.len()) {
                *y += s.pillar3a_contribution_of(i, mm, self.infl_idx, self.infl_idx_jan);
            }
            self.add_indirect_amortization(&mut ded, mm);
            n += 1;
        }
        let f = if n > 0 { 12.0 / f64::from(n) } else { 0.0 };
        // #198: From 2026 the AHV of a year includes the 13th pension: 13 × the monthly pension, extrapolated 12 months
        // × 13/12 (household AHV already capped, no second cap); also for the income tax.
        if m.year() >= AHV13_FROM_YEAR {
            ahv *= 13.0 / 12.0;
        }
        let per_person = per_person.map(|e| e * f);
        ded.own_rate *= f;
        ded.care *= f;
        ded.pillar3a = ded.pillar3a.map(|y| y * f);
        // #149: taxable yield of a year on the current balances, like the assessment before the deductions
        let y = s.tax.taxes.investment_yield;
        let investment_yield = self.stocks * y.stocks + self.bonds * y.bonds;
        NeedBasis {
            year: m.year(),
            source,
            living_source: if rule.is_some() { "Guardrails" } else { "geplant" }.into(),
            living: living * f,
            housing: housing * f,
            care: care * f,
            income_tax: s
                .income_tax(
                    m,
                    (ahv + pk + earned) * f + investment_yield,
                    &per_person[..s.people.len().min(2)],
                    &YearDeductions {
                        pillar3a_index: Some(self.pillar3a_index()),
                        ..ded
                    },
                    self.tax_index(),
                )
                .0,
            ahv: ahv * f,
            pk: pk * f,
            earned: earned * f,
            pillar3a: p3a * f,
            investment_yield,
            months: n,
        }
    }

    /// #364: Indirect amortization of month `mm` as a pillar 3a contribution (a third of the quarterly amount), on the
    /// current balances and under the same condition as the assessment in `properties` (#131, #50, #341).
    pub(super) fn add_indirect_amortization(&self, ded: &mut YearDeductions, mm: YearMonth) {
        let s = self.s;
        if s.accounts.is_empty() {
            return;
        }
        for (j, p) in s.props.iter().enumerate() {
            if !self.props[j].active {
                continue;
            }
            let tranches = self.props[j].sched.as_deref().unwrap_or(&p.tranches);
            for (t, tr) in tranches.iter().enumerate() {
                let b = self.props[j].balances.get(t).copied().unwrap_or(0.0);
                let Some(x) = tr.periods.iter().find(|x| x.start <= mm && mm < x.end) else {
                    continue;
                };
                let a = tr.account.min(s.accounts.len() - 1);
                let after_ahv = s.accounts[a].end.is_some_and(|h| mm >= h);
                if x.amort_q > 0.0 && b > 0.0 && !x.direct && !after_ahv {
                    if let Some(y) = ded.pillar3a.get_mut(a) {
                        *y += x.amort_q / 3.0;
                    }
                }
            }
        }
    }

    /// Stock return for the return condition (#103): the last 12 months including the current one, as the ratio
    /// of the index levels; the path's lead-in supplies the months before the start. If it is missing entirely or partly (series
    /// starts later), the return since the earliest known level applies («since start»).
    pub(super) fn stock_return(&self, k: usize) -> (f64, &'static str) {
        let h = &self.stock_hist;
        // Before the month's return step (preview) the current month is missing: then the last available one applies
        let i = (self.hist_off + k).min(h.len() - 1);
        if i >= 12 {
            (h[i] / h[i - 12] - 1.0, "last 12 months")
        } else {
            (h[i] / h[0] - 1.0, "since start")
        }
    }

    /// Living costs of one month by the spending rule: withdrawal / 12 + savings + income and pensions − `costs`
    /// (housing, care, pillar 3a), limited by floor and ceiling. #334: With spending including housing, the limits are
    /// shares of the planned spending including the housing share, and they apply to living plus the actual housing
    /// costs `housing_paid` of the month (#370: without amortization); otherwise shares of the planned living costs.
    pub(super) fn rule_living(&self, d: &Dynamic, m: YearMonth, income: f64, costs: f64, housing_paid: f64) -> f64 {
        self.rule_living_bound(d, m, income, costs, housing_paid).0
    }

    /// As [`Self::rule_living`]; also tells whether the floor sets the living costs (#205).
    pub(super) fn rule_living_bound(
        &self,
        d: &Dynamic,
        m: YearMonth,
        income: f64,
        costs: f64,
        housing_paid: f64,
    ) -> (f64, bool) {
        let s = self.s;
        let (base, housing) = s.bound_base(m, self.infl_idx, housing_paid);
        let mut l = (self.budget / 12.0 + s.savings.at(m) + income - costs).max(0.0);
        if let Some(c) = d.ceiling {
            l = l.min((c * base - housing).max(0.0));
        }
        let mut at_floor = false;
        if let Some(f) = d.floor {
            let low = (f * base - housing).max(0.0);
            at_floor = low > l;
            l = l.max(low);
        }
        (l, at_floor)
    }

    /// Set the annual withdrawal at retirement and adjust it every January.
    #[allow(
        clippy::too_many_lines,
        reason = "dispatcher: one arm per withdrawal strategy setting the annual budget"
    )]
    pub(super) fn update_budget(&mut self, d: &Dynamic, m: YearMonth, k: usize) {
        // #6: Sale proceeds reserved for a purchase do not count towards the wealth of the spending rule.
        let liquid = (self.cash + self.stocks + self.bonds - self.reserved).max(0.0);
        if !self.budget_on {
            self.budget_on = true;
            self.strategy_started = true;
            self.budget_rate0 = match d.rule {
                Rule::Fixed { rate } => rate,
                Rule::Guardrails { initial, .. } => initial,
                Rule::Vpw {
                    horizon_age,
                    real_return,
                } => vpw_rate(real_return, horizon_age - self.s.age_at(m)),
                Rule::Endowment { rate, .. } => rate,
                Rule::Custom => 0.0,
            };
            self.budget = self.budget_rate0 * liquid;
            if let Rule::Custom = d.rule {
                self.start_custom(m, k, liquid);
            }
            self.budget_infl_idx = self.infl_idx;
            self.event(
                m,
                EventKind::Withdrawal,
                msg!(
                    event_withdrawal_start,
                    amount = self.budget,
                    rate = self.budget_rate0,
                    wealth = liquid,
                    currency = self.s.currency
                ),
            );
            return;
        }
        if m.month() != 1 && !self.apply_now {
            return;
        }
        // #361: In January the budget follows the inflation since it was last set (the first time since the start
        // month, not since the January before the retirement); an extra application during the year keeps it.
        let mut infl_factor = 1.0;
        if m.month() == 1 {
            infl_factor = self.infl_idx / self.budget_infl_idx;
            self.budget_infl_idx = self.infl_idx;
        }
        match d.rule {
            Rule::Custom => self.custom_step(m, k, liquid, infl_factor - 1.0),
            Rule::Fixed { rate } => self.budget = rate * liquid,
            Rule::Vpw {
                horizon_age,
                real_return,
            } => {
                self.budget = vpw_rate(real_return, horizon_age - self.s.age_at(m)) * liquid;
            }
            Rule::Endowment { rate, smoothing } => {
                self.budget = (1.0 - smoothing) * self.budget * infl_factor + smoothing * rate * liquid;
            }
            Rule::Guardrails {
                upper, lower, adjust, ..
            } => {
                // #239: Without liquid wealth there is no withdrawal rate: the budget stays and no guardrail event
                // (the used-up wealth is reported separately).
                if liquid <= 0.0 {
                    return;
                }
                let current = |b: f64| b / liquid;
                // After a losing year no inflation adjustment while the rate is above the initial rate.
                if !(self.stock_prev_year < 0.0 && current(self.budget) > self.budget_rate0) {
                    self.budget *= infl_factor;
                }
                let rate = current(self.budget);
                if rate > self.budget_rate0 * (1.0 + upper) {
                    self.budget *= 1.0 - adjust;
                    self.event(
                        m,
                        EventKind::Withdrawal,
                        msg!(
                            event_guardrail_cut,
                            adjust = adjust,
                            amount = self.budget,
                            rate = rate,
                            currency = self.s.currency
                        ),
                    );
                } else if rate < self.budget_rate0 * (1.0 - lower) {
                    self.budget *= 1.0 + adjust;
                    self.event(
                        m,
                        EventKind::Withdrawal,
                        msg!(
                            event_guardrail_raise,
                            adjust = adjust,
                            amount = self.budget,
                            rate = rate,
                            currency = self.s.currency
                        ),
                    );
                }
            }
        }
    }

    /// #323: Start of the withdrawal with the own rule: the first annual withdrawal, its rate on `liquid`.
    fn start_custom(&mut self, m: YearMonth, k: usize, liquid: f64) {
        self.budget_from = m;
        self.budget = 0.0;
        self.custom_step(m, k, liquid, 0.0);
        self.budget0 = self.budget;
        self.budget_rate0 = if liquid > 0.0 { self.budget / liquid } else { 0.0 };
    }

    /// #323: Computes the own rule in month `m` (index `k`): the annual withdrawal (below 0 counts as 0) and the value
    /// of the tree `memory`. A result that is not finite keeps the previous value and is logged as an event.
    fn custom_step(&mut self, m: YearMonth, k: usize, liquid: f64, inflation: f64) {
        let Some(rule) = &self.s.custom else {
            return;
        };
        let vars = self.custom_vars(rule, m, k, liquid, inflation);
        let budget = rule.budget.eval(&vars);
        let memory = rule.memory.as_ref().map_or(self.memory, |t| t.eval(&vars));
        if budget.is_finite() {
            self.budget = budget.max(0.0);
        }
        if memory.is_finite() {
            self.memory = memory;
        }
        if !budget.is_finite() || !memory.is_finite() {
            self.event(
                m,
                EventKind::Withdrawal,
                msg!(
                    event_custom_not_finite,
                    amount = self.budget,
                    currency = self.s.currency
                ),
            );
        }
    }

    /// #323: Values of the variables of the own rule ([`crate::custom::VARS`]); only those the rule reads.
    fn custom_vars(
        &mut self,
        rule: &crate::custom::Rule,
        m: YearMonth,
        k: usize,
        liquid: f64,
        inflation: f64,
    ) -> [f64; 15] {
        use crate::custom::Var;
        let mut v = [0.0; 15];
        let states = [
            (Var::Age, StateInput::Age),
            (Var::LiquidReal, StateInput::LiquidReal),
            (Var::WithdrawalRate, StateInput::WithdrawalRate),
            (Var::FundedRatio, StateInput::FundedRatio),
            (Var::StockReturn12m, StateInput::StockReturn12m),
            (Var::Drawdown, StateInput::Drawdown),
        ];
        let had = self.share.is_some();
        let mut t = self.share.take().unwrap_or_default();
        for (var, input) in states {
            if rule.uses(var) {
                v[var as usize] = self.state_input(input, m, k, &mut t, 0.0);
            }
        }
        if had {
            self.share = Some(t);
        }
        let s = self.s;
        v[Var::Liquid as usize] = liquid;
        v[Var::Planned as usize] = s.living_at(m, self.infl_idx) * 12.0;
        v[Var::PrevBudget as usize] = self.budget;
        v[Var::InitialBudget as usize] = self.budget0;
        v[Var::InitialRate as usize] = self.budget_rate0;
        v[Var::Inflation as usize] = inflation;
        v[Var::YearsLeft as usize] = s.months.saturating_sub(k) as f64 / 12.0;
        v[Var::YearsSinceStart as usize] = f64::from(self.budget_from.until(m)) / 12.0;
        v[Var::Memory as usize] = self.memory;
        v
    }
}
