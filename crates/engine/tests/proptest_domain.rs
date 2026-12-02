//! #294: Domain invariants and comparison tests on random plans. Unlike `proptest_plans.rs` (balance of the books)
//! these tests check rules of the domain:
//! - AK1: a generator of typical households: single or married, with or without home ownership, age 25–70 at the start,
//!   early, regular or deferred retirement, lump sum or pension, mode «Wohnort» with a random canton and municipality.
//! - AK2: bounds in every month (tax ≥ 0, AHV rate, pension from the conversion rate, reserve).
//! - AK3–AK5: metamorphic tests: the plan computed twice, once with a slightly changed input.
//! - AK6: the tariffs of every municipality of the tax data file rise with the amount; married couples pay no more
//!   than a single with the same income.
//!
//! Number of cases via `PROPTEST_CASES` (default 256, nightly 10'000 as in #85; 256 cases take about 2 s). A failure is shrunk and stored in
//! `tests/proptest-regressions/proptest_domain.txt`.

use engine::model::{Plan, TaxLocation};
use engine::sim::{EventKind, PropertyEventKind, SimResult, Simulator};
use engine::taxdata::{self, Resolved};
use engine::time::YearMonth;
use engine::validate::{self, Severity};
use proptest::prelude::*;
use proptest::test_runner::{FileFailurePersistence, TestCaseError};
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------------------------
// AK6: tariffs of every municipality

/// Grid of amounts: fine at the low end, coarser above.
fn grid(top: f64) -> Vec<f64> {
    let mut x = 0.0;
    let mut out = vec![];
    while x <= top {
        out.push(x);
        x += if x < 200_000.0 { 1_000.0 } else { 10_000.0 };
    }
    out
}

fn resolved(canton: &str, bfs: u32, married: bool) -> Resolved {
    let loc: TaxLocation =
        serde_json::from_value(json!({ "canton": canton, "municipality": bfs, "church": "reformed" })).unwrap();
    taxdata::builtin().resolve(&loc, married).unwrap()
}

/// #294/AK6: for every municipality the income tax rises with the taxable income and the wealth tax with the wealth;
/// married couples pay on an income no more than two singles with half of it each.
#[test]
fn issue_294_ak6_tariffs_of_every_municipality_rise() {
    let data = taxdata::builtin();
    let incomes = grid(2_000_000.0);
    let wealth: Vec<f64> = grid(2_000_000.0)
        .into_iter()
        .chain((1..=18).map(|k| 2e6 + k as f64 * 1e6))
        .collect();
    let mut errors = vec![];
    for m in &data.municipalities {
        let (bfs, canton) = (m.0, m.2.as_str());
        let single = resolved(canton, bfs, false);
        let married = resolved(canton, bfs, true);
        for (who, r) in [("ledig", &single), ("verheiratet", &married)] {
            let mut prev = 0.0;
            for &x in &incomes {
                let t = r.income_tax_on(x, x, 1.0);
                if t < 0.0 || t < prev - 0.011 {
                    errors.push(format!(
                        "{canton} {bfs} {who}: Einkommenssteuer {t:.2} bei {x} (vorher {prev:.2})"
                    ));
                    break;
                }
                prev = t;
            }
            let mut prev = 0.0;
            for &x in &wealth {
                let t = r.wealth_tax(x, 1.0);
                if t < 0.0 || t < prev - 0.011 {
                    errors.push(format!(
                        "{canton} {bfs} {who}: Vermögenssteuer {t:.2} bei {x} (vorher {prev:.2})"
                    ));
                    break;
                }
                prev = t;
            }
        }
        // Married couples pay no more than a single with the same income, in total and for canton and municipality
        // alone (`federal` = 0). The stricter comparison with two singles with half the income each does not hold:
        // the federal tax has a tariff of its own for married couples (no splitting), and most cantons split only
        // partly (divisor below 2) or have a tariff of their own (example ZH: 17'000 married 127.51, 2 × 8'500 single
        // 121.86). That is the law, not an error of the engine; see the comment in #294.
        for &x in &incomes {
            // #339: in Ticino married couples pay more than singles from about 630'000; that is the law (LT Art. 35):
            // the official calculator of the canton (https://www4.ti.ch/index.php?id=124428, «Calcolatori d'imposta
            // persone fisiche», tax year 2026, Lugano, retrieved 29.11.2026) computes the same. Regression test:
            // tax_cantonal_calculators::issue_293_ticino_high_incomes_as_the_calculator
            if canton == "TI" && x > 600_000.0 {
                continue;
            }
            for (part, federal) in [("total", x), ("Kanton", 0.0)] {
                let (t2, t1) = (
                    married.income_tax_on(x, federal, 1.0),
                    single.income_tax_on(x, federal, 1.0),
                );
                // At high incomes both tariffs reach the same top rate; the curves of the tax data differ there by
                // less than 0.01 % (AR, SG, GL, SO), hence the relative tolerance.
                if t2 > t1 * 1.0001 + 0.01 {
                    errors.push(format!(
                        "{canton} {bfs} {part}: verheiratet {t2:.2} > ledig {t1:.2} bei {x}"
                    ));
                    break;
                }
            }
        }
    }
    assert!(errors.is_empty(), "{} Befunde:\n{}", errors.len(), errors.join("\n"));
}

// ---------------------------------------------------------------------------------------------------------------
// AK1: generator of typical households

/// Retirement: early (58–64), regular (65) or deferred (66–70).
#[derive(Clone, Copy, Debug)]
enum Retirement {
    Early(i32),
    Regular,
    Deferred(i32),
}

impl Retirement {
    fn age(self) -> i32 {
        match self {
            Retirement::Early(a) | Retirement::Deferred(a) => a,
            Retirement::Regular => 65,
        }
    }
}

#[derive(Clone, Debug)]
struct Household {
    married: bool,
    /// Owned home (price, mortgage as share of the price), otherwise rent.
    home: Option<(f64, f64)>,
    start_age: i32,
    retirement: Retirement,
    /// Share of the pension fund capital drawn as a lump sum: 0 (pension), 1 (capital) or in between.
    lumpsum: f64,
    /// Index into the municipalities of the built-in tax data file.
    municipality: usize,
    strategy: &'static str,
    income: f64,
    partner_income: f64,
    spending: f64,
    wealth: f64,
    stock_share: f64,
    pk: f64,
    ahv: f64,
    stock_return: f64,
    bond_return: f64,
    inflation: f64,
}

const STRATEGIES: [&str; 6] = [
    "standard",
    "three_buckets",
    "guardrails",
    "fixed_rate",
    "vpw",
    "endowment",
];

fn retirement() -> impl Strategy<Value = Retirement> {
    prop_oneof![
        (58..65i32).prop_map(Retirement::Early),
        Just(Retirement::Regular),
        (66..71i32).prop_map(Retirement::Deferred)
    ]
}

fn household() -> impl Strategy<Value = Household> {
    let who = (
        any::<bool>(),
        prop::option::of((400_000.0..1_500_000.0f64, 0.0..0.65f64)),
        25..71i32,
        retirement(),
        prop_oneof![Just(0.0), Just(1.0), 0.0..=1.0f64],
        0..taxdata::builtin().municipalities.len(),
        prop::sample::select(&STRATEGIES[..]),
    );
    let money = (
        2_000.0..15_000.0f64,
        0.0..8_000.0f64,
        3_000.0..12_000.0f64,
        0.0..3_000_000.0f64,
        0.0..=1.0f64,
        0.0..1_500_000.0f64,
        1_200.0..2_520.0f64,
    );
    let returns = (-0.02..0.08f64, 0.0..0.03f64, prop_oneof![Just(0.0), 0.0..0.03f64]);
    (who, money, returns).prop_map(|(w, m, r)| Household {
        married: w.0,
        home: w.1,
        start_age: w.2,
        retirement: w.3,
        lumpsum: w.4,
        municipality: w.5,
        strategy: w.6,
        income: m.0,
        partner_income: m.1,
        spending: m.2,
        wealth: m.3,
        stock_share: m.4,
        pk: m.5,
        ahv: m.6,
        stock_return: r.0,
        bond_return: r.1,
        inflation: r.2,
    })
}

const START: i32 = 2026;

fn birth(h: &Household) -> YearMonth {
    YearMonth::new(START - h.start_age, 6)
}

/// AHV payout: at the age of retirement within 63–70 (early payout at most 2 years), not before the start.
fn ahv_age(h: &Household) -> i32 {
    h.retirement.age().clamp(63, 70).max(h.start_age)
}

/// Plan of the household: fixed returns, mode «Wohnort» with the municipality of the tax data file.
/// Fixed interest rate of the generated mortgages.
const MORTGAGE_RATE: f64 = 0.015;

fn plan(h: &Household) -> Value {
    let b = birth(h);
    let retire = (b.year() + h.retirement.age()).max(START);
    let m = &taxdata::builtin().municipalities[h.municipality];
    let mut v = crate::any_age(json!({
        "project": { "name": "Haushalt", "currency": "CHF" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": format!("{}-06", b.year()) } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": format!("{START}-01") },
            { "id": "retire", "name": "Pensionierung", "kind": "date", "date": format!("{retire}-07") },
            { "id": "ahv", "name": "AHV", "kind": "age", "person": "A", "years": ahv_age(h) },
            { "id": "end", "name": "Ende", "kind": "age", "person": "A", "years": 90.max(h.start_age + 5) }
        ],
        "pension": {
            "pk": { "capital": h.pk, "at": "retire", "lumpsum": h.lumpsum, "conversion": 0.05, "interest": 0.01 },
            "ahv": { "monthly": h.ahv, "at": "ahv", "indexed": true }
        },
        "flows": {
            "income": { "mode": "timed", "rows": [ { "from": "start", "value": h.income }, { "from": "retire", "value": 0 } ] },
            "spending": h.spending
        },
        "wealth": { "stocks": h.wealth * h.stock_share, "bonds": h.wealth * (1.0 - h.stock_share) * 0.7,
                    "cash": h.wealth * (1.0 - h.stock_share) * 0.3, "stockShare": h.stock_share, "reserveMonths": 6 },
        "returns": { "source": "fixed",
            "fixed": { "stocks": h.stock_return, "bonds": h.bond_return, "inflation": h.inflation, "saron": 0.01 } },
        "withdrawal": {
            "strategy": h.strategy,
            "buckets": { "cashYears": 2, "bondYears": 6, "refillThreshold": 0, "spending": "planned" },
            "fixedRate": { "rate": 0.04 },
            "guardrails": { "initialRate": 0.05, "upper": 0.2, "lower": 0.2, "adjust": 0.1 },
            "vpw": { "horizonAge": 100, "realReturn": 0.02 },
            "endowment": { "rate": 0.04, "smoothing": 0.3 }
        },
        "taxes": { "income": [], "wealth": [], "capital": [], "mode": "location",
                   "location": { "canton": m.2, "municipality": m.0, "church": "none" } },
        "realestate": { "emergencyMonths": 6, "properties": [] }
    }));
    if h.married {
        v["household"]["persons"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "id": "B", "name": "B", "birth": format!("{}-03", b.year() + 2) }));
        v["household"]["married"] = json!(true);
        v["partner"] = json!({ "income": h.partner_income,
            "pk": { "capital": h.pk / 2.0, "at": "retire", "lumpsum": h.lumpsum, "conversion": 0.05 },
            "ahv": { "monthly": h.ahv * 0.8, "at": "ahv", "indexed": true } });
    }
    let home = match h.home {
        None => json!({ "id": "p0", "name": "Miete", "status": "rent", "from": "start", "rent": 1_800 }),
        Some((price, loan)) => {
            let mut o = json!({ "id": "p0", "name": "Haus", "status": "owned", "price": price, "worth": price * 1.1,
                "fixCosts": 400, "inflation": true, "sell": "never" });
            if loan > 0.0 {
                o["mortgage"] = json!({ "tranches": [ { "name": "T", "amount": price * loan, "start": "2020-01",
                    "after": "renew", "periods": [ { "type": "fixed", "term": 10, "rate": MORTGAGE_RATE } ] } ] });
            }
            o
        }
    };
    v["realestate"]["properties"] = json!([home]);
    v
}

/// The single path with fixed returns; `None` if the input validation reports an error.
fn run_valid(v: &Value) -> Option<(Simulator, SimResult)> {
    let p: Plan = serde_json::from_value(v.clone()).expect("generated plan readable");
    if validate::validate(&p).iter().any(|i| i.severity == Severity::Error) {
        return None;
    }
    let sim = Simulator::new(&p).expect("without validation errors the simulator starts");
    let path = engine::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let res = sim.run(&path, true);
    Some((sim, res))
}

fn run_or_reject(v: &Value) -> Result<(Simulator, SimResult), TestCaseError> {
    run_valid(v).ok_or_else(|| TestCaseError::reject("Prüffehler"))
}

// ---------------------------------------------------------------------------------------------------------------
// AK2: bounds in every month

fn check_bounds(h: &Household) -> Result<(), TestCaseError> {
    let (_, res) = run_or_reject(&plan(h))?;
    for r in &res.records {
        for (name, x) in [
            ("Steuer", r.taxes),
            ("Einkommenssteuer", r.tax_income),
            ("Vermögenssteuer", r.tax_wealth),
            ("Kapitalsteuer", r.tax_capital),
            ("Grundstückgewinnsteuer", r.tax_gain),
        ] {
            prop_assert!(x >= 0.0, "{} {} im {}", name, x, r.month);
        }
    }
    // AHV: rate of the early payout or deferral within −13.6 % … +31.5 %
    let at = birth(h).plus(12 * ahv_age(h) + 1);
    let rate = engine::ahv::rate(engine::ahv::offset(birth(h), at));
    prop_assert!((-0.136..=0.315).contains(&rate), "AHV-Satz {}", rate);
    // Paid pension: a single without indexing (the mixed index follows the real wages also with inflation 0), first
    // payout month outside December (13th pension)
    if !h.married {
        let mut v = plan(h);
        v["pension"]["ahv"]["indexed"] = json!(false);
        let (_, nominal) = run_or_reject(&v)?;
        if let Some(first) = nominal.records.iter().find(|r| r.ahv > 0.0 && r.month.month() != 12) {
            let factor = first.ahv / h.ahv - 1.0;
            prop_assert!(
                (-0.136 - 1e-3..=0.315 + 1e-3).contains(&factor),
                "AHV im {}: {} statt {} ({:+.3})",
                first.month,
                first.ahv,
                h.ahv,
                factor
            );
        }
    }
    // Pension fund: pension = converted capital × conversion rate (both persons 5 %)
    let annuity: f64 = res.records.iter().map(|r| r.ledger.annuity).sum();
    let expected = annuity * 0.05 / 12.0;
    prop_assert!(
        (res.summary.pension_fund_monthly - expected).abs() < 0.01 + 1e-9 * expected,
        "PK-Rente {} statt {}",
        res.summary.pension_fund_monthly,
        expected
    );
    if let Some(last) = res.records.last() {
        prop_assert!(
            (last.pk_pension - expected).abs() < 0.01 + 1e-9 * expected,
            "PK-Rente im letzten Monat {} statt {}",
            last.pk_pension,
            expected
        );
    }
    // Reserve: liquid wealth below zero ⇒ emergency sale in the following month, warning «aufgebraucht» or the
    // warning «liquid wealth negative» (#340). #366/AK2: the warning is required only if no emergency sale follows.
    if let Some(r) = res.records.iter().find(|r| r.liquid < -0.005) {
        let sale_follows = sale_follows(&res, r.month);
        let warned = warned_by(&res, r.month);
        prop_assert!(
            sale_follows || res.summary.depleted.is_some() || warned,
            "liquides Vermögen {} im {} ohne Notverkauf und ohne Warnung",
            r.liquid,
            r.month
        );
    }
    Ok(())
}

/// #366: an emergency sale triggered in month `m` is carried out in the following month; in the last month of the
/// run nothing follows any more.
fn sale_follows(r: &SimResult, m: YearMonth) -> bool {
    r.records.last().is_some_and(|l| l.month == m)
        || r.property_events
            .iter()
            .any(|e| e.kind == PropertyEventKind::EmergencySale && e.month == m.plus(1))
}

/// #340: the warning «liquid wealth negative» was given up to month `m`.
fn warned_by(r: &SimResult, m: YearMonth) -> bool {
    r.events
        .iter()
        .any(|e| e.kind == EventKind::LiquidNegative && e.month <= m)
}

// ---------------------------------------------------------------------------------------------------------------
// AK3–AK5: comparisons of two plans

/// Strategy whose spending does not depend on the wealth: «Standard» (planned spending). With every strategy with a
/// withdrawal rate the spending follows the wealth: guardrails, VPW and endowment year by year, the fixed rate on the
/// wealth at retirement (more income ⇒ more wealth at retirement ⇒ higher withdrawals for the rest of life; with a
/// negative stock return this can end in less wealth). That is the strategy, not an error.
fn comparable(h: &Household) -> Household {
    Household {
        strategy: "standard",
        ..h.clone()
    }
}

fn end_real(r: &SimResult) -> f64 {
    r.summary.end_total_real
}

/// Months of the emergency sales of a run.
fn emergency_sales(r: &SimResult) -> Vec<YearMonth> {
    r.property_events
        .iter()
        .filter(|e| e.kind == PropertyEventKind::EmergencySale)
        .map(|e| e.month)
        .collect()
}

/// Sum of the repayments a run had to make at mortgage renewals because of the affordability check.
fn forced_repayment(r: &SimResult) -> f64 {
    r.renewals.iter().map(|x| x.lump_sum).sum()
}

/// The mortgage costs more than the lower fixed return of stocks and bonds yields (see `not_less`).
fn debt_costs_more(h: &Household) -> bool {
    h.home.is_some_and(|(_, loan)| loan > 0.0) && MORTGAGE_RATE > h.stock_return.min(h.bond_return)
}

/// Compares the end wealth of two runs: `more` should not be less than `less` (within rounding).
///
/// Exception: an emergency sale in another month. The sale turns the home into liquid wealth with other returns; an
/// earlier sale can end in more wealth (example: inflation 0, the value of the home does not rise, bonds yield
/// 2.9 %: with 10 % more spending the sale comes in 2038 instead of 2043 and the end wealth is 1.62 instead of 1.50
/// million). That is the consequence of the rule of the emergency sale, not an error.
///
/// Exception (#352): less forced repayment at a mortgage renewal while the mortgage costs more than the portfolio
/// yields. The bank's affordability check sets the repayment from the income (and with #266 from the wealth): with
/// more income less of the mortgage has to be repaid. The household keeps the debt and the money stays invested; if
/// the mortgage rate is above the lower fixed return (stocks, bonds), the kept debt costs more than the money earns
/// (example: 10 % more income, repayment 2030 smaller by 40'152, mortgage 1.5 %, stocks −1.87 %, bonds 0 %: end
/// wealth 3'897 or 0.13 % lower). The model does not repay voluntarily; that is the plan, not an error.
/// `debt_costs_more` states whether the mortgage rate is above the lower return of the household. Only the comparison
/// «more income» passes it (#353): the repayment depends on the income there. «More spending» and «higher returns»
/// pass `false`, so the exception cannot hide real errors there (see the fixed examples of #353).
///
/// Assumption: the simulation does not decide whether paying off debt is better than keeping wealth. The exception
/// rests on this and has to be reassessed if that changes.
fn not_less(more: &SimResult, less: &SimResult, debt_costs_more: bool, what: &str) -> Result<(), TestCaseError> {
    if emergency_sales(more) != emergency_sales(less) {
        return Ok(());
    }
    if debt_costs_more && forced_repayment(more) < forced_repayment(less) - 0.5 {
        return Ok(());
    }
    let (a, b) = (end_real(more), end_real(less));
    prop_assert!(a >= b - 1.0 - 1e-6 * a.abs().max(b.abs()), "{}: {} < {}", what, a, b);
    Ok(())
}

/// AK3: 10 % more income ⇒ not less end wealth; 10 % more spending ⇒ not more end wealth. The exception of a smaller
/// forced repayment applies only to «more income» (#353/AK1).
fn check_income_spending(h: &Household) -> Result<(), TestCaseError> {
    let h = comparable(h);
    let (_, base) = run_or_reject(&plan(&h))?;
    let (_, richer) = run_or_reject(&plan(&Household {
        income: h.income * 1.1,
        ..h.clone()
    }))?;
    not_less(&richer, &base, debt_costs_more(&h), "mehr Einkommen")?;
    let (_, spender) = run_or_reject(&plan(&Household {
        spending: h.spending * 1.1,
        ..h.clone()
    }))?;
    not_less(&base, &spender, false, "mehr Ausgaben")
}

/// AK4: higher fixed returns of stocks and bonds ⇒ not less end wealth.
fn check_returns(h: &Household) -> Result<(), TestCaseError> {
    let h = comparable(h);
    let (_, base) = run_or_reject(&plan(&h))?;
    let (_, better) = run_or_reject(&plan(&Household {
        stock_return: h.stock_return + 0.01,
        bond_return: h.bond_return + 0.005,
        ..h.clone()
    }))?;
    not_less(&better, &base, false, "höhere Rendite")
}

/// AK5: with inflation 0 real and nominal values are the same.
fn check_no_inflation(h: &Household) -> Result<(), TestCaseError> {
    let (_, res) = run_or_reject(&plan(&Household {
        inflation: 0.0,
        ..h.clone()
    }))?;
    prop_assert_eq!(res.summary.end_total_real.to_bits(), res.summary.end_total.to_bits());
    for r in &res.records {
        prop_assert!(
            (r.price_index - 1.0).abs() < 1e-12,
            "Preisindex {} im {}",
            r.price_index,
            r.month
        );
    }
    Ok(())
}

const REGRESSIONS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/proptest-regressions/proptest_domain.txt"
);

/// AK1: a failure names the shrunk plan as JSON, so it can be opened in the app.
fn with_plan(r: Result<(), TestCaseError>, h: &Household) -> Result<(), TestCaseError> {
    r.map_err(|e| match e {
        TestCaseError::Fail(why) => TestCaseError::fail(format!(
            "{why}\nPlan: {}",
            serde_json::to_string(&plan(h)).unwrap_or_default()
        )),
        other => other,
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(REGRESSIONS))),
        ..ProptestConfig::default()
    })]

    /// #294/AK1, AK2: typical households in mode «Wohnort»: bounds in every month.
    // slow: random plans, PROPTEST_CASES cases
    #[test]
    fn issue_294_ak2_bounds_of_typical_households(h in household()) {
        with_plan(check_bounds(&h), &h)?;
    }

    /// #294/AK3: more income, more spending.
    // slow: random plans, PROPTEST_CASES cases
    #[test]
    fn issue_294_ak3_more_income_more_wealth(h in household()) {
        with_plan(check_income_spending(&h), &h)?;
    }

    /// #294/AK4: higher returns.
    // slow: random plans, PROPTEST_CASES cases
    #[test]
    fn issue_294_ak4_higher_returns_more_wealth(h in household()) {
        with_plan(check_returns(&h), &h)?;
    }

    /// #294/AK5: inflation 0.
    // slow: random plans, PROPTEST_CASES cases
    #[test]
    fn issue_294_ak5_no_inflation_real_equals_nominal(h in household()) {
        with_plan(check_no_inflation(&h), &h)?;
    }
}

/// #340: single, 56, home 400'000 without a mortgage, no free wealth, income above the spending, retirement at 58
/// with a lump sum; a tax payment makes the liquid wealth negative in 05.2028.
fn household_340() -> Household {
    Household {
        married: false,
        home: Some((400_000.0, 0.0)),
        start_age: 56,
        retirement: Retirement::Early(58),
        lumpsum: 1.0,
        municipality: 221,
        strategy: "guardrails",
        income: 8043.812354357667,
        partner_income: 0.0,
        spending: 6399.199733060468,
        wealth: 0.0,
        stock_share: 0.0,
        pk: 1377932.8106267268,
        ahv: 1200.0,
        stock_return: 0.0,
        bond_return: 0.0,
        inflation: 0.0,
    }
}

/// #340/AK2: found by #294/AK2: single, 56, home 400'000 without a mortgage, no free wealth, income above the spending,
/// retirement at 58 with a lump sum. A tax payment made the liquid wealth negative (−4'933 in 05.2028) without an
/// emergency sale and without a warning; now an event warns in the first negative month.
#[test]
fn issue_340_ak2_negative_liquid_wealth_with_home_is_warned() {
    let h = household_340();
    let (_, res) = run_valid(&plan(&h)).expect("Plan ohne Prüffehler");
    let first = res
        .records
        .iter()
        .find(|r| r.liquid < -0.005)
        .expect("liquides Vermögen wird negativ");
    assert_eq!(res.summary.emergency_sales, 0);
    assert!(res.summary.depleted.is_none());
    let warnings: Vec<_> = res
        .events
        .iter()
        .filter(|e| e.kind == EventKind::LiquidNegative)
        .collect();
    assert_eq!(warnings.len(), 1, "genau eine Warnung je Lauf");
    assert_eq!(warnings[0].month, first.month);
    assert!(res.summary.min_liquid < 0.0, "die Kennzahl hat den negativen Wert");
}

/// #366/AK1: the case of #340 with «Standard» and only one month of emergency reserve: the tax payment makes the
/// liquid wealth negative and triggers the emergency sale (in the following month). The warning «kein Notverkauf» does
/// not appear in that month.
#[test]
fn issue_366_ak1_no_warning_when_emergency_sale_is_triggered() {
    let h = Household {
        strategy: "standard",
        ..household_340()
    };
    let mut v = plan(&h);
    v["realestate"]["emergencyMonths"] = json!(1);
    let (_, res) = run_valid(&v).expect("Plan ohne Prüffehler");
    let first = res
        .records
        .iter()
        .find(|r| r.liquid < -0.005)
        .expect("liquides Vermögen wird negativ");
    assert!(
        res.summary.depleted.is_none_or(|d| d > first.month.plus(1)),
        "nicht aufgebraucht"
    );
    assert_eq!(
        emergency_sales(&res),
        vec![first.month.plus(1)],
        "Notverkauf im Folgemonat"
    );
    assert!(
        !warned_by(&res, first.month),
        "keine Warnung im Monat des ausgelösten Notverkaufs"
    );
    assert!(sale_follows(&res, first.month));
}

/// #352/AK3: found by #294/AK3: couple, 40, early retirement at 58, home 1.38 million with a fixed mortgage of 60.7 %
/// at 1.5 %, stocks −1.87 %, bonds 0 %. At the renewal in 2030 both runs are not affordable and repay a part of the
/// mortgage; with 10 % more income the repayment is 40'152 smaller. The kept debt at 1.5 % costs more than the invested
/// money yields, the end wealth is 0.13 % lower. `not_less` accepts this as the consequence of the affordability
/// check (see there).
#[test]
fn issue_352_ak3_more_income_less_forced_repayment() {
    let h = household_352();
    let (_, base) = run_valid(&plan(&h)).expect("Plan ohne Prüffehler");
    let (_, richer) = run_valid(&plan(&Household {
        income: h.income * 1.1,
        ..h.clone()
    }))
    .expect("Plan ohne Prüffehler");
    // The case as found: no emergency sale, less end wealth with more income.
    assert!(emergency_sales(&base).is_empty() && emergency_sales(&richer).is_empty());
    assert!(end_real(&richer) < end_real(&base));
    // Cause: the repayment at the renewal 01.2030 is smaller by 502/month × 12 × ⅓ / 5 % ≈ 40'152.
    assert_eq!(base.renewals.len(), richer.renewals.len());
    let r0 = &base.renewals[0];
    assert_eq!(r0.month, YearMonth::new(2030, 1));
    assert!(r0.lump_sum > 0.0, "Pflicht-Amortisation bei der Erneuerung");
    let less = forced_repayment(&base) - forced_repayment(&richer);
    assert!((less - 40_152.0).abs() < 1.0, "Amortisation kleiner um {less}");
    // #352/AK2: the exception applies only because the mortgage costs more than the portfolio yields.
    assert!(debt_costs_more(&h));
    assert!(not_less(&richer, &base, true, "mehr Einkommen").is_ok());
    assert!(not_less(&richer, &base, false, "mehr Einkommen").is_err());
    // Without the forced repayment (no mortgage) more income gives more end wealth again.
    let h0 = Household {
        home: Some((1379515.1934583192, 0.0)),
        ..h.clone()
    };
    assert!(!debt_costs_more(&h0));
    let (_, b0) = run_valid(&plan(&h0)).expect("Plan ohne Prüffehler");
    let (_, r0) = run_valid(&plan(&Household {
        income: h0.income * 1.1,
        ..h0.clone()
    }))
    .expect("Plan ohne Prüffehler");
    assert!(not_less(&r0, &b0, false, "mehr Einkommen").is_ok());
}

/// The household of #352/AK3: the mortgage at 1.5 % costs more than stocks (−1.87 %) and bonds (0 %) yield, with a
/// forced repayment at the renewal in 2030.
fn household_352() -> Household {
    Household {
        married: true,
        home: Some((1379515.1934583192, 0.6067859198217415)),
        start_age: 40,
        retirement: Retirement::Early(58),
        lumpsum: 0.0,
        municipality: 631,
        strategy: "standard",
        income: 5019.011603944237,
        partner_income: 2959.7036478713508,
        spending: 3000.0,
        wealth: 1796782.3367149907,
        stock_share: 0.8916961757435842,
        pk: 872412.452998037,
        ahv: 1200.0,
        stock_return: -0.01874819624709952,
        bond_return: 0.0,
        inflation: 0.0,
    }
}

/// #353/AK3: «more spending» with a mortgage above the lower return holds without the exception of #352.
#[test]
fn issue_353_ak3_more_spending_without_exception() {
    let h = household_352();
    assert!(debt_costs_more(&h));
    let (_, base) = run_valid(&plan(&h)).expect("Plan ohne Prüffehler");
    assert!(forced_repayment(&base) > 0.0, "Pflicht-Amortisation bei der Erneuerung");
    let (_, spender) = run_valid(&plan(&Household {
        spending: h.spending * 1.1,
        ..h.clone()
    }))
    .expect("Plan ohne Prüffehler");
    assert!(emergency_sales(&base) == emergency_sales(&spender));
    assert!(not_less(&base, &spender, false, "mehr Ausgaben").is_ok());
    assert!(end_real(&spender) < end_real(&base));
}

/// #353/AK3: «higher returns» with a mortgage above the lower return (also after the increase) holds without the
/// exception of #352.
#[test]
fn issue_353_ak3_higher_returns_without_exception() {
    let h = household_352();
    let better_h = Household {
        stock_return: h.stock_return + 0.01,
        bond_return: h.bond_return + 0.005,
        ..h.clone()
    };
    assert!(debt_costs_more(&h) && debt_costs_more(&better_h));
    let (_, base) = run_valid(&plan(&h)).expect("Plan ohne Prüffehler");
    let (_, better) = run_valid(&plan(&better_h)).expect("Plan ohne Prüffehler");
    assert!(forced_repayment(&base) > 0.0, "Pflicht-Amortisation bei der Erneuerung");
    assert!(emergency_sales(&base) == emergency_sales(&better));
    assert!(not_less(&better, &base, false, "höhere Rendite").is_ok());
    assert!(end_real(&better) > end_real(&base));
}
