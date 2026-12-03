//! Properties of the month: purchase, sale, mortgage periods, amortization (#319).

use super::*;

impl<'a> Run<'a> {
    /// Sells property `i` in month `m`. `may_reserve`: the proceeds may be reserved for a follow-up purchase; false
    /// for the emergency sale in the look-ahead C, whose proceeds go into bucket 3 (#367).
    #[allow(
        clippy::too_many_lines,
        reason = "sale of a property: proceeds, taxes, mortgages, reservation and log in the order of the booking"
    )]
    pub(super) fn sell(&mut self, i: usize, m: YearMonth, kind: EventKind, may_reserve: bool) {
        let worth = self.worth(i);
        let debt: f64 = self.props[i].balances.iter().sum();
        // Holding period in months (#65: rule set of the canton) or in full years (own rules, as before); unknown for
        // owned property without a purchase date (no surcharge or reduction).
        // #151: rules of the place of residence in the month of the sale (one entry with own rules).
        let rules = &self.s.tax.gain_rules[i];
        let rule = &rules[self.s.location_index(m).min(rules.len() - 1)];
        let months = self.props[i]
            .bought
            .map(|b| b.until(m).max(0))
            .map(|h| if rule.months { h } else { h / 12 * 12 });
        let paid = self.props[i].price_paid;
        let gain_tax = tax::property_gain_tax_full(rule.def.as_ref(), worth - paid, paid, months, rule.multiplier);
        self.cash += worth - debt - gain_tax;
        self.ledger.taxes += gain_tax;
        self.interest_settled += std::mem::take(&mut self.props[i].int_accr);
        self.event_tax += gain_tax;
        self.month_gain_tax += gain_tax;
        let ps = &mut self.props[i];
        let reason = ps.emergency_reason.take();
        ps.active = false;
        ps.done = true;
        ps.emergency_pending = false;
        ps.sold = Some(m);
        ps.balances.iter_mut().for_each(|b| *b = 0.0);
        let emergency = kind == EventKind::EmergencySale;
        let name = self.s.props[i].name.clone();
        let mut pe = PropertyEvent::new(
            m,
            if kind == EventKind::EmergencySale {
                PropertyEventKind::EmergencySale
            } else {
                PropertyEventKind::Sale
            },
            &name,
        );
        pe.proceeds = Some(worth);
        pe.debt_repaid = Some(debt);
        pe.gain_tax = Some(gain_tax);
        pe.net = Some(worth - debt - gain_tax);
        // #407: every sale that is not the planned one names its trigger.
        let reason = if emergency {
            self.summary.emergency_sales += 1;
            Some(reason.unwrap_or_else(|| msg!(reason_emergency_criterion)))
        } else {
            reason
        };
        pe.reason = reason.clone();
        // Follow-up purchase next month: reserve the proceeds, apply the withdrawal strategy only after the purchase.
        // Otherwise the strategy is applied at once in the month of the sale.
        let net = worth - debt - gain_tax;
        if net > 0.0 {
            if !may_reserve {
                pe.note = Some(msg!(note_sale_emergency_pot3));
                self.mark_inflow(net, msg!(why_sale, name = name));
            } else if self.follow_up_purchase(i, m) {
                self.reserved_sale = Some(m);
                self.reserved_cash += net;
                self.reserved += net;
                self.mark_reservation(net, msg!(why_sale, name = name));
                pe.note = Some(msg!(note_sale_reserved));
                let text = msg!(
                    event_sale_reserved,
                    name = name,
                    amount = net,
                    currency = self.s.currency
                );
                self.event(m, EventKind::Withdrawal, text);
            } else {
                self.apply_reasons.push(msg!(reason_sale_no_follow_up, name = name));
                pe.note = Some(msg!(note_withdrawal_applied));
                self.mark_inflow(net, msg!(why_sale, name = name));
            }
        }
        self.property_events.push(pe);
        self.event(
            m,
            kind,
            match reason {
                Some(reason) if emergency => msg!(
                    event_emergency_sale,
                    name = name,
                    value = worth,
                    debt = debt,
                    tax = gain_tax,
                    currency = self.s.currency,
                    reason = reason
                ),
                Some(reason) => msg!(
                    event_sale_triggered,
                    name = name,
                    value = worth,
                    debt = debt,
                    tax = gain_tax,
                    currency = self.s.currency,
                    reason = reason
                ),
                None => msg!(
                    event_sale,
                    name = name,
                    value = worth,
                    debt = debt,
                    tax = gain_tax,
                    currency = self.s.currency
                ),
            },
        );
        if !self.props.iter().any(|p| p.active) {
            self.after_sale = Some(m.plus(1));
        }
    }

    /// Is a purchase of another property planned in the month after the sale of property `sold` (month `m`)?
    /// Counts the fixed purchase month M+1 and purchases «nach Verkauf» of this property or of the last property.
    pub(super) fn follow_up_purchase(&self, sold: usize, m: YearMonth) -> bool {
        // #271: everyone lives in a care home: no purchase «nach Verkauf»
        if self.s.in_care(m.plus(1)) {
            return false;
        }
        let other_active = self.props.iter().enumerate().any(|(j, p)| j != sold && p.active);
        self.s.props.iter().enumerate().any(|(j, p)| {
            if j == sold || p.status != PropertyStatus::Planned {
                return false;
            }
            let st = &self.props[j];
            if st.active || st.done || st.attempted {
                return false;
            }
            match p.buy_trigger {
                Trigger::None => p.buy == Some(m.plus(1)),
                Trigger::SaleOf(s) => s == sold,
                Trigger::LastSale => !other_active,
            }
        })
    }

    /// Purchases «nach Verkauf von …» in the month after the respective sale. Afterwards, if no
    /// property is owned any more: buy the next property «nach Verkauf», if affordable and
    /// financeable; otherwise the rents «nach Verkauf» start.
    pub(super) fn after_sales(&mut self, m: YearMonth) {
        let s = self.s;
        // #271: everyone lives in a care home: no purchase or rent «nach Verkauf» (also after an emergency sale)
        if s.in_care(m) {
            return;
        }
        for i in 0..s.props.len() {
            let Trigger::SaleOf(j) = s.props[i].buy_trigger else {
                continue;
            };
            let ps = &self.props[i];
            if ps.active || ps.done || ps.attempted || !self.props[j].sold.is_some_and(|sm| m > sm) {
                continue;
            }
            self.props[i].attempted = true;
            if !self.try_buy(i, m) {
                // Purchase not financeable: the purchase is dropped, the follow-up rules apply in the following month
                // (rent «nach Verkauf» of this property, further purchases «nach Verkauf» of it).
                self.props[i].done = true;
                self.props[i].sold = Some(m);
                let text = msg!(event_purchase_dropped, name = s.props[i].name);
                self.event(m, EventKind::Purchase, text);
                if !self.props.iter().any(|p| p.active) {
                    self.after_sale.get_or_insert(m);
                }
            }
        }
        if !self.after_sale.is_some_and(|a| m >= a) {
            return;
        }
        self.after_sale = None;
        if self.props.iter().any(|p| p.active) {
            return;
        }
        for i in 0..s.props.len() {
            let p = &s.props[i];
            if p.buy_trigger == Trigger::LastSale && !self.props[i].active && !self.props[i].done && self.try_buy(i, m)
            {
                return;
            }
        }
        if !self.renting && s.props.iter().any(|p| p.rent_trigger == Trigger::LastSale) {
            self.renting = true;
            let names: Vec<&str> = s
                .props
                .iter()
                .filter(|p| p.rent_trigger == Trigger::LastSale)
                .map(|p| p.name.as_str())
                .collect();
            self.event(m, EventKind::RentStart, msg!(event_rent_start, names = names));
        }
    }

    /// Is property `i` bought with a fixed purchase date in month `m`?
    pub(super) fn buys_in(&self, i: usize, m: YearMonth) -> bool {
        let p = &self.s.props[i];
        p.status == PropertyStatus::Planned && !self.props[i].active && !self.props[i].done && p.buy == Some(m)
    }

    /// Housing costs of this month (including amortization) and smoothed ongoing costs for the reserve.
    pub(super) fn properties(&mut self, k: usize, m: YearMonth) -> (f64, f64) {
        let mut h = Housing::default();
        self.month_amort = 0.0;
        self.month_amort_paid = 0.0;
        for i in 0..self.props.len() {
            if self.props[i].emergency_pending && self.props[i].active {
                self.sell(i, m, EventKind::EmergencySale, true);
            }
        }
        self.after_sales(m);
        // #374: first all properties without a purchase in this month (their sales are booked), then the purchases,
        // so that a purchase sees the proceeds of a sale in the same month regardless of the order of the properties.
        let n = self.props.len();
        for idx in 0..2 * n {
            let i = idx % n;
            if self.buys_in(i, m) != (idx >= n) {
                continue;
            }
            self.property_month(i, k, m, &mut h);
        }
        h.cost += std::mem::take(&mut self.interest_settled);
        (h.cost, h.running)
    }

    /// Property `i` in month `k` (`m`): purchase or rent, fix costs, mortgage periods, interest, amortization, sale.
    fn property_month(&mut self, i: usize, k: usize, m: YearMonth, h: &mut Housing) {
        let s = self.s;
        let p = &s.props[i];
        match p.status {
            PropertyStatus::Planned
                if p.max_loan && !self.props[i].active && !self.props[i].done && p.buy == Some(m) =>
            {
                self.try_buy(i, m);
            }
            PropertyStatus::Planned if !self.props[i].active && !self.props[i].done && p.buy == Some(m) => {
                self.buy_as_entered(i, m);
            }
            PropertyStatus::Rent => {
                if let Some(rent) = self.rent_due(i, m) {
                    if p.infl_rent == RentIndexation::UntilMoveIn {
                        self.props[i].rent_fixed.get_or_insert(rent);
                    }
                    h.cost += rent;
                    h.running += rent;
                }
            }
            _ => {}
        }
        if !self.props[i].active {
            return;
        }
        let fix = p.fix_costs * if p.infl_fix_costs { self.infl_idx } else { 1.0 };
        h.cost += fix;
        h.running += fix;
        // Periods of a purchase «nach Verkauf» are held in the run state; take them out briefly.
        let dynamic = self.props[i].sched.take();
        let tranches = dynamic.as_deref().unwrap_or(&p.tranches);
        // When a tranche renews its period, the bank re-checks the affordability of the whole mortgage.
        let renews = k > 0
            && tranches
                .iter()
                .enumerate()
                .any(|(j, t)| self.props[i].balances[j] > 0.0 && t.periods.iter().any(|x| x.index > 0 && x.start == m));
        // Not affordable and not payable: the mortgage is not renewed (emergency sale initiated).
        let renewed = !renews || self.renewal_affordability(i, m, k, tranches);
        let c = TrancheMonth {
            i,
            k,
            m,
            saron: self.path.saron[k],
            renewed,
            several: tranches.len() > 1,
        };
        for (j, t) in tranches.iter().enumerate() {
            self.tranche_month(&c, j, t, h);
        }
        self.props[i].sched = dynamic;
        // Interest accrues monthly and is paid at quarter end (the remainder at the end of the plan).
        if m.is_quarter_end() || k + 1 == s.months {
            h.cost += std::mem::take(&mut self.props[i].int_accr);
        }
        // #271: sale at the entry into the care home (once everyone lives in one); #407: with its trigger, also if
        // the property's own sale is «nie».
        if p.status != PropertyStatus::Rent && (p.sell == Some(m) || s.care_homes.care_sale == Some(m)) {
            // The planned sale has no trigger (a pending emergency sale is settled by it).
            self.props[i].emergency_reason = (p.sell != Some(m)).then(|| msg!(reason_care_home_sale));
            self.sell(i, m, EventKind::Sale, true);
        }
    }

    /// Purchase on the entered date with the entered mortgage.
    fn buy_as_entered(&mut self, i: usize, m: YearMonth) {
        let p = &self.s.props[i];
        let price = if p.infl_value { p.price * self.infl_idx } else { p.price };
        let ps = &mut self.props[i];
        ps.active = true;
        ps.price_paid = price;
        ps.bought = Some(m);
        for (b, t) in ps.balances.iter_mut().zip(&p.tranches) {
            *b = t.amount;
        }
        let debt: f64 = ps.balances.iter().sum();
        self.pay_equity(price - debt);
        self.renting = false;
        self.push_purchase(m, &p.name, price, debt);
        let text = msg!(
            event_purchase,
            name = p.name,
            price = price,
            mortgage = debt,
            currency = self.s.currency
        );
        self.event(m, EventKind::Purchase, text);
    }

    /// Tranche `j` of the property in the month: renewal of its period, repayment, interest and amortization.
    fn tranche_month(&mut self, c: &TrancheMonth, j: usize, t: &CTranche, h: &mut Housing) {
        let (i, m) = (c.i, c.m);
        let per = t.periods.iter().find(|x| x.start <= m && m < x.end);
        let b = self.props[i].balances[j];
        if let Some(x) = per {
            if x.index > 0 && x.start == m && b > 0.0 && c.k > 0 && c.renewed {
                self.period_event(c, t, x, b);
            }
        }
        if t.repay_at == Some(m) && b > 0.0 {
            self.repay_tranche(i, j, m, b);
            return;
        }
        // #50, #341: At the end of the pillar 3a an indirectly amortized tranche switches to direct; shown as an event
        // if it was amortized indirectly before and amortization continues from now on.
        if c.k > 0 && b > 0.0 {
            self.amortization_switch(c, t, per);
        }
        let rate = self.tranche_rate(t, m, c.saron).unwrap_or(0.0);
        let interest = b * rate / 12.0;
        self.props[i].int_accr += interest;
        h.running += interest;
        if let Some(x) = per {
            if x.amort_q > 0.0 && b > 0.0 {
                self.amortize(c, j, t, x, h);
            }
        }
    }

    /// Event of a new mortgage period of a tranche with balance `b`.
    fn period_event(&mut self, c: &TrancheMonth, t: &CTranche, x: &SPeriod, b: f64) {
        let (rate, origin) = x.priced(c.saron, self.env());
        let tn = c.tranche_name(t);
        let text = msg!(
            event_mortgage_period,
            name = self.s.props[c.i].name,
            tranche = tn,
            rate = rate,
            origin = origin,
            amount = b,
            currency = self.s.currency
        );
        self.event(c.m, EventKind::MortgageRenewal, text);
    }

    /// Repayment of tranche `j` (balance `b`) on its entered date.
    fn repay_tranche(&mut self, i: usize, j: usize, m: YearMonth, b: f64) {
        self.cash -= b;
        self.month_out += b;
        self.props[i].balances[j] = 0.0;
        let text = msg!(
            event_mortgage_repaid,
            name = self.s.props[i].name,
            amount = b,
            currency = self.s.currency
        );
        self.event(m, EventKind::MortgageRepayment, text);
    }

    /// #50, #341: event when an indirectly amortized tranche switches to direct at the end of the pillar 3a.
    fn amortization_switch(&mut self, c: &TrancheMonth, t: &CTranche, per: Option<&SPeriod>) {
        let s = self.s;
        let m = c.m;
        // #373: the account index is already clamped when compiling (compile_properties, purchase_schedule).
        let Some(acc) = s.accounts.get(t.account).filter(|acc| acc.end == Some(m)) else {
            return;
        };
        let was_indirect = t.periods.iter().any(|x| !x.direct && x.amort_q > 0.0 && x.start < m);
        if let Some(x) = per.filter(|x| x.amort_q > 0.0 && was_indirect) {
            let tn = c.tranche_name(t);
            let text = msg!(
                event_amortization_direct,
                name = s.props[c.i].name,
                tranche = tn,
                who = acc.who,
                amount = (x.amort_q * 4.0),
                currency = self.s.currency
            );
            self.event(m, EventKind::AmortizationSwitch, text);
        }
    }

    /// Amortization of tranche `j`: monthly share of the ongoing costs, paid at quarter end directly or indirectly.
    fn amortize(&mut self, c: &TrancheMonth, j: usize, t: &CTranche, x: &SPeriod, h: &mut Housing) {
        let s = self.s;
        let m = c.m;
        h.running += x.amort_q / 3.0;
        self.month_amort += x.amort_q / 3.0;
        if !m.is_quarter_end() {
            return;
        }
        // #50, #341: Indirect only until before the end of the person's pillar 3a; direct afterwards.
        let after_pillar3a_end = s
            .accounts
            .get(t.account)
            .is_some_and(|acc| acc.end.is_some_and(|h| m >= h));
        if x.direct || after_pillar3a_end || s.accounts.is_empty() {
            let b = self.props[c.i].balances[j];
            let a = x.amort_q.min(b);
            self.props[c.i].balances[j] -= a;
            h.cost += a;
            self.month_amort_paid += a;
            self.ledger.amortization += a;
        } else {
            self.p3a[t.account] += x.amort_q;
            // #131: indirect amortization is a pillar 3a contribution
            if let Some(y) = self.year_ded.pillar3a.get_mut(t.account) {
                *y += x.amort_q;
            }
            h.cost += x.amort_q;
            self.month_amort_paid += x.amort_q;
            self.ledger.amortization += x.amort_q;
        }
    }
}

/// Housing costs of the month and the smoothed ongoing costs (#319: added in the order of the bookings).
#[derive(Default)]
struct Housing {
    cost: f64,
    running: f64,
}

/// A property with mortgage in the month (#319).
struct TrancheMonth {
    i: usize,
    k: usize,
    m: YearMonth,
    saron: f64,
    /// The mortgage is renewed (or no period renews this month).
    renewed: bool,
    /// The property has several tranches (their names appear in the events).
    several: bool,
}

impl TrancheMonth {
    /// #393: Name of tranche `t` as a suffix of an event; nothing with a single tranche.
    fn tranche_name(&self, t: &CTranche) -> crate::message::Arg {
        if self.several {
            crate::message::arg(&msg!(suffix_name, name = t.name))
        } else {
            crate::message::Arg::Null
        }
    }
}
