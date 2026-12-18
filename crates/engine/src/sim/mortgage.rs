//! Affordability of a purchase or a renewal of the mortgage (#319).

use super::compile_property::schedule;
use super::*;

impl<'a> Run<'a> {
    /// Ongoing housing costs per month (rents, interest, amortization, fix costs) of all properties, to estimate the
    /// emergency sale criterion after a lump sum. The balances of property `only` are scaled
    /// by `keep`; its tranches come from `only_tranches` (they are taken out during the renewal).
    pub(super) fn running_estimate(
        &self,
        m: YearMonth,
        k: usize,
        only: usize,
        only_tranches: &[CTranche],
        keep: f64,
    ) -> f64 {
        let s = self.s;
        let saron = self.path.saron[k];
        let mut total = 0.0;
        for (j, p) in s.props.iter().enumerate() {
            // #365/AK1: the rent of a rented object counts like in `properties`.
            total += self.rent_due(j, m).unwrap_or(0.0);
            if !self.props[j].active {
                continue;
            }
            total += p.fix_costs * if p.infl_fix_costs { self.infl_idx } else { 1.0 };
            let tranches = if j == only {
                only_tranches
            } else {
                self.props[j].sched.as_deref().unwrap_or(&p.tranches)
            };
            for (t, tr) in tranches.iter().enumerate() {
                let b = self.props[j].balances[t] * if j == only { keep } else { 1.0 };
                total += b * self.tranche_rate(tr, m, saron).unwrap_or(0.0) / 12.0;
                // #369: no amortization before the first period, like in `properties`
                let per = tr
                    .periods
                    .iter()
                    .find(|x| x.start <= m && m < x.end)
                    .or(tr.periods.last().filter(|x| x.start <= m));
                if let Some(x) = per {
                    if x.amort_q > 0.0 && b > 0.0 {
                        total += x.amort_q / 3.0;
                    }
                }
            }
        }
        total
    }

    /// #365: Rent of the rented object `i` due in month `m` (`None` if it is not rented in this month). With
    /// «bis Einzug» the amount fixed at the move-in counts (the current one before it is fixed).
    pub(super) fn rent_due(&self, i: usize, m: YearMonth) -> Option<f64> {
        let s = self.s;
        let p = &s.props[i];
        if p.status != PropertyStatus::Rent {
            return None;
        }
        let from = match p.rent_trigger {
            Trigger::None => p.rent_from.is_some_and(|f| m >= f),
            Trigger::LastSale => self.renting,
            Trigger::SaleOf(j) => self.props[j].sold.is_some_and(|sm| m > sm),
        };
        let until = p.rent_until.is_none_or(|u| m < u);
        // #271: the rent ends once everyone lives in a care home
        if !(from && until && !s.in_care(m)) {
            return None;
        }
        Some(match p.infl_rent {
            RentIndexation::Always => p.rent * self.infl_idx,
            RentIndexation::Nominal => p.rent,
            RentIndexation::UntilMoveIn => self.props[i].rent_fixed.unwrap_or(p.rent * self.infl_idx),
        })
    }

    /// #365: Monthly shortfall of the emergency sale criterion: spending, housing costs (`housing`, without one-off
    /// payments), care home costs and pillar 3a contribution minus earned income and pensions. The check in the month
    /// and the estimate at a renewal both use it.
    pub(super) fn emergency_shortfall(&self, m: YearMonth, living: f64, housing: f64, p3a_in: f64) -> f64 {
        let s = self.s;
        let care = s.care_cost(m, self.infl_idx);
        living + housing + care + p3a_in - (s.earned(m, self.infl_idx) + self.pk_pension() + self.ahv())
    }

    /// #365: Pillar 3a contribution of account `a` in month `m` (`None` if it pays in nothing).
    pub(super) fn p3a_contribution(&self, a: usize, m: YearMonth) -> Option<f64> {
        let s = self.s;
        let c = &s.accounts[a];
        (!self.p3a_done[a]
            && c.contribution_m > 0.0
            && c.end.is_none_or(|h| m < h)
            && c.contribution_end.is_none_or(|h| m < h))
        .then(|| s.account_contribution(c, self.infl_idx, self.infl_idx_jan))
    }

    /// #369: Rate p.a. of tranche `tr` in month `m` (`None` without periods): the running period, after the last one
    /// the last. Before the first period its rate applies as if it ran since the start: for «Fest (Markt)» the
    /// entered rate (no look-ahead to a later yield).
    pub(super) fn tranche_rate(&self, tr: &CTranche, m: YearMonth, saron: f64) -> Option<f64> {
        let first = tr.periods.first()?;
        if m < first.start {
            return Some(if first.kind == RateKind::Market {
                first.rate
            } else {
                first.rate(saron, self.env())
            });
        }
        let x = tr
            .periods
            .iter()
            .find(|x| x.start <= m && m < x.end)
            .or(tr.periods.last())?;
        Some(x.rate(saron, self.env()))
    }

    /// Rate of the new period: average of the tranches, weighted by their balances (times `keep`).
    pub(super) fn renewal_rate(&self, i: usize, m: YearMonth, k: usize, tranches: &[CTranche], keep: f64) -> f64 {
        let saron = self.path.saron[k];
        let (mut sum, mut weighted) = (0.0, 0.0);
        for (t, tr) in tranches.iter().enumerate() {
            let b = self.props[i].balances[t] * keep;
            if let Some(rate) = self.tranche_rate(tr, m, saron) {
                sum += b;
                weighted += b * rate;
            }
        }
        if sum > 0.0 {
            weighted / sum
        } else {
            0.0
        }
    }

    /// Records a renewal in the log (`renewals`) and in the common list of property events.
    pub(super) fn push_renewal(&mut self, record: Renewal, rate: f64) {
        let mut pe = PropertyEvent::new(record.month, PropertyEventKind::Renewal, &record.property);
        pe.affordable = Some(record.affordable);
        pe.debt_before = Some(record.debt_before);
        pe.debt_after = Some(record.debt_after);
        pe.lump_sum = (record.lump_sum > 0.0).then_some(record.lump_sum);
        pe.rate = Some(rate);
        pe.reason = record.emergency_sale.clone();
        self.property_events.push(pe);
        self.renewals.push(record);
    }

    /// #266: Every person of the household is retired (last payout of a pension fund reached).
    pub(super) fn all_retired(&self, m: YearMonth) -> bool {
        self.s.retire_at().is_some_and(|r| m >= r)
    }

    /// #266: Share of the free wealth per year that the affordability counts as income (0 if switched off).
    pub(super) fn drawdown_rate(&self) -> f64 {
        let a = &self.s.afford;
        if a.wealth_drawdown {
            a.wealth_drawdown_rate.max(0.0)
        } else {
            0.0
        }
    }

    /// Affordability at the renewal of a mortgage period (imputed rate; income, with #266 also a share of the free
    /// wealth; once everyone is retired the mortgage is at most `max_loan_to_value_retired` of the market value).
    /// - Affordable: nothing to do.
    /// - Not affordable: minimal lump sum so that it is affordable again. It is paid from wealth
    ///   and the mortgage is renewed at a reduced amount if wealth is >= 0 afterwards **and** the emergency sale
    ///   criterion is not triggered after the payment (estimated with the planned spending and the housing costs after the payment).
    /// - Otherwise: no payment, the mortgage is not renewed and an emergency sale is initiated (following month).
    ///
    /// Returns `true` if the mortgage is renewed.
    pub(super) fn renewal_affordability(&mut self, i: usize, m: YearMonth, k: usize, tranches: &[CTranche]) -> bool {
        let debt: f64 = self.props[i].balances.iter().sum();
        if debt <= 0.0 {
            return true;
        }
        let max = self.renewal_max(i, m);
        let lump = debt - max;
        let record = Renewal {
            month: m,
            property: self.s.props[i].name.clone(),
            affordable: lump < 0.5,
            lump_sum: 0.0,
            debt_before: debt,
            debt_after: debt,
            emergency_sale: None,
        };
        if lump < 0.5 {
            let rate = self.renewal_rate(i, m, k, tranches, 1.0);
            self.push_renewal(record, rate);
            return true;
        }
        let case = RenewalCase {
            i,
            m,
            k,
            tranches,
            lump,
            max,
            keep: max / debt,
            liquid: self.cash + self.stocks + self.bonds,
        };
        // After the payment: wealth >= 0 and emergency sale criterion not triggered?
        match self.renewal_obstacle(&case) {
            Some(_) if self.s.never_sell => {
                self.renew_unaffordable(&case, record);
                true
            }
            Some(obstacle) => {
                self.refuse_renewal(&case, record, obstacle);
                false
            }
            None => {
                self.renew_with_lump_sum(&case, record);
                true
            }
        }
    }

    /// Highest affordable mortgage of property `i` at the renewal in month `m`.
    fn renewal_max(&self, i: usize, m: YearMonth) -> f64 {
        let s = self.s;
        let p = &s.props[i];
        let a = &s.afford;
        let income_m = s.earned(m, self.infl_idx) + self.pk_pension() + self.ahv();
        let fix = if p.fix_costs > 0.0 {
            p.fix_costs * 12.0 * if p.infl_fix_costs { self.infl_idx } else { 1.0 }
        } else {
            self.worth(i) * a.fix_costs
        };
        // #266/AK2: wealth drawdown counts a share of the free wealth in the month of the check as income.
        let free = (self.cash + self.stocks + self.bonds).max(0.0);
        let income_y = income_m * 12.0 + self.drawdown_rate() * free;
        let mut max = ((a.sustainability * income_y - fix) / a.imputed_rate).max(0.0);
        // #266/AK4: loan-to-value limit once everyone is retired, on the market value in the month of the check.
        if self.all_retired(m) {
            max = max.min(a.max_loan_to_value_retired * self.worth(i));
        }
        max
    }

    /// Why the lump sum of a renewal cannot be paid (`None`: it can be paid).
    fn renewal_obstacle(&self, c: &RenewalCase) -> Option<RenewalObstacle> {
        let s = self.s;
        if c.liquid - c.lump < 0.0 {
            return Some(RenewalObstacle::Wealth);
        }
        // #365/AK1: same shortfall as the check in the month (care home costs, pillar 3a contribution, rents).
        let p3a_in: f64 = (0..s.accounts.len())
            .filter_map(|a| self.p3a_contribution(a, c.m))
            .sum();
        let housing = self.running_estimate(c.m, c.k, c.i, c.tranches, c.keep);
        let shortfall = self.emergency_shortfall(c.m, s.living_at(c.m, self.infl_idx), housing, p3a_in);
        let months = s.emergency.at(c.m);
        (c.liquid - c.lump - months * shortfall < 0.0).then(|| RenewalObstacle::Reserve {
            months: threshold_months(months),
            available: covered_months(c.liquid - c.lump, shortfall),
        })
    }

    /// #196: No sale: the mortgage is renewed in full; the event reports «nicht tragbar».
    fn renew_unaffordable(&mut self, c: &RenewalCase, record: Renewal) {
        let text = msg!(
            event_mortgage_unaffordable_kept,
            name = record.property,
            lump = c.lump,
            currency = self.s.currency
        );
        self.event(c.m, EventKind::MortgageRenewal, text);
        self.summary.unaffordable_renewals += 1;
        let rate = self.renewal_rate(c.i, c.m, c.k, c.tranches, 1.0);
        self.push_renewal(record, rate);
    }

    /// No payment: the mortgage is not renewed and an emergency sale is initiated (following month).
    fn refuse_renewal(&mut self, c: &RenewalCase, mut record: Renewal, obstacle: RenewalObstacle) {
        let currency = self.s.currency.as_str();
        // #407: the trigger with its values, shown with the emergency sale.
        let reason = match obstacle {
            RenewalObstacle::Wealth => msg!(
                reason_renewal_wealth,
                name = record.property,
                lump = c.lump,
                wealth = c.liquid,
                currency = currency
            ),
            RenewalObstacle::Reserve { months, available } => msg!(
                reason_renewal_reserve,
                name = record.property,
                lump = c.lump,
                available = available,
                months = months,
                currency = currency
            ),
        };
        let text = if obstacle == RenewalObstacle::Wealth {
            msg!(
                event_mortgage_unaffordable_wealth,
                name = record.property,
                lump = c.lump,
                wealth = c.liquid,
                currency = self.s.currency
            )
        } else {
            msg!(
                event_mortgage_unaffordable_criterion,
                name = record.property,
                lump = c.lump,
                currency = self.s.currency
            )
        };
        self.event(c.m, EventKind::MortgageRenewal, text);
        self.props[c.i].emergency_pending = true;
        self.props[c.i].emergency_reason = Some(reason.clone());
        self.summary.affordability_sales += 1;
        record.emergency_sale = Some(reason);
        let rate = self.renewal_rate(c.i, c.m, c.k, c.tranches, 1.0);
        self.push_renewal(record, rate);
    }

    /// The lump sum is paid from wealth and the mortgage renewed at the reduced amount.
    fn renew_with_lump_sum(&mut self, c: &RenewalCase, mut record: Renewal) {
        let rate = self.renewal_rate(c.i, c.m, c.k, c.tranches, c.keep);
        self.props[c.i].balances.iter_mut().for_each(|b| *b *= c.keep);
        self.cash -= c.lump;
        self.month_out += c.lump;
        self.summary.lump_sums += 1;
        let text = msg!(
            event_mortgage_lump_sum,
            name = record.property,
            lump = c.lump,
            debt = c.max,
            currency = self.s.currency
        );
        self.event(c.m, EventKind::MortgageRenewal, text);
        record.lump_sum = c.lump;
        record.debt_after = c.max;
        self.push_renewal(record, rate);
    }

    /// Purchase with affordability check. If the desired mortgage is not affordable, it is reduced
    /// and the difference is paid from wealth, as far as it suffices.
    pub(super) fn try_buy(&mut self, i: usize, m: YearMonth) -> bool {
        let p = &self.s.props[i];
        let price = if p.infl_value { p.price * self.infl_idx } else { p.price };
        let liquid = self.cash + self.stocks + self.bonds;
        let (cap, mortgage) = self.purchase_mortgage(i, m, price, liquid);
        // One-off repayment: part of the desired mortgage paid from wealth for affordability.
        let lump = cap - mortgage;
        if liquid < price - mortgage {
            let text = msg!(
                event_purchase_impossible,
                name = p.name,
                needed = (price - mortgage),
                available = liquid,
                currency = self.s.currency
            );
            self.event(m, EventKind::Purchase, text);
            return false;
        }
        let sched = self.purchase_schedule(i, m, mortgage);
        let ps = &mut self.props[i];
        ps.balances = sched.iter().map(|t| t.amount).collect();
        ps.sched = Some(sched);
        ps.active = true;
        ps.price_paid = price;
        ps.bought = Some(m);
        self.pay_equity(price - mortgage);
        self.renting = false;
        self.push_purchase(m, &p.name, price, mortgage);
        let text = if lump >= 0.5 {
            msg!(
                event_purchase_lump_sum,
                name = p.name,
                price = price,
                mortgage = mortgage,
                lump = lump,
                currency = self.s.currency
            )
        } else {
            msg!(
                event_purchase,
                name = p.name,
                price = price,
                mortgage = mortgage,
                currency = self.s.currency
            )
        };
        self.event(m, EventKind::Purchase, text);
        true
    }

    /// Desired mortgage of a purchase (`cap`) and the affordable part of it.
    fn purchase_mortgage(&self, i: usize, m: YearMonth, price: f64, liquid: f64) -> (f64, f64) {
        let s = self.s;
        let p = &s.props[i];
        let a = &s.afford;
        let entered: f64 = p.tranche_defs.iter().map(|t| t.amount).sum();
        // Affordability: earned income and pensions; with #266 also a share of the free wealth (below).
        let income = (s.earned(m, self.infl_idx) + self.pk_pension() + self.ahv()) * 12.0;
        // #359: entered fix costs follow inflation like at the renewal.
        let fix = if p.fix_costs > 0.0 {
            p.fix_costs * 12.0 * if p.infl_fix_costs { self.infl_idx } else { 1.0 }
        } else {
            price * a.fix_costs
        };
        // Desired mortgage: maximum loan-to-value or the entered amounts, at most the loan-to-value limit.
        // #266/AK4: once everyone is retired, the lower loan-to-value limit applies.
        let max_ltv = if self.all_retired(m) {
            a.max_loan_to_value.min(a.max_loan_to_value_retired)
        } else {
            a.max_loan_to_value
        };
        let ltv = price * max_ltv;
        // #371: without a tranche there is nothing to carry the debt, so no mortgage is booked.
        let cap = if p.tranche_defs.is_empty() {
            0.0
        } else if p.max_loan {
            ltv
        } else {
            entered.min(ltv)
        };
        let max = purchase_max_mortgage(
            a.sustainability,
            a.imputed_rate,
            income,
            fix,
            self.drawdown_rate(),
            liquid - price,
            cap,
        );
        (cap, cap.min(max))
    }

    /// Periods of the tranches of a purchase in month `m`; the mortgage is split across the tranches in proportion to
    /// the entered amounts.
    fn purchase_schedule(&self, i: usize, m: YearMonth, mortgage: f64) -> Vec<CTranche> {
        let s = self.s;
        let p = &s.props[i];
        let entered: f64 = p.tranche_defs.iter().map(|t| t.amount).sum();
        let n = p.tranche_defs.len().max(1) as f64;
        let share = |t: &Tranche| {
            if entered > 0.0 {
                t.amount / entered
            } else {
                1.0 / n
            }
        };
        p.tranche_defs
            .iter()
            .map(|t| {
                let mut c = schedule(t, m, s.end.plus(1));
                c.amount = mortgage * share(t);
                c.account = t
                    .pillar3a
                    .as_deref()
                    .and_then(|id| s.person_ids.iter().position(|p| p == id))
                    .unwrap_or(0)
                    .min(s.accounts.len().saturating_sub(1)); // #373
                c
            })
            .collect()
    }

    /// Property event of a purchase.
    pub(super) fn push_purchase(&mut self, m: YearMonth, name: &str, price: f64, mortgage: f64) {
        let mut pe = PropertyEvent::new(m, PropertyEventKind::Purchase, name);
        pe.price = Some(price);
        pe.equity = Some(price - mortgage);
        pe.mortgage = Some(mortgage);
        self.property_events.push(pe);
    }
}

/// #266/AK2, AK3: Highest affordable mortgage at a purchase. With wealth drawdown (`rate` > 0) the free wealth after the
/// equity for this property, `liquid_after_price + mortgage`, counts with `rate` as income; it depends on the mortgage,
/// so the limit solves `imputed × M + fix = sustainability × (income + rate × (liquid_after_price + M))`. Negative free
/// wealth counts as 0 (no drawdown).
pub(super) fn purchase_max_mortgage(
    sustainability: f64,
    imputed: f64,
    income: f64,
    fix: f64,
    rate: f64,
    liquid_after_price: f64,
    cap: f64,
) -> f64 {
    let income_only = ((sustainability * income - fix) / imputed).max(0.0);
    if rate <= 0.0 {
        return income_only;
    }
    let slope = imputed - sustainability * rate;
    if slope <= 0.0 {
        // The drawdown grows at least as fast as the costs: any mortgage up to the cap is affordable if the free wealth
        // at the cap is not negative.
        return if liquid_after_price + cap >= 0.0 {
            cap.max(income_only)
        } else {
            income_only
        };
    }
    let with_wealth = (sustainability * (income + rate * liquid_after_price) - fix) / slope;
    if liquid_after_price + with_wealth >= 0.0 {
        with_wealth.max(income_only)
    } else {
        income_only
    }
}

/// #407: Months of uncovered spending (`gap` per month) that the liquid wealth covers; 0 without a gap or with
/// negative wealth.
pub(super) fn covered_months(liquid: f64, gap: f64) -> f64 {
    if gap > 0.0 {
        (liquid / gap).max(0.0)
    } else {
        0.0
    }
}

/// #407: Emergency sale threshold in months for a text: one decimal (the threshold may be a curve or a fraction).
pub(super) fn threshold_months(months: f64) -> f64 {
    (months * 10.0).round() / 10.0
}

/// Why the lump sum of a renewal cannot be paid: wealth below zero, or the emergency sale threshold (`months`) would
/// be undercut after the payment, with `available` months covered.
#[derive(Clone, Copy, Debug, PartialEq)]
enum RenewalObstacle {
    Wealth,
    Reserve { months: f64, available: f64 },
}

/// Renewal of property `i` in month `k` (`m`) whose mortgage is not affordable (#319).
struct RenewalCase<'t> {
    i: usize,
    m: YearMonth,
    k: usize,
    tranches: &'t [CTranche],
    /// Lump sum needed, highest affordable mortgage and its share of the debt.
    lump: f64,
    max: f64,
    keep: f64,
    /// Liquid wealth in the month of the check.
    liquid: f64,
}
