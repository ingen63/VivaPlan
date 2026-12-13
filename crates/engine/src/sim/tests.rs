//! Unit tests of the simulation (#319/AK5: moved out of `sim.rs`).

mod issue_266_tests {
    use crate::sim::mortgage::purchase_max_mortgage;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    // #266/AK2: pension 60'000 and 3 % of 2'000'000 free wealth count as 120'000 income.
    #[test]
    fn issue_266_ak2_counted_income_example() {
        // Without equity to pay (free wealth stays 2'000'000): sustainability 1/3, imputed 5 %, no fix costs.
        let m = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 0.0, 0.03, 2_000_000.0, 0.0);
        // M solves 0.05 M = (60'000 + 0.03 (2'000'000 + M)) / 3: income at M is 120'000 + 0.03 M.
        let income = 60_000.0 + 0.03 * (2_000_000.0 + m);
        assert!(close(0.05 * m, income / 3.0), "{m}");
        // Pension alone: 0.05 M = 60'000 / 3 ⇒ M = 400'000. With the wealth part: 0.15 M = 120'000 + 0.03 M ⇒
        // M = 1'000'000, that is 600'000 more than with the pension alone.
        let pension_only = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 0.0, 0.0, 2_000_000.0, 0.0);
        assert!(close(pension_only, 400_000.0));
        assert!(close(m, 1_000_000.0), "{m}");
    }

    // #266/AK3: at a purchase only the wealth after the equity for this property counts; negative counts as 0.
    #[test]
    fn issue_266_ak3_purchase_counts_wealth_after_equity() {
        // Price 1'000'000, liquid 2'500'000, income 60'000, fix 10'000: free wealth 1'500'000 + M.
        let m = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 10_000.0, 0.03, 1_500_000.0, 800_000.0);
        assert!(close(m, 625_000.0), "{m}");
        // Check: costs 0.05 × 625'000 + 10'000 = 41'250 = (60'000 + 0.03 × 2'125'000) / 3.
        assert!(close(0.05 * m + 10_000.0, (60_000.0 + 0.03 * (1_500_000.0 + m)) / 3.0));
        // Free wealth negative after the equity: no drawdown, income only (20'000 − 10'000) / 0.05.
        let m = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 10_000.0, 0.03, -1_000_000.0, 800_000.0);
        assert!(close(m, 200_000.0), "{m}");
        // Switched off: income only.
        let m = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 10_000.0, 0.0, 1_500_000.0, 800_000.0);
        assert!(close(m, 200_000.0), "{m}");
        // Drawdown at least as high as the imputed costs: the cap, if the free wealth at the cap is not negative.
        assert!(close(
            purchase_max_mortgage(1.0 / 3.0, 0.05, 0.0, 0.0, 0.3, 0.0, 800_000.0),
            800_000.0
        ));
        assert!(close(
            purchase_max_mortgage(1.0 / 3.0, 0.05, 0.0, 0.0, 0.3, -900_000.0, 800_000.0),
            0.0
        ));
        // Free wealth before the mortgage negative, at the cap positive: −500'000 + 800'000 ≥ 0 gives the cap.
        assert!(close(
            purchase_max_mortgage(1.0 / 3.0, 0.05, 0.0, 0.0, 0.3, -500_000.0, 800_000.0),
            800_000.0
        ));
        // Equity larger than the liquid wealth, but the mortgage makes the free wealth positive again:
        // M = (1/3 (60'000 − 0.03 × 100'000) − 10'000) / 0.04 = 225'000; free wealth −100'000 + 225'000 ≥ 0.
        let m = purchase_max_mortgage(1.0 / 3.0, 0.05, 60_000.0, 10_000.0, 0.03, -100_000.0, 800_000.0);
        assert!(close(m, 225_000.0), "{m}");
    }
}

mod tests_withdrawal {
    use crate::sim::vpw_rate;

    #[test]
    fn vpw_rate_is_annuity_factor() {
        assert!((vpw_rate(0.0, 25.0) - 0.04).abs() < 1e-12);
        // 30 years at 3 %: known annuity factor 0.0510
        assert!((vpw_rate(0.03, 30.0) - 0.051019).abs() < 1e-5);
        // in the last year everything is withdrawn, never more than the wealth
        assert!(vpw_rate(0.02, 0.0) <= 1.0 && vpw_rate(0.02, 0.5) <= 1.0);
        assert!(vpw_rate(0.02, 20.0) > vpw_rate(0.02, 30.0));
    }
}

mod tests_schedule {
    use crate::model::Tranche;
    use crate::sim::compile_property::schedule;
    use crate::time::YearMonth;

    fn tranche(periods: &[(f64, f64)], after: &str) -> Tranche {
        let periods: Vec<_> = periods
            .iter()
            .map(|(term, rate)| serde_json::json!({"type": "fixed", "term": term, "rate": rate}))
            .collect();
        serde_json::from_value(serde_json::json!({"name": "T", "amount": 1000, "after": after, "periods": periods}))
            .unwrap()
    }

    // #40: Periods until before `limit`, renewal or repayment after the last period.
    #[test]
    fn periods_until_the_limit() {
        let a = YearMonth::new(2030, 1);
        let s = schedule(
            &tranche(&[(1.0, 0.01), (2.0, 0.02)], "renew"),
            a,
            YearMonth::new(2036, 1),
        );
        let ends: Vec<_> = s.periods.iter().map(|p| (p.start, p.end, p.index, p.rate)).collect();
        assert_eq!(
            ends,
            vec![
                (a, YearMonth::new(2031, 1), 0, 0.01),
                (YearMonth::new(2031, 1), YearMonth::new(2033, 1), 1, 0.02),
                (YearMonth::new(2033, 1), YearMonth::new(2035, 1), 2, 0.02),
                (YearMonth::new(2035, 1), YearMonth::new(2037, 1), 3, 0.02),
            ]
        );
        assert_eq!(s.repay_at, None);
        // A period that ends exactly at the limit: no further one
        let s = schedule(&tranche(&[(1.0, 0.01)], "renew"), a, YearMonth::new(2032, 1));
        assert_eq!(s.periods.len(), 2);
        // Repayment: at the end of the last period if it lies before the limit
        let s = schedule(
            &tranche(&[(1.0, 0.01), (2.0, 0.02)], "repay"),
            a,
            YearMonth::new(2036, 1),
        );
        assert_eq!((s.periods.len(), s.repay_at), (2, Some(YearMonth::new(2033, 1))));
        let s = schedule(
            &tranche(&[(1.0, 0.01), (2.0, 0.02)], "repay"),
            a,
            YearMonth::new(2033, 1),
        );
        assert_eq!(s.repay_at, None);
        // At most 1000 periods
        let s = schedule(&tranche(&[(1.0 / 12.0, 0.01)], "renew"), a, YearMonth::new(2200, 1));
        assert_eq!(s.periods.len(), 1000);
        assert!(schedule(&tranche(&[], "renew"), a, YearMonth::new(2036, 1))
            .periods
            .is_empty());
    }
}

mod tests_pre_levels {
    use crate::sim::run::pre_levels;

    #[test]
    fn issue_103_pre_levels_walk_back_from_the_start_level() {
        // Lead-in +10 %, then +20 %: start = 1, before that 1/1.2, before that 1/1.2/1.1.
        let l = pre_levels(&[0.10, 0.20], 3);
        assert_eq!(l.len(), 3);
        assert!((l[2] - 1.0).abs() < 1e-12);
        assert!((l[1] - 1.0 / 1.2).abs() < 1e-12);
        assert!((l[0] - 1.0 / 1.2 / 1.1).abs() < 1e-12);
        assert_eq!(pre_levels(&[], 3), vec![1.0]);
    }

    #[test]
    fn issue_103_pre_levels_total_loss_stays_finite() {
        // A return of -100 % must not divide by 0.
        let l = pre_levels(&[-1.0], 1);
        assert_eq!(l.len(), 2);
        assert!(l[0].is_finite() && l[0] > 1e6);
        assert_eq!(l[1], 1.0);
    }
}

mod tests_ledger {
    use crate::sim::*;

    /// #133: Every field has its own power of two, so every wrong sign changes the sum.
    #[test]
    fn issue_133_ledger_sum_signs() {
        let l = Ledger {
            income: 1.0,
            extras: 2.0,
            savings: 4.0,
            living: 8.0,
            housing: 16.0,
            amortization: 32.0,
            taxes: 64.0,
            market: 128.0,
            pk_contributions: 256.0,
            pk_interest: 512.0,
            p3a_interest: 1024.0,
            revaluation: 2048.0,
            annuity: 4096.0,
            care: 8192.0,
        };
        let plus = 1.0 + 2.0 + 4.0 + 32.0 + 128.0 + 256.0 + 512.0 + 1024.0 + 2048.0;
        let minus = 8.0 + 16.0 + 64.0 + 4096.0 + 8192.0;
        assert_eq!(l.sum(), plus - minus);
        assert_eq!(Ledger::default().sum(), 0.0);
    }
}

mod issue_371_tests {
    use crate::sim::*;

    /// Purchase in 2030-01 with «80 % des Kaufpreises», price 300'000, one tranche, 1'000'000 in cash.
    fn simulator() -> Simulator {
        let v = serde_json::json!({
            "project": { "name": "Kauf" },
            "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
            "milestones": [
                { "id": "start", "kind": "date", "date": "2029-12" },
                { "id": "end", "kind": "date", "date": "2030-12" }
            ],
            "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "start" } },
            "flows": { "income": 10000, "spending": 0 },
            "wealth": { "stocks": 0, "bonds": 0, "cash": 1_000_000, "stockShare": 0, "reserveMonths": 0 },
            "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
            "taxes": { "multiplier": 1.0, "income": [[0, 0]], "wealth": [], "capital": [], "propertyGain": { "brackets": [[0, 0]] } },
            "realestate": {
                "emergencyMonths": 0,
                "affordability": { "sustainability": 1, "imputedRate": 0.05, "fixCosts": 0, "wealthContribution": 0, "maxLoanToValue": 0.8 },
                "properties": [ { "id": "neu", "name": "Neu", "status": "planned", "price": 300_000, "buy": "2030-01",
                    "fixCosts": 0, "inflation": false, "mortgage": { "amountMode": "maxLoan", "tranches": [
                        { "name": "A", "amount": 0, "periods": [ { "type": "fixed", "term": 10, "rate": 0.02 } ] } ] } } ]
            }
        });
        Simulator::new(&serde_json::from_value(v).unwrap()).unwrap()
    }

    fn purchase(s: &Simulator) -> (Option<f64>, Option<f64>) {
        let r = s.run(&crate::market::fixed_path(&s.fixed, s.start, s.months()), true);
        let e = r.property_events.iter().find(|e| e.price.is_some()).expect("purchase");
        (e.mortgage, e.equity)
    }

    /// #371/AK2: Without a tranche `try_buy` books no mortgage: the whole price is paid from wealth (before, a
    /// mortgage of 80 % was booked that no tranche carried: no debt, no interest, wealth too high). The validation
    /// rejects such a plan (AK1), so the tranches are removed after it.
    #[test]
    fn issue_371_ak2_try_buy_without_tranche_books_no_mortgage() {
        let mut s = simulator();
        // With the tranche: a mortgage (limited by affordability), the rest as equity.
        let (mortgage, equity) = purchase(&s);
        assert!(
            mortgage.unwrap() > 0.0 && mortgage.unwrap() + equity.unwrap() == 300_000.0,
            "{mortgage:?}"
        );
        s.props[0].tranche_defs.clear();
        assert_eq!(purchase(&s), (Some(0.0), Some(300_000.0)));
    }
}

mod tests_deductions {
    use crate::sim::*;

    /// #379/AK1: The 13th pension first rounds to whole centimes and then divides in integers, half away from zero:
    /// 1'024.86 / 12 = 85.405 → 8'541 Rp. (before 8'540), 1'536.54 / 12 = 128.045 → 12'805 Rp., i.e. 1'537 Fr. a year
    /// (before 1'536).
    #[test]
    fn issue_379_ak1_ahv13_share_rounds_half_centimes_up() {
        assert_eq!(ahv13_share_centimes(1024.86), 8541.0);
        assert_eq!(ahv13_share_centimes(1536.54), 12805.0);
        assert_eq!((12.0 * ahv13_share_centimes(1536.54) / 100.0).round(), 1537.0);
        assert_eq!(ahv13_share_centimes(2450.0), 20417.0);
        assert_eq!(ahv13_share_centimes(1200.0), 10000.0);
        assert_eq!(ahv13_share_centimes(0.0), 0.0);
        assert_eq!(ahv13_share_centimes(-1536.54), -12805.0);
    }

    /// #379/AK2: Without deductions from wealth the taxable wealth is never negative either.
    #[test]
    fn issue_379_ak2_taxable_wealth_without_deductions_never_negative() {
        let s = simulator(plan(true));
        let m = YearMonth::new(2030, 6);
        assert_eq!(s.taxable_wealth(m, -20_000.0, 1.0, 1.0), (0.0, None));
        assert_eq!(s.taxable_wealth(m, 50_000.0, 1.0, 1.0), (50_000.0, None));
    }

    fn simulator(v: serde_json::Value) -> Simulator {
        Simulator::new(&serde_json::from_value(v).unwrap()).unwrap()
    }

    fn plan(deduct: bool) -> serde_json::Value {
        serde_json::json!({
            "project": { "name": "Abzug" },
            "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
            "milestones": [
                { "id": "start", "kind": "date", "date": "2030-01" },
                { "id": "end", "kind": "date", "date": "2031-12" }
            ],
            "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "start" } },
            "flows": { "income": 0, "spending": 0 },
            "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0, "reserveMonths": 0 },
            "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
            "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [], "deductPillar3a": deduct },
            "limits": { "pillar3aMax": 7000 }
        })
    }

    /// #131/AK1: At most the maximum per person (settings), growing with the price index; switched off: nothing.
    #[test]
    fn issue_131_ak1_pillar3a_capped_per_person() {
        let s = simulator(plan(true));
        let acc = YearDeductions {
            months: 12,
            pillar3a: [9000.0, 0.0],
            ..Default::default()
        };
        let (t, b) = s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.0);
        assert_eq!(b.pillar3a, 7000.0);
        assert!((t - 9300.0).abs() < 1e-9);
        assert!(
            (s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.1)
                .1
                .pillar3a
                - 7700.0)
                .abs()
                < 1e-9
        );
        let acc = YearDeductions {
            months: 12,
            pillar3a: [5000.0, 0.0],
            ..Default::default()
        };
        assert_eq!(
            s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.0)
                .1
                .pillar3a,
            5000.0
        );
        assert_eq!(
            simulator(plan(false))
                .income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.0)
                .1
                .pillar3a,
            0.0
        );
    }

    /// #230/AK1: Hand value: a deduction of 20'000 plus «zusätzlich» 3'000 per year gives 23'000 (income 100'000,
    /// taxable 77'000); the extra is averaged over the months of the year and grows with the price index.
    /// #230/AK2: A one-off deduction comes on top, nominal.
    #[test]
    fn issue_230_ak1_ak2_extra_hand_value() {
        let s = simulator(plan(false));
        let acc = YearDeductions {
            months: 12,
            own_amount: 12.0 * 20_000.0,
            extra: 12.0 * 3000.0,
            ..Default::default()
        };
        let (t, b) = s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.0);
        assert_eq!(b.own + b.extra, 23_000.0);
        assert_eq!(b.taxable_canton, 77_000.0);
        assert!((t - 7700.0).abs() < 1e-9);
        let (_, b) = s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.1);
        assert!((b.extra - 3300.0).abs() < 1e-9);
        // #230/AK2: one-off on top, nominal
        let acc = YearDeductions {
            one_off: 50_000.0,
            ..acc
        };
        let (_, b) = s.income_tax(YearMonth::new(2030, 12), 100_000.0, &[], &acc, 1.1);
        assert_eq!(b.one_off, 50_000.0);
    }

    /// #131/AK3: Before the first row there is no deduction; #344: a row starting in the year counts in full.
    #[test]
    fn issue_131_ak3_deduction_row_lookup() {
        let mut v = plan(false);
        v["taxes"]["deductions"] = serde_json::json!([
            { "from": "2030-07", "kind": "own", "amount": 1200 },
            { "from": "2031-01", "kind": "own", "amount": 2400 } ]);
        let s = simulator(v);
        assert!(s.deduction_at(YearMonth::new(2030, 6)).is_none());
        assert_eq!(s.deduction_at(YearMonth::new(2030, 7)).unwrap().amount, 1200.0);
        assert_eq!(s.deduction_at(YearMonth::new(2031, 1)).unwrap().amount, 2400.0);
        let mut acc = YearDeductions::default();
        for m in 1..=12 {
            s.add_deduction_month(&mut acc, YearMonth::new(2030, m), 1000.0);
        }
        // #344: the row starting in the year counts its whole amount per year
        let (_, b) = s.income_tax(YearMonth::new(2030, 12), 12_000.0, &[], &acc, 1.0);
        assert_eq!(b.own, 1200.0);
        assert_eq!(b.taxable_canton, 10_800.0);
    }
}

/// #319/AK4: Compiling the plan (`Simulator::new`, split up in #319) – cases the mutation tests found untested.
mod issue_319_tests {
    use crate::sim::*;

    fn simulator(v: serde_json::Value) -> Simulator {
        Simulator::new(&serde_json::from_value(v).unwrap()).unwrap()
    }

    fn plan() -> serde_json::Value {
        serde_json::json!({
            "project": { "name": "Compile" },
            "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
            "milestones": [
                { "id": "start", "kind": "date", "date": "2030-01" },
                { "id": "end", "kind": "date", "date": "2031-12" }
            ],
            "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "start" } },
            "flows": { "income": 0, "spending": 0 },
            "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0, "reserveMonths": 0 },
            "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
            "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [] },
            "limits": { "pillar3aMax": 7000 }
        })
    }

    /// One-off deductions from income and from wealth add up per tax year, in the order of their first year.
    #[test]
    fn issue_319_ak4_one_off_deductions_add_up_per_tax_year() {
        let mut p = plan();
        let rows = serde_json::json!([
            { "year": 2030, "amount": 100 },
            { "year": 2031, "amount": 50 },
            { "year": 2030, "amount": 25 }
        ]);
        p["taxes"]["oneOffDeductions"] = rows.clone();
        p["taxes"]["oneOffWealthDeductions"] = rows;
        let s = simulator(p);
        assert_eq!(s.tax.one_off, vec![(2030, 125.0), (2031, 50.0)]);
        assert_eq!(s.tax.one_off_wealth, vec![(2030, 125.0), (2031, 50.0)]);
    }

    /// #250: A married person alone pays the taxes of a married couple, but the AHV cap for couples needs two persons;
    /// #150: lump sums are taxed per person only for an unmarried couple.
    #[test]
    fn issue_319_ak4_couple_rules_need_two_persons() {
        let mut p = plan();
        p["household"]["married"] = serde_json::json!(false);
        assert!(!simulator(p.clone()).capital_per_person);
        p["household"]["married"] = serde_json::json!(true);
        p["household"]["marriedNoted"] = serde_json::json!(true);
        let s = simulator(p);
        assert_eq!(s.couple_cap, None);
        assert!(!s.capital_per_person);
    }

    /// #300/AK5, #301: With tranches only early withdrawals for home ownership before the earliest ordinary payout
    /// (5 years before the reference age, here 2040-01) stay in the payout plan.
    #[test]
    fn issue_319_ak4_tranches_keep_only_early_withdrawals() {
        let mut p = plan();
        p["realestate"] = serde_json::json!({ "properties": [{ "name": "Haus", "status": "owned", "price": 500000,
            "worth": 800000, "bought": "2010-01", "sell": "never", "fixCosts": 0 }] });
        p["taxes"]["propertyGain"] = serde_json::json!({ "brackets": [[0, 0]], "reduction": 0.0 });
        p["pillar3a"] = serde_json::json!([{
            "person": "A",
            "balance": 10000,
            "tranches": { "enabled": true, "fromAge": 60, "count": 5 },
            "payouts": [
                { "date": "2035-01", "amount": 1000, "use": "home" },
                { "date": "2041-01", "amount": 1000, "use": "home" },
                { "date": "2040-01", "amount": 1000, "use": "home" },
                { "date": "2036-01", "amount": 1000, "use": "wealth" }
            ]
        }]);
        let s = simulator(p);
        let kept: Vec<usize> = s.accounts[0].payouts.iter().map(|x| x.3).collect();
        assert_eq!(kept, vec![0]);
        assert_eq!(s.accounts[0].tranches.len(), 5);
    }
}

mod issue_407_tests {
    use crate::sim::mortgage::{covered_months, threshold_months};

    /// #407/AK1: months covered = liquid wealth / monthly gap; 0 without a gap (no division by 0 = infinity) and 0
    /// for negative wealth. Breaks with `gap >= 0.0` (infinity) or a wrong operator.
    #[test]
    fn issue_407_ak1_covered_months_by_gap() {
        assert_eq!(covered_months(100_000.0, 40_000.0), 2.5);
        assert_eq!(covered_months(100_000.0, 0.0), 0.0);
        assert_eq!(covered_months(100_000.0, -5.0), 0.0);
        assert_eq!(covered_months(-1_000.0, 500.0), 0.0);
    }

    /// #407/AK1: the threshold in months is shown with one decimal.
    #[test]
    fn issue_407_ak1_threshold_months_one_decimal() {
        assert_eq!(threshold_months(24.0), 24.0);
        assert_eq!(threshold_months(18.26), 18.3);
    }
}

/// #422/AK1: cases of the mutation test of 6.12.2026 in the simulation.
mod issue_422;

/// #444: the retirement event without pension fund assets.
mod issue_444;

/// #430: taxes in part years.
mod issue_430;
