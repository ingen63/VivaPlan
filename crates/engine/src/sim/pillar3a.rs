//! Pillar 3a of the run (#52) (#319).

use super::*;

impl<'a> Run<'a> {
    /// Pillar 3a (#52): interest, contribution until before the end of the pillar 3a (#341: reference age, with earned
    /// income up to 5 years later), planned payouts and payout of the remainder in the month of the end. Returns the month's contribution (it counts as spending).
    #[allow(
        clippy::too_many_lines,
        reason = "monthly rule of pillar 3a: interest, contribution, planned payouts and the remainder in the order of the booking"
    )]
    pub(super) fn pillar3a(&mut self, m: YearMonth) -> f64 {
        let s = self.s;
        let mut paid_in = 0.0;
        for a in 0..s.accounts.len() {
            let c = &s.accounts[a];
            if self.p3a_done[a] {
                continue;
            }
            self.ledger.p3a_interest += self.p3a[a] * c.rate_m;
            self.p3a[a] *= 1.0 + c.rate_m;
            // #306/AK7: in prices of the start, at most the maximum of the year
            if let Some(contribution) = self.p3a_contribution(a, m) {
                self.p3a[a] += contribution;
                paid_in += contribution;
                if let Some(y) = self.year_ded.pillar3a.get_mut(a) {
                    *y += contribution;
                }
            }
            if self.record {
                self.p3a_view[a].balances.push(self.p3a[a]);
            }
            for &(date, amount, repay, j) in &c.payouts {
                if date != m || c.end.is_some_and(|h| date > h) {
                    continue;
                }
                let available = self.p3a[a];
                let gross = amount.unwrap_or(available).min(available);
                if let Some(want) = amount.filter(|w| *w > available + 0.005) {
                    self.event(
                        m,
                        EventKind::Pillar3aPayout,
                        msg!(
                            event_pillar3a_short,
                            who = c.who,
                            planned = want,
                            available = available,
                            currency = self.s.currency
                        ),
                    );
                }
                self.pay_out_3a(a, m, gross, repay, msg!(payout));
                if self.record {
                    let after = self.p3a[a];
                    self.p3a_view[a].payouts.push(Pillar3aPayoutView {
                        index: j,
                        month: m,
                        before: available,
                        paid: gross,
                        after,
                    });
                }
            }
            // #300/AK2: tranche = balance of the month divided by the tranches left; the last one is the remainder.
            if let Some(n) = c.tranches.iter().position(|&t| t == m) {
                if c.end.is_none_or(|h| m <= h) {
                    let left = c.tranches.len() - n;
                    let gross = self.p3a[a] / left as f64;
                    let what = msg!(payout_tranche, n = n + 1, count = c.tranches.len());
                    self.pay_out_3a(a, m, gross, c.rest_repay, what);
                }
            }
            if c.end.is_some_and(|h| m >= h) {
                let rest = self.p3a[a];
                if rest > 0.005 {
                    self.pay_out_3a(a, m, rest, c.rest_repay, msg!(payout_rest));
                }
                if self.record {
                    self.p3a_view[a].rest = Some(Pillar3aRest {
                        month: m,
                        amount: rest.max(0.0),
                    });
                }
                self.p3a[a] = 0.0;
                self.p3a_done[a] = true;
            }
        }
        paid_in
    }

    /// Payout from pillar 3a with lump-sum tax; if requested, first to the tranches with indirect
    /// amortization into this account, the rest into wealth.
    pub(super) fn pay_out_3a(&mut self, a: usize, m: YearMonth, gross: f64, repay: bool, what: Message) {
        let s = self.s;
        if gross <= 0.0 {
            return;
        }
        self.p3a[a] -= gross;
        let t = self.capital_tax(a, m, gross);
        self.ledger.taxes += t;
        self.event_tax += t;
        self.month_capital_tax += t;
        let mut net = gross - t;
        let mut repaid = 0.0;
        if repay {
            for i in 0..self.props.len() {
                if !self.props[i].active {
                    continue;
                }
                let tr = self.props[i].sched.as_deref().unwrap_or(&s.props[i].tranches);
                let mut order: Vec<usize> = (0..tr.len()).filter(|&j| tr[j].account == a).collect();
                order.sort_by_key(|&j| tr[j].periods.iter().all(|x| x.direct));
                for j in order {
                    let r = net.min(self.props[i].balances[j]);
                    self.props[i].balances[j] -= r;
                    net -= r;
                    repaid += r;
                }
            }
        }
        self.inflow(net, msg!(why_pillar3a));
        let who = s.accounts[a].who.clone();
        self.event(
            m,
            EventKind::Pillar3aPayout,
            msg!(
                event_pillar3a_payout,
                who = who,
                what = what,
                amount = gross,
                tax = t,
                repaid = repaid,
                currency = self.s.currency
            ),
        );
    }
}
