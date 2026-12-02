//! «3-Topf» strategy (#319).

use super::*;

impl<'a> Run<'a> {
    /// Transfers `amount` from bucket `from` to bucket `to` and records it (1 = cash, 2 = bonds, 3 = stocks).
    pub(super) fn bucket_move(&mut self, from: u8, to: u8, amount: f64, moves: &mut Vec<BucketMove>) {
        if amount <= 1e-9 {
            return;
        }
        match from {
            1 => self.cash -= amount,
            2 => self.bonds -= amount,
            _ => self.stocks -= amount,
        }
        match to {
            1 => self.cash += amount,
            2 => self.bonds += amount,
            _ => self.stocks += amount,
        }
        moves.push(BucketMove { from, to, amount });
    }

    /// Inflow into cash. With an active 3-bucket strategy it belongs in bucket 3 (special case B).
    pub(super) fn inflow(&mut self, amount: f64, why: Message) {
        self.cash += amount;
        self.mark_inflow(amount, why);
    }

    /// Notes an inflow already booked in `cash` for bucket 3; the transfer follows after the returns.
    pub(super) fn mark_inflow(&mut self, amount: f64, why: Message) {
        self.mark_inflow_from(0, amount, why);
    }

    /// Like `mark_inflow`; `from` is 0 (external) or 4 (reservation).
    pub(super) fn mark_inflow_from(&mut self, from: u8, amount: f64, why: Message) {
        if amount > 0.0 && self.buckets_active() {
            self.inflow3 += amount;
            self.inflow_log.push((from, 3, amount, why));
        }
    }

    /// Sale proceeds reserved for a purchase in the following month (belong to no bucket).
    pub(super) fn mark_reservation(&mut self, amount: f64, why: Message) {
        if amount > 0.0 && self.buckets_active() {
            self.inflow_log.push((0, 4, amount, why));
        }
    }

    /// The 3-bucket strategy is running and buckets 2 and 3 are not shut down.
    pub(super) fn buckets_active(&self) -> bool {
        self.s.buckets.is_some() && self.buckets_on && !self.phase8
    }

    /// Equity of a purchase: first from the reservation, the rest is charged to bucket 1.
    pub(super) fn pay_equity(&mut self, equity: f64) {
        self.cash -= equity;
        let from_reservation = self.reserved.min(equity.max(0.0));
        self.reserved -= from_reservation;
        // The rest is a one-off expense of this month: noted, not paid from bucket 1 at once
        self.month_out += equity - from_reservation;
    }

    /// Log entry of the 3-bucket strategy.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn log_buckets(
        &mut self,
        b: &Buckets,
        m: YearMonth,
        k: usize,
        trigger: &str,
        reason: Message,
        passed: u32,
        ignored: bool,
        targets: (f64, f64),
        moves: Vec<BucketMove>,
        payment: f64,
        before: [f64; 3],
        after: [f64; 3],
        text: Message,
    ) {
        let (ret, ret_basis) = self.stock_return(k);
        let basis = self.basis.clone().unwrap_or_default();
        let need = basis.need();
        self.event(m, EventKind::Buckets, text);
        self.bucket_refills.push(BucketRefill {
            month: m,
            reason,
            trigger: trigger.to_string(),
            passed_months: passed,
            basis,
            need,
            target1: targets.0,
            target2: targets.1,
            stock_return: ret,
            return_basis: return_basis(ret_basis),
            threshold: b.refill_threshold,
            condition_met: ret >= b.refill_threshold,
            condition_ignored: ignored,
            moves,
            payment,
            before,
            after,
        });
    }

    /// Special case B: write inflows to the log and book the amounts for bucket 3 from `cash` to bucket 3 (no
    /// refill of bucket 1 or 2). The log shows bucket 1 without the inflow; the inflow appears as the booking
    /// «extern → Topf 3», «extern → Reservierung» or «Reservierung → Topf 3».
    /// `shift` converts the balance of bucket 1 in the log to «before expenses» (0 if `cash` is already kept that way).
    #[allow(
        clippy::too_many_lines,
        reason = "booking rule of the three-bucket strategy (special case B) with its log entries, step by step as specified"
    )]
    pub(super) fn flush_inflow(&mut self, b: &Buckets, m: YearMonth, k: usize, pay: f64, shift: f64) {
        let amount = std::mem::take(&mut self.inflow3);
        let log = std::mem::take(&mut self.inflow_log);
        if log.is_empty() {
            return;
        }
        let t1 = self.cash + shift - amount;
        let t = self.target_pair(b, 0, 0.0);
        // Source of an inflow: 0 = external, 4 = reservation

        // Reservations (external → reservation): no bucket changes
        for (from, to, amt, why) in log.iter().filter(|x| x.1 == 4) {
            let st = [t1, self.bonds, self.stocks];
            let text = msg!(
                event_buckets_reservation_inflow,
                why = why,
                amount = (*amt),
                currency = self.s.currency
            );
            self.log_buckets(
                b,
                m,
                k,
                "B",
                msg!(reason_reservation_inflow, why = why),
                0,
                true,
                t,
                vec![BucketMove {
                    from: *from,
                    to: *to,
                    amount: *amt,
                }],
                pay,
                st,
                st,
                text,
            );
        }
        let to3: Vec<_> = log.iter().filter(|x| x.1 == 3).collect();
        if to3.is_empty() {
            return;
        }
        let why: Vec<Message> = to3.iter().map(|x| x.3.clone()).collect();
        let moves: Vec<BucketMove> = to3
            .iter()
            .map(|x| BucketMove {
                from: x.0,
                to: 3,
                amount: x.2,
            })
            .collect();
        let before = [t1, self.bonds, self.stocks];
        self.cash -= amount;
        self.stocks += amount;
        let after = [t1, self.bonds, self.stocks];
        let (amount_v, a1, a2, a3) = (amount, after[0], after[1], after[2]);
        let text = if to3.iter().all(|x| x.0 == 4) {
            msg!(
                event_buckets_inflow_reservation,
                why = why,
                amount = amount_v,
                pot1 = a1,
                pot2 = a2,
                pot3 = a3,
                currency = self.s.currency
            )
        } else {
            msg!(
                event_buckets_inflow_external,
                why = why,
                amount = amount_v,
                pot1 = a1,
                pot2 = a2,
                pot3 = a3,
                currency = self.s.currency
            )
        };
        self.log_buckets(
            b,
            m,
            k,
            "B",
            msg!(reason_inflow_pot3, why = why),
            0,
            true,
            t,
            moves,
            pay,
            before,
            after,
            text,
        );
    }

    /// Target sizes of buckets 1 and 2, reduced by `passed` months of the year already past.
    /// The target of bucket 1 also includes this month's one-off expenses `one_off`.
    pub(super) fn target_pair(&self, b: &Buckets, passed: u32, one_off: f64) -> (f64, f64) {
        let need = self.basis.as_ref().map_or(0.0, NeedBasis::need);
        let t = |years: f64| (years * 12.0 - f64::from(passed)).max(0.0) / 12.0 * need;
        (t(b.cash_years) + one_off, t(b.bond_years))
    }

    /// Common refill of the buckets for the January refill, special case A and C1. Only in the January refill
    /// (`surplus`) does a surplus in bucket 1 or 2 go to bucket 3. Bucket 1 is refilled from bucket 2 first. Sales from bucket 3 (rest for bucket 1, then bucket 2) only
    /// if the return criterion is met or ignored (`ignore`).
    #[allow(
        clippy::too_many_lines,
        reason = "booking rule of the three-bucket strategy (refill A and C1) with its log entries, step by step as specified"
    )]
    pub(super) fn fill_pots(
        &mut self,
        b: &Buckets,
        m: YearMonth,
        k: usize,
        (trigger, reason, passed, ignore, pay): (&str, Message, u32, bool, f64),
        (one_off, surplus): (f64, bool),
        (before, mut moves): ([f64; 3], Vec<BucketMove>),
    ) {
        let (t1, t2) = self.target_pair(b, passed, one_off);
        let (ret, ret_basis) = self.stock_return(k);
        let met = ret >= b.refill_threshold;
        let sell_ok = met || ignore;
        // Surplus booking into bucket 3 only at the January refill
        if surplus && self.cash > t1 {
            self.bucket_move(1, 3, self.cash - t1, &mut moves);
        }
        let d1 = (t1 - self.cash).max(0.0);
        self.bucket_move(2, 1, d1.min(self.bonds.max(0.0)), &mut moves);
        if sell_ok {
            let d1 = (t1 - self.cash).max(0.0);
            self.bucket_move(3, 1, d1.min(self.stocks.max(0.0)), &mut moves);
            let d2 = (t2 - self.bonds).max(0.0);
            self.bucket_move(3, 2, d2.min(self.stocks.max(0.0)), &mut moves);
        }
        if surplus && self.bonds > t2 {
            self.bucket_move(2, 3, self.bonds - t2, &mut moves);
        }
        let basis = self.basis.clone().unwrap_or_default();
        let after = [self.cash, self.bonds, self.stocks];
        let crit = if ignore {
            msg!(criterion_ignored)
        } else {
            let basis = return_basis(ret_basis);
            if met {
                msg!(
                    criterion_met,
                    stock_return = ret,
                    basis = basis,
                    threshold = b.refill_threshold
                )
            } else {
                msg!(
                    criterion_not_met,
                    stock_return = ret,
                    basis = basis,
                    threshold = b.refill_threshold
                )
            }
        };
        let text = msg!(
            event_buckets_refill,
            reason = reason,
            need = (basis.need()),
            expenses = (basis.expenses()),
            receipts = (basis.receipts()),
            source = basis.source,
            target1 = t1,
            target2 = t2,
            criterion = crit,
            before1 = before[0],
            before2 = before[1],
            before3 = before[2],
            after1 = after[0],
            after2 = after[1],
            after3 = after[2],
            currency = self.s.currency
        );
        self.log_buckets(
            b,
            m,
            k,
            trigger,
            reason,
            passed,
            ignore,
            (t1, t2),
            moves,
            pay,
            before,
            after,
            text,
        );
    }

    /// Special case C: if bucket 1 does not cover this month's expenses (`pay` are already deducted), the procedure
    /// depends on the return criterion.
    /// **C1** (met): like the January refill (bucket 1 from bucket 2, rest from bucket 3, then bucket 2 from bucket 3), the targets
    /// reduced by the months passed since January, the target of bucket 1 plus the one-off expenses `one_off`; no
    /// surplus booking. If bucket 1 still does not cover the expenses afterwards, C2 follows.
    /// **C2** (not met): bucket 1 is refilled from bucket 2, then bucket 3, so that it covers the expenses and afterwards
    /// still holds (min(reserve, months until January) − 1) monthly needs; bucket 2 is not refilled.
    /// If that is not enough, a property is sold in an emergency sale (proceeds into bucket 3, then C again); without property
    /// phase 8 starts (bucket 1 may be negative, buckets 2 and 3 are shut down).
    #[allow(
        clippy::too_many_lines,
        reason = "booking rule of the three-bucket strategy (special case C) with its log entries, step by step as specified"
    )]
    pub(super) fn cover_payments(&mut self, b: &Buckets, m: YearMonth, k: usize, pay: f64, one_off: f64) {
        for _ in 0..=self.props.len() {
            if self.cash - self.reserved >= -0.005 {
                return;
            }
            let (ret, _) = self.stock_return(k);
            if ret >= b.refill_threshold {
                // C1: procedure of the January refill on the balance before the expenses
                let passed = m.month() - 1;
                self.cash -= self.reserved;
                self.cash += pay;
                let before = [self.cash, self.bonds, self.stocks];
                let why = msg!(reason_lookahead_met, passed = passed);
                self.fill_pots(
                    b,
                    m,
                    k,
                    ("C1", why, passed, false, pay),
                    (one_off, false),
                    (before, vec![]),
                );
                self.cash -= pay;
                self.cash += self.reserved;
                if self.cash - self.reserved >= -0.005 {
                    return;
                }
            }
            // C2 (also as fallback when C1 is not enough)
            let free = self.cash - self.reserved;
            let month_need = self.basis.as_ref().map_or(0.0, NeedBasis::need) / 12.0;
            let months_to_jan = f64::from(13 - m.month());
            let keep = (b.reserve_months.min(months_to_jan) - 1.0).max(0.0) * month_need;
            let want = keep - free;
            let before = [free + pay, self.bonds, self.stocks];
            let mut moves: Vec<BucketMove> = vec![];
            self.bucket_move(2, 1, want.min(self.bonds.max(0.0)), &mut moves);
            let rest = (keep - (self.cash - self.reserved)).max(0.0);
            self.bucket_move(3, 1, rest.min(self.stocks.max(0.0)), &mut moves);
            let free_after = self.cash - self.reserved;
            if !moves.is_empty() {
                let text = msg!(
                    event_buckets_c2,
                    payment = pay,
                    before1 = before[0],
                    before2 = before[1],
                    before3 = before[2],
                    after1 = (free_after + pay),
                    after2 = self.bonds,
                    after3 = self.stocks,
                    currency = self.s.currency
                );
                let t = self.target_pair(b, 0, 0.0);
                let after = [free_after + pay, self.bonds, self.stocks];
                let why = msg!(reason_lookahead_not_met, months = months_to_jan);
                self.log_buckets(b, m, k, "C2", why, 0, false, t, moves, pay, before, after, text);
            }
            if free_after >= -0.005 {
                return;
            }
            // Buckets 2 and 3 are not enough: emergency sale of a property, otherwise phase 8
            if let Some(i) = self.props.iter().position(|p| p.active).filter(|_| !self.s.never_sell) {
                self.props[i].emergency_reason = Some(msg!(reason_pots_insufficient));
                self.sell(i, m, EventKind::EmergencySale, false);
                // #367: the interest falls due now and is paid in this month (housing costs of the month)
                let interest = std::mem::take(&mut self.interest_settled);
                self.cash -= interest;
                self.interest_late += interest;
                if self.reserved > 0.0 {
                    self.reserved = 0.0;
                    self.reserved_sale = None;
                }
                self.flush_inflow(b, m, k, pay, pay);
            } else {
                self.phase8 = true;
                let text = msg!(event_buckets_empty, cash = self.cash, currency = self.s.currency);
                self.event(m, EventKind::Buckets, text);
                return;
            }
        }
    }

    /// 3-bucket strategy for this month, after returns and taxes. `pay` are the month's expenses (ongoing and
    /// one-off), already deducted from `cash`. The decisions apply to the balance before these expenses
    /// (order: income, purchases, inflows B, January refill or A, look-ahead C, expenses); the transfers
    /// themselves follow only after the returns.
    pub(super) fn bucket_step(
        &mut self,
        b: &Buckets,
        m: YearMonth,
        k: usize,
        pay: f64,
        one_off: f64,
        housing_now: f64,
    ) {
        // Phase 8: only bucket 1 counts; as soon as wealth is positive again, A starts anew
        let mut collect = false;
        if self.phase8 {
            if self.cash - self.reserved < 0.0 {
                return;
            }
            self.phase8 = false;
            self.a_reasons.push(msg!(reason_wealth_positive_again));
            collect = true;
        }
        if !self.buckets_on {
            collect = true;
            self.buckets_on = true;
            self.a_reasons.push(msg!(reason_withdrawal_start));
        }
        // Balance before the month's expenses; the reservation belongs to no bucket
        self.cash -= self.reserved;
        self.cash += pay;
        self.flush_inflow(b, m, k, pay, 0.0);
        let a = !self.a_reasons.is_empty();
        if a || m.month() == 1 {
            let (passed, trigger) = if a { (m.month() - 1, "A") } else { (0, "Januar") };
            let source = match (a, passed > 0) {
                (true, true) => msg!(basis_from_extrapolated, month = m),
                (true, false) => msg!(basis_from, month = m),
                _ => msg!(basis_january),
            };
            self.basis = Some(self.plan_basis(m, housing_now, source));
            let before = [self.cash, self.bonds, self.stocks];
            let mut moves: Vec<BucketMove> = vec![];
            if collect {
                // All liquid wealth into bucket 3 first
                self.bucket_move(1, 3, self.cash.max(0.0), &mut moves);
                self.bucket_move(2, 3, self.bonds.max(0.0), &mut moves);
            }
            let reason = if a {
                msg!(reasons, items = self.a_reasons)
            } else {
                msg!(reason_january)
            };
            self.fill_pots(
                b,
                m,
                k,
                (trigger, reason, passed, a, pay),
                (one_off, m.month() == 1),
                (before, moves),
            );
        }
        self.cash -= pay;
        self.cash += self.reserved;
        self.cover_payments(b, m, k, pay, one_off);
    }
}
