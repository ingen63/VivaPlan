//! Income, wealth and capital taxes of the simulator: places of residence, deductions (#319).

use super::*;

/// #430: Share of a tax year with `months` months of the plan: m/12 in a part year (start or end of the plan), 1 in a
/// full year (and without counted months).
pub(super) fn part_year_share(months: u32) -> f64 {
    if months == 0 {
        return 1.0;
    }
    f64::from(months.min(12)) / 12.0
}

impl Simulator {
    /// #151: Index of the place of residence in month `m` (in `locations`); 0 with own tables.
    pub(super) fn location_index(&self, m: YearMonth) -> usize {
        self.tax.locations.partition_point(|l| l.from <= m.0).max(1) - 1
    }

    /// #151: Place of residence in month `m` (mode «Wohnort»), `None` with own tables.
    pub(super) fn location_at(&self, m: YearMonth) -> Option<&CLocation> {
        self.tax.locations.get(self.location_index(m))
    }

    /// #151: Place of residence of the tax year of month `m`: the one on 31 December (StHG Art. 4b para. 1, Art. 17
    /// para. 1).
    pub(super) fn location_of_year(&self, m: YearMonth) -> Option<&CLocation> {
        self.location_at(YearMonth::new(m.year(), 12))
    }

    /// #131: Row of the deductions from income that applies in month `m` (`None` before the first row).
    pub(super) fn deduction_at(&self, m: YearMonth) -> Option<&CDeduction> {
        match self.tax.deductions.partition_point(|d| d.from <= m.0) {
            0 => None,
            i => Some(&self.tax.deductions[i - 1]),
        }
    }

    /// #230: One-off deductions from income of the tax year `year` (nominal).
    pub(super) fn one_off_deduction(&self, year: i32) -> f64 {
        self.tax
            .one_off
            .iter()
            .filter(|(y, _)| *y == year)
            .map(|(_, a)| a)
            .sum()
    }

    /// #231: Taxable wealth on 31 December of the year of month `m`: `wealth` minus the row of the deductions from
    /// wealth of December (prices of the start × `index`) and the one-off deductions of the year (nominal), never
    /// negative. Without deductions from wealth `wealth` (never negative, #379) and no basis (as before #231).
    pub(super) fn taxable_wealth(
        &self,
        m: YearMonth,
        wealth: f64,
        index: f64,
        one_off_index: f64,
    ) -> (f64, Option<WealthBasis>) {
        if self.tax.wealth_deductions.is_empty() && self.tax.one_off_wealth.is_empty() {
            return (wealth.max(0.0), None);
        }
        let december = YearMonth::new(m.year(), 12).0;
        let ongoing = match self.tax.wealth_deductions.partition_point(|d| d.0 <= december) {
            0 => 0.0,
            i => self.tax.wealth_deductions[i - 1].1 * index,
        };
        let one_off: f64 = self
            .tax
            .one_off_wealth
            .iter()
            .filter(|(y, _)| *y == m.year())
            .map(|(_, a)| a * one_off_index)
            .sum();
        let taxable = (wealth - ongoing - one_off).max(0.0);
        (
            taxable,
            Some(WealthBasis {
                wealth,
                ongoing,
                one_off,
                taxable,
            }),
        )
    }

    /// #131: Deductible pillar 3a contributions of person `i` per year (at most the maximum of the settings); the only
    /// place of the limit. #152: without a pension fund (large pillar 3a) 20 % of the earned income `earned` of the
    /// year, at most the maximum of the large pillar 3a. `index`: price index (#66).
    pub(super) fn pillar3a_cap(&self, i: usize, earned: f64, index: f64) -> f64 {
        if self.tax.pillar3a_large[i] {
            (LARGE_PILLAR3A_SHARE * earned).min(self.tax.pillar3a_max_large * index)
        } else {
            self.tax.pillar3a_max * index
        }
    }

    /// #131: Adds month `m` with the income `income` to the deductions of the tax year. #344: The amount per year of a
    /// row that starts in the tax year counts in full in this year (spread over its months up to the next row, at most
    /// up to December); in the following years the amount per year counts per month up to the next row.
    pub(super) fn add_deduction_month(&self, acc: &mut YearDeductions, m: YearMonth, income: f64) {
        acc.months += 1;
        let row = self.deduction_at(m);
        if let Some(y) = row.and_then(|d| d.tax_bill) {
            acc.tax_bill = Some(y);
        }
        let Some(d) = row else { return };
        let starts_in_year = YearMonth(d.from).year() == m.year();
        let first_month = acc.row_from != Some(d.from);
        acc.row_from = Some(d.from);
        if d.kind == crate::model::DeductionKind::Canton {
            // Own tables: no proposal (#131).
            if !self.tax.locations.is_empty() {
                acc.canton_months += 1;
                if !starts_in_year {
                    acc.extra += d.extra;
                } else if first_month {
                    acc.extra_fixed += d.extra;
                }
            }
        } else {
            if !starts_in_year {
                acc.own_amount += d.amount;
            } else if first_month {
                acc.own_fixed += d.amount;
            }
            acc.own_rate += d.rate * income;
        }
    }

    /// #430: Income tax of a tax year with `acc.months` months of the plan. A part year (fewer than 12 months: start
    /// or end of the plan) is converted to 12 months to determine the rate (`income_tax_scaled` with 12/m); the tax and
    /// the basis are the share m/12 of it. A full year computes as [`Self::income_tax`].
    pub(super) fn income_tax_of_year(
        &self,
        m: YearMonth,
        income: f64,
        earned: &[f64],
        acc: &YearDeductions,
        index: f64,
    ) -> (f64, TaxBasis) {
        // a full year: share and factor 1, the amounts unchanged
        let share = part_year_share(acc.months);
        let (tax, mut b) = self.income_tax_scaled(m, income, earned, acc, index, 1.0 / share);
        for x in [
            &mut b.income,
            &mut b.proposal_canton,
            &mut b.proposal_federal,
            &mut b.own,
            &mut b.extra,
            &mut b.one_off,
            &mut b.pillar3a,
            &mut b.care,
            &mut b.care_canton,
            &mut b.care_federal,
            &mut b.taxable_canton,
            &mut b.taxable_federal,
        ] {
            *x *= share;
        }
        (tax * share, b)
    }

    /// Income tax of the year of month `m` on the income `income` (earned income + PK pension + AHV + yield) with the
    /// deductions `acc` (#131) and its basis; `earned`: earned income per person (proposal of the canton, #63).
    /// `index`: price index for the amounts (#66). #151: with the place of residence on 31 December, for the whole year.
    pub(super) fn income_tax(
        &self,
        m: YearMonth,
        income: f64,
        earned: &[f64],
        acc: &YearDeductions,
        index: f64,
    ) -> (f64, TaxBasis) {
        self.income_tax_scaled(m, income, earned, acc, index, 1.0)
    }

    /// [`Self::income_tax`] with the amounts of the months converted to 12 months by `factor` (#430: 12/m in a part
    /// year, otherwise 1): the income, the earned income for the proposal of the canton and the deductions after the
    /// actual amounts (share of the income, one-off, pillar 3a, care home). The amounts per year (own value, additional
    /// amount, proposal) stay amounts per year. The pillar 3a maximum applies to the actual contributions, uncut.
    #[allow(
        clippy::too_many_lines,
        reason = "tax computation: deductions, places of residence, tariffs and their bases in the order of the law"
    )]
    fn income_tax_scaled(
        &self,
        m: YearMonth,
        income: f64,
        earned: &[f64],
        acc: &YearDeductions,
        index: f64,
        factor: f64,
    ) -> (f64, TaxBasis) {
        let months = f64::from(acc.months.max(1));
        let share = f64::from(acc.canton_months) / months;
        let own = (acc.own_amount / months + acc.own_fixed) * index + acc.own_rate * factor;
        // #230: additional amount to the proposal of the canton (prices of the start) and one-off deductions (nominal)
        let extra = (acc.extra / months + acc.extra_fixed) * index;
        let one_off = acc.one_off * factor;
        let pillar3a = if self.tax.deduct_pillar3a {
            (0..self.people.len().min(2))
                .map(|i| {
                    let cap = self.pillar3a_cap(
                        i,
                        earned.get(i).copied().unwrap_or(0.0),
                        acc.pillar3a_index.unwrap_or(index),
                    );
                    acc.pillar3a[i].min(cap)
                })
                .sum::<f64>()
                * factor
        } else {
            0.0
        };
        let income = income * factor;
        let n = earned.len().min(2);
        let mut annual_earned = [0.0; 2];
        for (a, e) in annual_earned.iter_mut().zip(&earned[..n]) {
            *a = e * factor;
        }
        let earned = &annual_earned[..n];
        let care = acc.care * factor;
        let mut basis = TaxBasis {
            income,
            proposal_share: share,
            own,
            extra,
            one_off,
            pillar3a,
            tax_bill: acc.tax_bill,
            ..Default::default()
        };
        let location = self.location_of_year(m);
        // #151: the place of residence of the year in the result only if it changes during the plan.
        if self.tax.locations.len() > 1 {
            basis.residence = location.map(|l| l.place.clone());
        }
        let tax = match location.map(|l| &l.resolved) {
            Some(r) => {
                if share > 0.0 {
                    let (pc, pf) = r.proposal(income, earned, index);
                    basis.proposal_canton = share * pc;
                    basis.proposal_federal = share * pf;
                    basis.parts_canton = r.canton_deductions.parts(income, earned, index);
                    basis.parts_federal = r.federal_deductions.parts(income, earned, index);
                }
                let common = own + extra + one_off + pillar3a;
                let net_canton = income - (basis.proposal_canton + common);
                let net_federal = income - (basis.proposal_federal + common);
                basis.care = care;
                basis.care_canton = care_deduction(care, net_canton);
                basis.care_federal = care_deduction(care, net_federal);
                basis.taxable_canton = (net_canton - basis.care_canton).max(0.0);
                basis.taxable_federal = (net_federal - basis.care_federal).max(0.0);
                r.income_tax_on(basis.taxable_canton, basis.taxable_federal, index)
            }
            None => {
                let d = own + extra + one_off + pillar3a;
                basis.care = care;
                basis.care_canton = care_deduction(care, income - d);
                basis.care_federal = basis.care_canton;
                // Without deductions exactly the income as before #131.
                let taxable = if d == 0.0 && care == 0.0 {
                    income
                } else {
                    (income - d - basis.care_canton).max(0.0)
                };
                basis.taxable_canton = taxable;
                basis.taxable_federal = taxable;
                tax::tax_indexed(&self.tax.taxes.income, taxable, self.tax.taxes.multiplier, index)
            }
        };
        (tax, basis)
    }

    /// Wealth tax of the year of month `m` (#151: place of residence on 31 December).
    pub(super) fn wealth_tax(&self, m: YearMonth, wealth: f64, index: f64) -> f64 {
        match self.location_of_year(m).map(|l| &l.resolved) {
            Some(r) => r.wealth_tax(wealth, index),
            None => tax::tax_indexed(&self.tax.taxes.wealth, wealth, self.tax.taxes.multiplier, index),
        }
    }
}
