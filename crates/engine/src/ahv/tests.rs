use super::*;

#[test]
fn issue_191_ak2_rate_tables_match_leaflet_3_04() {
    // reduction: 6.8 % per year, month by month (spot checks of the table) and at most 13.6 %
    let early = [
        (1, 0.6),
        (2, 1.1),
        (3, 1.7),
        (6, 3.4),
        (11, 6.2),
        (12, 6.8),
        (15, 8.5),
        (18, 10.2),
        (23, 13.0),
        (24, 13.6),
    ];
    for (m, pct) in early {
        assert_eq!(EARLY_REDUCTION_PCT[m], pct, "{m} Monate");
        assert!((rate(-(m as i32)) + pct / 100.0).abs() < 1e-12);
    }
    for (m, pct) in EARLY_REDUCTION_PCT.iter().enumerate() {
        let linear = 6.8 * m as f64 / 12.0;
        assert!((pct - linear).abs() <= 0.05 + 1e-9, "{m}");
    }
    assert_eq!(rate(-30), -0.136);
    // supplement: whole years and quarter steps
    let late = [
        (12, 5.2),
        (14, 5.2),
        (15, 6.6),
        (18, 8.0),
        (21, 9.4),
        (24, 10.8),
        (27, 12.3),
        (30, 13.9),
        (33, 15.5),
        (36, 17.1),
        (39, 18.8),
        (42, 20.5),
        (45, 22.2),
        (48, 24.0),
        (51, 25.8),
        (54, 27.7),
        (57, 29.6),
        (59, 29.6),
        (60, 31.5),
        (70, 31.5),
    ];
    for (m, pct) in late {
        assert!((rate(m) - pct / 100.0).abs() < 1e-12, "{m} Monate: {}", rate(m));
    }
    assert_eq!(rate(0), 0.0);
    assert_eq!(rate(11), 0.0);
    assert_eq!(RATES_VALID_FROM, 2026);
    assert_eq!(REFERENCE_AGE_MONTHS, 780);
}

#[test]
fn issue_191_ak3_ak4_ak5_adjusted_pensions() {
    // amounts in whole francs: 2'520 × 13.6 % = 342.72 → 343; 2'000 × 8.5 % = 170; 2'520 × 17.1 % = 430.92 → 431
    assert_eq!(adjusted(2520.0, -24), 2177.0);
    assert_eq!(adjusted(2000.0, -15), 1830.0);
    assert_eq!(adjusted(2520.0, 36), 2951.0);
    assert_eq!(adjusted(2520.0, 0), 2520.0);
    assert_eq!(at_reference_age(2177.28, -24), 2520.0);
    assert_eq!(at_reference_age(2950.92, 36), 2520.0);
    let birth = YearMonth::new(1967, 3);
    assert_eq!(offset(birth, YearMonth::new(2030, 3)), -24);
    assert_eq!(offset(birth, YearMonth::new(2035, 6)), 39);
}

fn ym(y: i32, m: u32) -> YearMonth {
    YearMonth::new(y, m)
}

/// Person with the pension `entered` at 65, reference age in `reference`, payout `at`.
fn person(entered: f64, reference: YearMonth, at: Option<YearMonth>) -> Person {
    Person {
        entered,
        at,
        reference,
        indexed: true,
    }
}

/// Steps from `from` to `to` (inclusive); returns the pensions per person in each month.
fn run(calc: &mut Calc, from: YearMonth, to: YearMonth) -> Vec<(YearMonth, Vec<f64>)> {
    let mut out = vec![];
    let mut m = from;
    while m <= to {
        calc.step(m, m == from);
        out.push((m, (0..calc.st.len()).map(|i| calc.paid(i)).collect()));
        m = m.plus(1);
    }
    out
}

fn at(out: &[(YearMonth, Vec<f64>)], m: YearMonth) -> Vec<f64> {
    out.iter().find(|(x, _)| *x == m).unwrap().1.clone()
}

fn couple(a: Person, b: Person) -> Calc {
    Calc::new(vec![a, b], Some(3780.0))
}

const CAP: f64 = 3780.0;

/// #191/AK11: Both at 65: capped from the month the second reaches 65, 1'890 each.
#[test]
fn issue_191_ak11_both_at_65_capped_from_the_second_reference_age() {
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2032, 1), Some(ym(2032, 1))),
    );
    let out = run(&mut c, ym(2029, 1), ym(2033, 12));
    assert_eq!(at(&out, ym(2029, 12)), vec![0.0, 0.0]);
    assert_eq!(at(&out, ym(2031, 12)), vec![2520.0, 0.0]);
    assert_eq!(at(&out, ym(2032, 1)), vec![1890.0, 1890.0]);
    assert_eq!(at(&out, ym(2033, 12)), vec![1890.0, 1890.0]);
}

/// #191/AK12: Sum below the cap: no cap; A 2'000 at 63 → 2'000 − 272 = 1'728, B 1'500.
#[test]
fn issue_191_ak12_sum_below_the_cap() {
    let mut c = couple(
        person(2000.0, ym(2032, 1), Some(ym(2030, 1))),
        person(1500.0, ym(2031, 1), Some(ym(2031, 1))),
    );
    let out = run(&mut c, ym(2030, 1), ym(2033, 12));
    assert_eq!(at(&out, ym(2030, 6)), vec![1728.0, 0.0]);
    assert_eq!(at(&out, ym(2031, 6)), vec![1728.0, 1500.0]);
    assert_eq!(at(&out, ym(2033, 6)), vec![1728.0, 1500.0]);
}

/// #191/AK13: Unmarried (no cap): A at 63 → 2'177, B at 65 → 2'520.
#[test]
fn issue_191_ak13_unmarried_no_cap() {
    let mut c = Calc::new(
        vec![
            person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
            person(2520.0, ym(2031, 1), Some(ym(2031, 1))),
        ],
        None,
    );
    let out = run(&mut c, ym(2030, 1), ym(2033, 12));
    assert_eq!(at(&out, ym(2033, 6)), vec![2177.0, 2520.0]);
    // a cap for one person is ignored
    let mut one = Calc::new(vec![person(2520.0, ym(2030, 1), Some(ym(2030, 1)))], Some(1000.0));
    assert_eq!(at(&run(&mut one, ym(2030, 1), ym(2030, 2)), ym(2030, 2)), vec![2520.0]);
}

/// #191/AK14: A early, B without entitlement during the whole early payout: reduction from the full pension
/// (343); once capped A 1'890 − 343 = 1'547, B 1'890.
#[test]
fn issue_191_ak14_early_payout_before_the_spouse_is_entitled() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2035, 1), Some(ym(2035, 1))),
    );
    let out = run(&mut c, ym(2030, 1), ym(2036, 12));
    assert_eq!(at(&out, ym(2030, 6)), vec![2177.0, 0.0]);
    assert_eq!(at(&out, ym(2033, 6)), vec![2177.0, 0.0]);
    assert_eq!(at(&out, ym(2035, 1)), vec![1547.0, 1890.0]);
    assert!(at(&out, ym(2035, 1)).iter().sum::<f64>() < CAP);
}

/// #191/AK15: A 24 months early, B reaches 65 after 12 months: first 2'177, then 1'890 − 257 = 1'633; from A's 65
/// the reduction from the average 13.6 % × 2'205 = 299.88 → 300, A 1'590.
#[test]
fn issue_191_ak15_spouse_reaches_65_during_the_early_payout() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2031, 1), Some(ym(2031, 1))),
    );
    let out = run(&mut c, ym(2030, 1), ym(2033, 12));
    assert_eq!(at(&out, ym(2030, 12)), vec![2177.0, 0.0]);
    assert_eq!(at(&out, ym(2031, 1)), vec![1633.0, 1890.0]);
    assert_eq!(at(&out, ym(2031, 12)), vec![1633.0, 1890.0]);
    assert_eq!(at(&out, ym(2032, 1)), vec![1590.0, 1890.0]);
    assert_eq!(at(&out, ym(2033, 12)), vec![1590.0, 1890.0]);
}

/// #191/AK16: Both early at 63 in the same month: capped at once, 1'890 − 257 = 1'633 each, also after 65.
#[test]
fn issue_191_ak16_both_early_in_the_same_month() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
    );
    let out = run(&mut c, ym(2030, 1), ym(2033, 12));
    assert_eq!(at(&out, ym(2030, 1)), vec![1633.0, 1633.0]);
    assert_eq!(at(&out, ym(2033, 12)), vec![1633.0, 1633.0]);
}

/// #191/AK17: A defers 3 years, B already draws: B capped at 1'890 from A's 65 although A draws nothing; from 68
/// A 1'890 + 323 = 2'213. The supplement lies outside the cap (sum 4'103 > 3'780).
#[test]
fn issue_191_ak17_deferral_while_the_spouse_draws() {
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2033, 1))),
        person(2520.0, ym(2028, 1), Some(ym(2028, 1))),
    );
    let out = run(&mut c, ym(2028, 1), ym(2034, 12));
    assert_eq!(at(&out, ym(2029, 12)), vec![0.0, 2520.0]);
    assert_eq!(at(&out, ym(2030, 1)), vec![0.0, 1890.0]);
    assert_eq!(at(&out, ym(2032, 12)), vec![0.0, 1890.0]);
    assert_eq!(at(&out, ym(2033, 1)), vec![2213.0, 1890.0]);
    assert_eq!(at(&out, ym(2034, 12)).iter().sum::<f64>(), 4103.0);
}

/// #191/AK18: A defers 1 year, B without entitlement meanwhile: supplement from the full pension 131, A 2'651;
/// once capped A 1'890 + 131 = 2'021, B 1'890.
#[test]
fn issue_191_ak18_deferral_before_the_spouse_is_entitled() {
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2031, 1))),
        person(2520.0, ym(2033, 1), Some(ym(2033, 1))),
    );
    let out = run(&mut c, ym(2030, 1), ym(2034, 12));
    assert_eq!(at(&out, ym(2030, 6)), vec![0.0, 0.0]);
    assert_eq!(at(&out, ym(2031, 1)), vec![2651.0, 0.0]);
    assert_eq!(at(&out, ym(2033, 1)), vec![2021.0, 1890.0]);
}

/// #191/AK19: A payout less than one year after 65: no supplement, no pension before.
#[test]
fn issue_191_ak19_deferral_under_one_year_gets_no_supplement() {
    let mut c = Calc::new(vec![person(2520.0, ym(2030, 1), Some(ym(2030, 7)))], None);
    let out = run(&mut c, ym(2030, 1), ym(2031, 12));
    assert_eq!(at(&out, ym(2030, 6)), vec![0.0]);
    assert_eq!(at(&out, ym(2030, 7)), vec![2520.0]);
}

/// #191/AK21: Inflation 10 %: pension, cap, reduction and supplement rise alike in January. Case AK14 from 2035:
/// (1'890 − 343) × 1.1 = 1'701.70 and 1'890 × 1.1 = 2'079; case AK17 after 68: (1'890 + 323) × 1.1 = 2'434.30.
#[test]
fn issue_191_ak21_inflation_raises_pension_cap_reduction_and_supplement_alike() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2035, 1), Some(ym(2035, 1))),
    );
    run(&mut c, ym(2030, 1), ym(2035, 12));
    c.adjust(1.1);
    c.step(ym(2036, 1), false);
    assert!((c.paid(0) - 1547.0 * 1.1).abs() < 1e-9, "{}", c.paid(0));
    assert!((c.paid(1) - 1890.0 * 1.1).abs() < 1e-9, "{}", c.paid(1));
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2033, 1))),
        person(2520.0, ym(2028, 1), Some(ym(2028, 1))),
    );
    run(&mut c, ym(2028, 1), ym(2033, 12));
    c.adjust(1.1);
    c.step(ym(2034, 1), false);
    assert!((c.paid(0) - 2213.0 * 1.1).abs() < 1e-9, "{}", c.paid(0));
    // a pension that is not indexed stays; the cap rises with the other
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
        Person {
            indexed: false,
            ..person(2520.0, ym(2030, 1), Some(ym(2030, 1)))
        },
    );
    c.step(ym(2030, 1), true);
    c.adjust(1.1);
    c.step(ym(2031, 1), false);
    assert!((c.total() - CAP * 1.1).abs() < 1e-9, "{}", c.total());
}

/// #191/AK22: The simulation starts during or after the early payout: the months before count with the amounts at
/// the start. Case AK15 from 06.2031 (capped 1'890): reduction 13.6 % × 1'890 = 257, A 1'633 from 01.2032.
#[test]
fn issue_191_ak22_months_before_the_start_count_with_the_amounts_at_the_start() {
    let make = || {
        couple(
            person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
            person(2520.0, ym(2031, 1), Some(ym(2031, 1))),
        )
    };
    let out = run(&mut make(), ym(2031, 6), ym(2032, 6));
    assert_eq!(at(&out, ym(2031, 6)), vec![1633.0, 1890.0]);
    assert_eq!(at(&out, ym(2032, 1)), vec![1633.0, 1890.0]);
    // start after the early payout: the same
    let out = run(&mut make(), ym(2033, 1), ym(2033, 2));
    assert_eq!(at(&out, ym(2033, 1)), vec![1633.0, 1890.0]);
    // deferral before the start (AK18 from 2032): supplement 5.2 % × 2'520 = 131
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2031, 1))),
        person(2520.0, ym(2033, 1), Some(ym(2033, 1))),
    );
    let out = run(&mut c, ym(2032, 1), ym(2033, 1));
    assert_eq!(at(&out, ym(2032, 1)), vec![2651.0, 0.0]);
    assert_eq!(at(&out, ym(2033, 1)), vec![2021.0, 1890.0]);
}

/// #191/AK23: One person never draws AHV: the other is never capped.
#[test]
fn issue_191_ak23_spouse_without_ahv_never_caps() {
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2031, 1), None),
    );
    let out = run(&mut c, ym(2030, 1), ym(2040, 12));
    assert!(out.iter().all(|(_, v)| v == &vec![2520.0, 0.0]));
    assert_eq!(c.projected(ym(2045, 1)), 2520.0);
}

/// #191: The projection for the planning of the year: pensions not yet due from their payout, with the cap and
/// the reduction as known.
#[test]
fn issue_191_projection_of_later_months() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2035, 1), Some(ym(2035, 1))),
    );
    assert_eq!(c.projected(ym(2029, 12)), 0.0);
    assert_eq!(c.projected(ym(2030, 1)), 2177.0);
    run(&mut c, ym(2030, 1), ym(2033, 1));
    assert_eq!(c.projected(ym(2034, 6)), 2177.0);
    assert_eq!(c.projected(ym(2035, 1)), 1547.0 + 1890.0);
}

/// Deflation of −8.4 % followed by +15.7 % (#280): factor of the second January 0.916 × 1.157.
const DEFLATION: f64 = 0.916;
const RECOVERY: f64 = 1.157;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
}

/// #280/AK1, AK2: Pension 2'500 per month (30'000 per year): −8.4 % → 2'500 stays; then +15.7 % → 2'500 × 0.916 ×
/// 1.157 = 2'649.53 (31'794.36 per year, +6.0 %, not 34'710); afterwards +2 % on top as usual.
#[test]
fn issue_280_ak1_ak2_pension_never_falls_and_rises_only_above_the_peak() {
    let mut c = Calc::new(vec![person(2500.0, ym(2030, 1), Some(ym(2030, 1)))], None);
    c.step(ym(2030, 1), true);
    c.adjust(DEFLATION);
    c.step(ym(2031, 1), false);
    close(c.paid(0), 2500.0);
    c.adjust(RECOVERY);
    c.step(ym(2032, 1), false);
    close(c.paid(0), 2500.0 * DEFLATION * RECOVERY);
    assert!((c.paid(0) * 12.0 - 31_794.36).abs() < 0.01, "{}", c.paid(0) * 12.0);
    c.adjust(1.02);
    c.step(ym(2033, 1), false);
    close(c.paid(0), 2500.0 * DEFLATION * RECOVERY * 1.02);
    // two years of deflation in a row: the peak stays, the recovery must first make up both
    let mut c = Calc::new(vec![person(2500.0, ym(2030, 1), Some(ym(2030, 1)))], None);
    c.step(ym(2030, 1), true);
    for f in [0.95, 0.95, 1.05, 1.06] {
        c.adjust(f);
    }
    c.step(ym(2034, 1), false);
    close(c.paid(0), 2500.0 * 0.95 * 0.95 * 1.05 * 1.06);
}

/// #280/AK3: Cap, reduction of an early payout and supplement of a deferral follow the same rule. Cases of
/// #191/AK21: A 1'547 (capped 1'890 − reduction 343), B 1'890; deferral 2'213 (1'890 + 323).
#[test]
fn issue_280_ak3_cap_reduction_and_supplement_follow_the_floor() {
    let mut c = couple(
        person(2520.0, ym(2032, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2035, 1), Some(ym(2035, 1))),
    );
    run(&mut c, ym(2030, 1), ym(2035, 12));
    c.adjust(DEFLATION);
    c.step(ym(2036, 1), false);
    close(c.paid(0), 1547.0);
    close(c.paid(1), 1890.0);
    c.adjust(RECOVERY);
    c.step(ym(2037, 1), false);
    close(c.paid(0), 1547.0 * DEFLATION * RECOVERY);
    close(c.paid(1), 1890.0 * DEFLATION * RECOVERY);
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2033, 1))),
        person(2520.0, ym(2028, 1), Some(ym(2028, 1))),
    );
    run(&mut c, ym(2028, 1), ym(2033, 12));
    c.adjust(DEFLATION);
    c.step(ym(2034, 1), false);
    close(c.paid(0), 2213.0);
    close(c.total(), 2213.0 + 1890.0);
    c.adjust(RECOVERY);
    c.step(ym(2035, 1), false);
    close(c.paid(0), 2213.0 * DEFLATION * RECOVERY);
    close(c.total(), (2213.0 + 1890.0) * DEFLATION * RECOVERY);
}

/// #284/AK6: The highest level counts from the simulation start for every indexed amount: a pension that starts
/// after the deflation starts at the entered pension and rises only above the peak, like the running one.
#[test]
fn issue_284_ak6_floor_from_the_start_also_before_the_entitlement() {
    let mut c = Calc::new(
        vec![
            person(2000.0, ym(2030, 1), Some(ym(2030, 1))),
            person(2000.0, ym(2031, 6), Some(ym(2031, 6))),
        ],
        None,
    );
    run(&mut c, ym(2030, 1), ym(2030, 12));
    c.adjust(DEFLATION);
    run(&mut c, ym(2031, 1), ym(2031, 12));
    close(c.paid(1), 2000.0);
    c.adjust(RECOVERY);
    c.step(ym(2032, 1), false);
    close(c.paid(0), 2000.0 * DEFLATION * RECOVERY);
    close(c.paid(1), 2000.0 * DEFLATION * RECOVERY);
}

/// Steps month by month from `from` to `to` and calls [`Calc::index`] in every January after `from` with the
/// constant `inflation` (as the simulation: price factor since the previous January, years since the start).
fn simulate(calc: &mut Calc, from: YearMonth, to: YearMonth, inflation: f64) -> Vec<(YearMonth, Vec<f64>)> {
    let mut out = vec![];
    let mut m = from;
    while m <= to {
        if m.month() == 1 && m > from {
            calc.index(m.year(), f64::from(from.until(m)) / 12.0, 1.0 + inflation);
        }
        calc.step(m, m == from);
        out.push((m, (0..calc.st.len()).map(|i| calc.paid(i)).collect()));
        m = m.plus(1);
    }
    out
}

/// Mixed index after `years` with inflation 1 % and real wage growth 0.5 %.
fn mix(years: i32) -> f64 {
    let price = 1.01_f64.powi(years);
    (price + price * 1.005_f64.powi(years)) / 2.0
}

/// #284/AK2, AK3: Start 01.2030, pension 2'000 from the start, inflation 1 %, real wages 0.5 %: 01.2031 2'025.05
/// (mixed index (1.01 + 1.01 × 1.005) / 2), 01.2032 unchanged, 01.2033 2'000 × mixed index after 3 years.
#[test]
fn issue_284_ak2_ak3_adjusted_in_odd_years_by_the_mixed_index() {
    let mut c = Calc::new(vec![person(2000.0, ym(2030, 1), Some(ym(2030, 1)))], None).with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2033, 12), 0.01);
    close(at(&out, ym(2030, 12))[0], 2000.0);
    assert!(
        (at(&out, ym(2031, 1))[0] - 2025.05).abs() < 0.005,
        "{:?}",
        at(&out, ym(2031, 1))
    );
    close(at(&out, ym(2031, 1))[0], 2000.0 * 1.012525);
    close(at(&out, ym(2032, 1))[0], at(&out, ym(2031, 1))[0]);
    close(at(&out, ym(2032, 12))[0], at(&out, ym(2031, 1))[0]);
    close(at(&out, ym(2033, 1))[0], 2000.0 * mix(3));
    // the mixed index lies between the price and the wage index
    assert!(mix(3) > 1.01_f64.powi(3) && mix(3) < (1.01_f64 * 1.005).powi(3));
}

/// #284/AK4: A price rise of more than 4 % since the previous January also adjusts in an even year; 4 % exactly
/// does not.
#[test]
fn issue_284_ak4_more_than_4_percent_adjusts_in_an_even_year() {
    let make = || Calc::new(vec![person(2000.0, ym(2030, 1), Some(ym(2030, 1)))], None).with_real_wage(0.0);
    let mut c = make();
    c.step(ym(2030, 1), true);
    c.index(2030, 0.0, 1.0);
    c.index(2032, 2.0, 1.05);
    c.step(ym(2032, 1), false);
    close(c.paid(0), 2000.0 * 1.05);
    let mut c = make();
    c.step(ym(2030, 1), true);
    c.index(2032, 2.0, 1.04);
    c.step(ym(2032, 1), false);
    close(c.paid(0), 2000.0);
    c.index(2033, 3.0, 1.0);
    c.step(ym(2033, 1), false);
    close(c.paid(0), 2000.0 * 1.04);
}

/// #284/AK5: Start 01.2030, payout 01.2040, pension 2'000 in values of the start, inflation 1 %, real wages
/// 0.5 %: the first payout is 2'000 × mixed index 01.2039 ≈ 2'237.58 (01.2040 is even: no adjustment).
#[test]
fn issue_284_ak5_entered_pension_follows_the_mixed_index_until_the_payout() {
    let mut c = Calc::new(vec![person(2000.0, ym(2040, 1), Some(ym(2040, 1)))], None).with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2041, 1), 0.01);
    close(at(&out, ym(2039, 12))[0], 0.0);
    close(at(&out, ym(2040, 1))[0], 2000.0 * mix(9));
    assert!(
        (at(&out, ym(2040, 1))[0] - 2237.58).abs() < 0.005,
        "{:?}",
        at(&out, ym(2040, 1))
    );
    close(at(&out, ym(2041, 1))[0], 2000.0 * mix(11));
}

/// #284/AK6: The cap (in values of the start), the reduction of an early payout and the supplement of a deferral
/// follow the same adjustment. The reduction or supplement is fixed as an amount from the pensions during the
/// early payout or deferral (already adjusted) and then follows the later adjustments.
#[test]
fn issue_284_ak6_cap_reduction_and_supplement_follow_the_mixed_index() {
    // A early from 01.2031 (reference age 01.2033, 24 months: 13.6 % of 2'520 × mixed index 2031 = 347), B at 65
    // in 01.2035: both capped from 01.2035 to 1'890 each in values of the start
    let mut c = couple(
        person(2520.0, ym(2033, 1), Some(ym(2031, 1))),
        person(2520.0, ym(2035, 1), Some(ym(2035, 1))),
    )
    .with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2035, 1), 0.01);
    close(at(&out, ym(2031, 1))[0], 2520.0 * mix(1) - 347.0);
    close(at(&out, ym(2033, 1))[0], 2520.0 * mix(3) - 347.0);
    let a = at(&out, ym(2035, 1));
    close(a[0], 1890.0 * mix(5) - 347.0 * mix(5) / mix(3));
    close(a[1], 1890.0 * mix(5));
    // A defers by one year to 01.2032 (5.2 %) while B draws from the start: capped 1'890 × mixed index 2031,
    // supplement 100; from 01.2033 both follow the mixed index
    let mut c = couple(
        person(2520.0, ym(2031, 1), Some(ym(2032, 1))),
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
    )
    .with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2033, 1), 0.01);
    close(at(&out, ym(2030, 1))[1], 2520.0);
    close(at(&out, ym(2032, 1))[0], 1890.0 * mix(1) + 100.0);
    close(at(&out, ym(2033, 1))[0], (1890.0 * mix(1) + 100.0) * mix(3) / mix(1));
    close(at(&out, ym(2033, 1))[1], 1890.0 * mix(3));
}

/// #284/AK7: A pension without adjustment stays at the entered value, before and after the payout; the cap of a
/// couple in which nobody is indexed stays as well.
#[test]
fn issue_284_ak7_pension_not_indexed_stays_before_and_after_the_payout() {
    let nominal = |at| Person {
        indexed: false,
        ..person(2520.0, ym(2035, 1), Some(at))
    };
    let mut c = Calc::new(vec![nominal(ym(2035, 1))], None).with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2040, 1), 0.02);
    close(at(&out, ym(2035, 1))[0], 2520.0);
    close(at(&out, ym(2040, 1))[0], 2520.0);
    let mut c = couple(nominal(ym(2035, 1)), nominal(ym(2035, 1))).with_real_wage(0.005);
    let out = simulate(&mut c, ym(2030, 1), ym(2040, 1), 0.02);
    close(at(&out, ym(2040, 1)).iter().sum(), CAP);
}

/// #280/AK4: With positive inflation every year the floor changes nothing: the pension rises by the product of the
/// factors, as before.
#[test]
fn issue_280_ak4_positive_inflation_unchanged() {
    let mut c = couple(
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
        person(2520.0, ym(2030, 1), Some(ym(2030, 1))),
    );
    c.step(ym(2030, 1), true);
    let factors = [1.03, 1.0, 1.012, 1.05];
    for f in factors {
        c.adjust(f);
    }
    c.step(ym(2034, 1), false);
    close(c.total(), CAP * factors.iter().product::<f64>());
}

/// #280/AK5: A pension that is not indexed stays unchanged, in deflation and afterwards.
#[test]
fn issue_280_ak5_pension_not_indexed_stays() {
    let mut c = Calc::new(
        vec![Person {
            indexed: false,
            ..person(2500.0, ym(2030, 1), Some(ym(2030, 1)))
        }],
        None,
    );
    c.step(ym(2030, 1), true);
    c.adjust(DEFLATION);
    c.step(ym(2031, 1), false);
    close(c.paid(0), 2500.0);
    c.adjust(RECOVERY);
    c.step(ym(2032, 1), false);
    close(c.paid(0), 2500.0);
}
