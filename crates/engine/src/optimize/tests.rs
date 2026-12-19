use super::*;
use crate::sim::SimResult;

/// #221: The defaults of the user interface (all strategies except 3 buckets with guardrails, both property
/// settings) stay well below the limit; absurd numbers saturate instead of overflowing.
#[test]
fn issue_221_ak1_default_request_stays_below_the_run_limit() {
    let ui: Vec<OptStrategy> = all_strategies()
        .into_iter()
        .filter(|s| strategy_key(*s) != "three_buckets_guardrails")
        .collect();
    let total = progress_total(&Request::default(), &ui, 2).unwrap();
    assert!(total > 1_000_000 && total < MAX_RUNS / 4, "{total}");
    let absurd = Request {
        samples: usize::MAX,
        paths: usize::MAX,
        ..Request::default()
    };
    assert_eq!(progress_total(&absurd, &ui, 2).unwrap(), u64::MAX);
}

/// #221: A strategy listed twice is optimized once (otherwise a long list would multiply the computation).
#[test]
fn issue_221_ak1_strategies_are_listed_once() {
    let req = Request {
        strategies: vec!["vpw".into(), "fixed_rate".into(), "vpw".into(), " vpw ".into()],
        ..Request::default()
    };
    let keys: Vec<&str> = req.strategy_list().unwrap().into_iter().map(strategy_key).collect();
    assert_eq!(keys, ["vpw", "fixed_rate"]);
}

#[test]
fn stock_share_keeps_earlier_rows() {
    let mut s = json!({"mode": "timed", "rows": [
            {"from": "2026-03", "value": 0.3}, {"from": "2028-02", "value": 0.8}, {"from": "2030-01", "value": 0.5}]});
    let dates = |_: &str| None;
    set_from_retirement(&mut s, "2028-02", 0.6, &dates);
    assert_eq!(s["rows"].as_array().unwrap().len(), 2);
    assert_eq!(last_value(&s), Some(0.6));
    let mut n = json!(0.4);
    set_from_retirement(&mut n, "2030-01", 0.7, &dates);
    assert_eq!(n["rows"][0]["from"], "start");
    assert_eq!(last_value(&n), Some(0.7));
}

#[test]
fn quantiles_and_fitness() {
    let v = [1.0, 2.0, 3.0, 4.0, 5.0];
    assert_eq!(v[crate::measure::quantile_index(v.len(), 0.5).unwrap()], 3.0);
    let o = Objective::default();
    let ok = Metrics {
        runs: 1,
        ruin: 0.01,
        median: 100.0,
        p10: 80.0,
        volatility: 0.0,
        draw_rate: 0.0,
        emergency_share: 0.0,
        planned: 0.0,
        end_total: [0.0; 5],
        floor_share: None,
    };
    let bad = Metrics { ruin: 0.2, ..ok };
    assert!(ok.fitness(&o) > bad.fitness(&o));
    assert!(!bad.feasible(&o));
    assert!((ok.score(&o) - 90.0).abs() < 1e-9);
}

// ---- #40 ----

/// Made-up plan without taxes, inflation and returns: start 2026-11, retirement 2031-11, end 2061-11,
/// spending 1000 per month, wealth as cash only.
fn calm(cash: f64) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../../assets/new.vplan")).unwrap();
    // Pension fund payout also after 65 (the test moves it); #51 checks the limits elsewhere.
    v["limits"] = json!({"pkMax": 130, "ahvMax": 130});
    v["returns"]["fixed"] = json!({"stocks": 0, "bonds": 0, "inflation": 0, "saron": 0});
    // #284: without real wage growth the AHV stays nominal without inflation
    v["returns"]["realWageGrowth"] = json!(0.0);
    v["taxes"] = json!({"multiplier": 1, "income": [[0, 0]], "wealth": [[0, 0]], "capital": [[0, 0]]});
    v["flows"]["spending"] = json!(1000);
    v["wealth"] = json!({"stocks": 0, "bonds": 0, "cash": cash, "stockShare": 0, "reserveMonths": 0});
    v
}

/// #214: Values of one recorded path, from the building blocks of [`evaluate_metrics`].
struct PathStats {
    ruined: bool,
    annual: Vec<f64>,
    vol: f64,
    draw_rate: f64,
    emergency: bool,
    planned: Vec<f64>,
    floor_share: f64,
}

fn path_stats(sim: &Simulator, res: &SimResult, retire: YearMonth, o: &Objective) -> PathStats {
    assert_eq!(sim.retire_at(), Some(retire));
    let v = crate::measure::Measurement::without_plan(sim, evaluate_metrics(o)).replay(res);
    PathStats {
        ruined: v[0][0] > 0.0,
        annual: v[1].clone(),
        vol: v[3][0],
        draw_rate: v[4][0],
        emergency: v[5][0] > 0.0,
        planned: v[6].clone(),
        floor_share: v[12][0],
    }
}

fn run_calm(cash: f64) -> (Simulator, SimResult) {
    let plan = parse_plan(&calm(cash)).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let res = sim.run(&path, true);
    (sim, res)
}

fn metrics() -> Metrics {
    Metrics {
        runs: 1,
        ruin: 0.02,
        median: 100.0,
        p10: 80.0,
        volatility: 0.1,
        draw_rate: 0.0,
        emergency_share: 0.1,
        planned: 120.0,
        end_total: [0.0; 5],
        floor_share: None,
    }
}

#[test]
fn score_violation_and_fitness() {
    let m = metrics();
    let o = Objective {
        weight_median: 0.7,
        vol_weight: 2.0,
        ..Default::default()
    };
    // (0.7 × 100 + 0.3 × 80) × (1 − 2 × 0.1) = 94 × 0.8
    assert!((m.score(&o) - 75.2).abs() < 1e-9);
    assert!((m.fitness(&o) - 75.2 * (1.0 - 0.05 * 0.02)).abs() < 1e-9);
    let keep = Objective {
        goal: Goal::KeepProperty,
        min_consumption: 0.9,
        ..Default::default()
    };
    assert_eq!(m.score(&keep), -(0.1 * 1e6 + 0.02));
    let enough = Metrics { planned: 100.0, ..m };
    assert_eq!(enough.fitness(&keep), enough.score(&keep));
    // Median 100 of planned 120 ⇒ 0.9 − 0.8333 missing
    assert!((m.violation(&keep) - (0.9 - 100.0 / 120.0)).abs() < 1e-12);
    // Ruin 0.08 at limit 0.05, fluctuation 0.15 at limit 0.1
    let bad = Metrics {
        ruin: 0.08,
        volatility: 0.15,
        ..m
    };
    let o = Objective {
        max_ruin: 0.05,
        max_vol: Some(0.1),
        ..Default::default()
    };
    assert!((bad.violation(&o) - 0.08).abs() < 1e-12);
    assert!((bad.fitness(&o) - -1e9 * 1.08).abs() < 1e-3);
    // A violation of exactly 1e-12 still counts as met.
    let tiny = Metrics {
        ruin: 1e-12,
        volatility: 0.0,
        ..m
    };
    let o = Objective {
        max_ruin: 0.0,
        ..Default::default()
    };
    assert!(tiny.feasible(&o) && tiny.fitness(&o) > 0.0);
}

#[test]
fn names_and_param_display() {
    let names: Vec<_> = all_strategies().into_iter().map(strategy_name).collect();
    assert_eq!(
        names,
        [
            "Standard",
            "3 buckets",
            "3 buckets + guardrails",
            "Guardrails",
            "Fixed rate",
            "VPW",
            "Endowment"
        ]
    );
    let defs = param_defs(OptStrategy::Standard);
    assert_eq!(defs[0].shown(), "Stock allocation");
    assert_eq!(defs[1].shown(), "Cash reserve (months)");
    assert_eq!(defs[1].shown().code(), "opt_param_with_unit");
}

#[test]
fn ranges_are_checked() {
    let r = |lo: f64, hi: f64| -> Ranges {
        [(
            "fixed_rate".to_string(),
            [(
                "rate".to_string(),
                crate::model::ParamRange {
                    fixed: None,
                    lo: Some(lo),
                    hi: Some(hi),
                },
            )]
            .into(),
        )]
        .into()
    };
    let (varied, _) = split_defs(OptStrategy::FixedRate, &r(0.04, 0.04)).unwrap();
    assert_eq!((varied[0].lo, varied[0].hi), (0.04, 0.04));
    assert!(split_defs(OptStrategy::FixedRate, &r(0.05, 0.04)).is_err());
    assert!(split_defs(OptStrategy::FixedRate, &r(0.04, f64::INFINITY)).is_err());
    assert!(split_defs(OptStrategy::FixedRate, &r(f64::NAN, 0.04)).is_err());
}

#[test]
#[allow(clippy::too_many_lines, reason = "test scenario: one flow with its data and checks")]
fn retirement_rows_and_current_values() {
    // Date entries before retirement and other references remain; «retire» and later dates are dropped.
    let mut s = json!({"mode": "timed", "rows": [
            {"from": "start", "value": 0.1}, {"from": "end", "value": 0.15}, {"from": "pension", "value": 0.2},
            {"from": "2026-03", "value": 0.3}, {"from": "retire", "value": 0.4}, {"from": "2030-01", "value": 0.5}]});
    set_from_retirement(&mut s, "2028-02", 0.6, &|_| None);
    let from: Vec<_> = s["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["from"].as_str().unwrap())
        .collect();
    assert_eq!(from, ["start", "end", "pension", "2026-03", "2028-02"]);

    let plan = json!({
        "wealth": {"stockShare": 0.45, "reserveMonths": {"mode": "timed", "rows": [{"from": "start", "value": 7}]}},
        "withdrawal": {"fixedRate": {"rate": 0.031}, "floor": 0.6, "ceiling": 1.3,
            "guardrails": {"initialRate": 0.041, "upper": 0.21, "lower": 0.22, "adjust": 0.11},
            "buckets": {"cashYears": 2.5, "bondYears": 5.5, "refillThreshold": 0.03},
            "vpw": {"horizonAge": 98, "realReturn": 0.015}, "endowment": {"rate": 0.035, "smoothing": 0.4}}
    });
    let expected = [
        ("stockShare", 0.45),
        ("reserveMonths", 7.0),
        ("rate", 0.031),
        ("floor", 0.6),
        ("ceiling", 1.3),
        ("initialRate", 0.041),
        ("upper", 0.21),
        ("lower", 0.22),
        ("adjust", 0.11),
        ("cashYears", 2.5),
        ("bondYears", 5.5),
        ("refillThreshold", 0.03),
        ("horizonAge", 98.0),
        ("realReturn", 0.015),
        ("eRate", 0.035),
        ("smoothing", 0.4),
    ];
    for (k, x) in expected {
        assert_eq!(current(&plan, k), Some(x), "{k}");
    }
    assert_eq!(current(&plan, "unbekannt"), None);

    use crate::model::{Buckets, Endowment, FixedRate, Guardrails, Vpw};
    let (b, g, v, e) = (
        Buckets::default(),
        Guardrails::default(),
        Vpw::default(),
        Endowment::default(),
    );
    let defaults = [
        ("cashYears", b.cash_years),
        ("bondYears", b.bond_years),
        ("refillThreshold", b.refill_threshold),
        ("initialRate", g.initial_rate),
        ("upper", g.upper),
        ("lower", g.lower),
        ("adjust", g.adjust),
        ("horizonAge", v.horizon_age),
        ("realReturn", v.real_return),
        ("eRate", e.rate),
        ("smoothing", e.smoothing),
        ("rate", FixedRate::default().rate),
    ];
    for (k, x) in defaults {
        assert_eq!(model_default(k), Some(x), "{k}");
    }
    assert_eq!(model_default("stockShare"), None);
}

#[test]
fn set_writes_each_parameter() {
    let retire = "2031-11";
    // Missing sections are created with default values.
    let mut p = json!({"wealth": {"stockShare": 0.5, "reserveMonths": 6}, "withdrawal": {}});
    for (k, x) in [
        ("stockShare", 0.7),
        ("reserveMonths", 9.0),
        ("rate", 0.03),
        ("floor", 0.8),
        ("ceiling", 1.2),
        ("upper", 0.3),
        ("bondYears", 4.0),
        ("realReturn", 0.01),
        ("eRate", 0.05),
    ] {
        set(&mut p, k, x, retire);
        if !["stockShare", "reserveMonths"].contains(&k) {
            assert_eq!(current(&p, k), Some(x), "{k}");
        }
    }
    assert_eq!(
        p["wealth"]["stockShare"]["rows"][1],
        json!({"from": retire, "value": 0.7})
    );
    assert_eq!(
        p["wealth"]["reserveMonths"]["rows"][1],
        json!({"from": retire, "value": 9.0})
    );
    assert_eq!(
        p["withdrawal"]["guardrails"],
        json!({"initialRate": 0.05, "upper": 0.3, "lower": 0.2, "adjust": 0.1})
    );
    assert_eq!(
        p["withdrawal"]["buckets"],
        json!({"cashYears": 2.0, "bondYears": 4.0, "refillThreshold": 0.0})
    );
    assert_eq!(p["withdrawal"]["vpw"], json!({"horizonAge": 100.0, "realReturn": 0.01}));
    assert_eq!(p["withdrawal"]["endowment"], json!({"rate": 0.05, "smoothing": 0.3}));
    // Existing sections keep their other values.
    set(&mut p, "lower", 0.25, retire);
    set(&mut p, "cashYears", 3.0, retire);
    set(&mut p, "horizonAge", 95.0, retire);
    set(&mut p, "smoothing", 0.6, retire);
    assert_eq!(p["withdrawal"]["guardrails"]["upper"], json!(0.3));
    assert_eq!(p["withdrawal"]["buckets"]["bondYears"], json!(4.0));
    assert_eq!(p["withdrawal"]["vpw"]["realReturn"], json!(0.01));
    assert_eq!(p["withdrawal"]["endowment"], json!({"rate": 0.05, "smoothing": 0.6}));
    let before = p.clone();
    set(&mut p, "unbekannt", 1.0, retire);
    assert_eq!(p, before);
}

#[test]
fn path_statistics() {
    // Plenty of wealth: 12'000 consumption every year, no fluctuation; withdrawal rate 12'000 / wealth before retirement.
    let (sim, res) = run_calm(1_000_000.0);
    let retire = sim.retire_at().unwrap();
    let st = path_stats(&sim, &res, retire, &Objective::default());
    assert!(!st.ruined && !st.emergency);
    assert_eq!(st.annual, vec![12_000.0; 30]);
    assert_eq!(st.planned, vec![12_000.0; 30]);
    assert_eq!(st.vol, 0.0);
    assert!((st.draw_rate - 12_000.0 / 940_000.0).abs() < 1e-12);

    // 100'000: depleted from February 2035 (age 68.25), afterwards only what income (0) covers counts.
    let (sim, res) = run_calm(100_000.0);
    let st = path_stats(&sim, &res, retire, &Objective::default());
    assert!(st.ruined);
    assert_eq!(&st.annual[..5], &[12_000.0, 12_000.0, 12_000.0, 3_000.0, 0.0]);
    // Changes 0, 0, 0.75, 1 (years with 0 do not count as a starting value)
    assert!((st.vol - 1.75 / 4.0).abs() < 1e-12);
    assert!((st.draw_rate - 12_000.0 / 40_000.0).abs() < 1e-12);
    let ruin_until = |age: f64| {
        path_stats(
            &sim,
            &res,
            retire,
            &Objective {
                ruin_age: Some(age),
                ..Default::default()
            },
        )
        .ruined
    };
    assert!(ruin_until(68.25) && !ruin_until(68.0));

    // Without wealth at retirement: withdrawal rate 0
    let (sim, res) = run_calm(60_000.0);
    assert_eq!(path_stats(&sim, &res, retire, &Objective::default()).draw_rate, 0.0);

    // With AHV (500) and taxes in the first month (retirement in May 2032): wealth before the month from the previous month.
    let mut v = calm(500_000.0);
    v["pension"]["ahv"]["monthly"] = json!(500);
    v["taxes"]["income"] = json!([[0, 0.1]]);
    v["milestones"][1] = json!({"id": "retire", "kind": "date", "name": "Pensionierung", "date": "2032-05"});
    let sim = Simulator::new(&parse_plan(&v).unwrap()).unwrap();
    let res = sim.run(&crate::market::fixed_path(&sim.fixed, sim.start, sim.months()), true);
    let retire = sim.retire_at().unwrap();
    let k = res.records.iter().position(|r| r.month == retire).unwrap();
    assert!(res.records[k].taxes > 0.0 && res.records[k].income > 0.0);
    let st = path_stats(&sim, &res, retire, &Objective::default());
    // #190: the 13th AHV pension in December 2032 lowers the withdrawal of the first 12 months.
    let dec = res
        .records
        .iter()
        .find(|r| r.month == YearMonth::new(2032, 12))
        .unwrap();
    let thirteenth = dec.ahv - 500.0;
    assert!(thirteenth > 0.0);
    assert!((st.draw_rate - (12.0 * 500.0 - thirteenth) / res.records[k - 1].liquid).abs() < 1e-12);
}

#[test]
fn issue_377_ak1_withdrawal_rate_counts_the_lump_sum_net_of_capital_tax() {
    // #377/AK1: PK lump sum 600'000 in the first month of retirement with capital tax. The start wealth of the
    // withdrawal rate is the liquid wealth before the month plus the net lump sum; only income and wealth
    // taxes paid in the month are added back, never the capital tax. Retirement in May: the wealth and income
    // taxes of the previous year are paid in the same month.
    let mut v = calm(600_000.0);
    v["pension"]["pk"]["capital"] = json!(600_000);
    v["pension"]["pk"]["lumpsum"] = json!(1.0);
    v["pension"]["pk"]["interest"] = json!({"mode": "const", "value": 0});
    v["taxes"]["capital"] = json!([[0, 0.25]]);
    v["taxes"]["wealth"] = json!([[0, 0.01]]);
    v["milestones"][1] = json!({"id": "retire", "kind": "date", "name": "Pensionierung", "date": "2032-05"});
    let sim = Simulator::new(&parse_plan(&v).unwrap()).unwrap();
    let res = sim.run(&crate::market::fixed_path(&sim.fixed, sim.start, sim.months()), true);
    let retire = sim.retire_at().unwrap();
    let k = res.records.iter().position(|r| r.month == retire).unwrap();
    let tax = res.records[k].tax_capital;
    assert!(tax > 1_000.0, "capital tax {tax}");
    assert!(
        res.records[k].tax_wealth > 1_000.0,
        "wealth tax {}",
        res.records[k].tax_wealth
    );
    let start = res.records[k - 1].liquid + 600_000.0 - tax;
    let st = path_stats(&sim, &res, retire, &Objective::default());
    assert!(
        (st.draw_rate - 12.0 * 1_000.0 / start).abs() < 1e-12,
        "{} vs {}",
        st.draw_rate,
        12_000.0 / start
    );
}

#[test]
fn path_statistics_in_real_terms_with_rent() {
    // Inflation 2 %, rent 500 (indexed): consumption and plan real 12 × (1000 + 500) every year.
    let mut v = calm(1_000_000.0);
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    v["flows"]["spendingIncludesHousing"] = json!(false);
    v["realestate"]["properties"] = json!([{"name": "Miete", "status": "rent", "price": 0, "fixCosts": 0,
            "inflation": true, "inflationRent": true, "from": "start", "rent": 500}]);
    let sim = Simulator::new(&parse_plan(&v).unwrap()).unwrap();
    let res = sim.run(&crate::market::fixed_path(&sim.fixed, sim.start, sim.months()), true);
    assert!(res.records.last().unwrap().price_index > 1.5);
    let st = path_stats(&sim, &res, sim.retire_at().unwrap(), &Objective::default());
    assert_eq!(st.annual.len(), 30);
    for (a, p) in st.annual.iter().zip(&st.planned) {
        assert!(
            (a / 18_000.0 - 1.0).abs() < 0.01 && (p / 18_000.0 - 1.0).abs() < 0.01,
            "{:?} {:?}",
            st.annual,
            st.planned
        );
    }
}

/// Objective function that records the points checked.
fn traced<'a>(f: impl Fn(f64) -> f64 + 'a, seen: &'a mut Vec<f64>) -> impl FnMut(&[f64]) -> Result<((), f64)> + 'a {
    move |x: &[f64]| {
        seen.push(x[0]);
        Ok(((), f(x[0])))
    }
}

#[test]
fn search_takes_the_best_start_point() {
    // Plateaus without slope: from one starting point the search gets nowhere, the best start decides.
    let plateau = |x: f64| {
        if x > 0.85 {
            2.0
        } else if x < 0.15 {
            1.0
        } else {
            0.0
        }
    };
    let mut seen = Vec::new();
    let starts = vec![vec![0.5], vec![0.9], vec![0.1], vec![0.95], vec![-3.0]];
    let (x, _, f) = search(starts, &[(0.0, 1.0)], traced(plateau, &mut seen)).unwrap();
    // With equal fitness the earlier starting point wins; starting points outside are clamped.
    assert_eq!((x, f), (vec![0.9], 2.0));
    assert_eq!(&seen[..5], &[0.5, 0.9, 0.1, 0.95, 0.0]);
}

#[test]
fn search_steps_and_directions() {
    // Without improvement: +20 %, then −20 % of the range per axis (here 0.5 to 2.5), then half steps down to 1.25 %.
    let bounds = [(0.5, 2.5)];
    let mut seen = Vec::new();
    let (x, _, _) = search(vec![vec![1.0]], &bounds, traced(|_| 0.0, &mut seen)).unwrap();
    assert_eq!(x, vec![1.0]);
    let expected = [0.4, -0.4, 0.2, -0.2, 0.1, -0.1, 0.05, -0.05, 0.025, -0.025];
    assert_eq!(seen.len(), 1 + expected.len(), "{seen:?}");
    for (v, d) in seen[1..].iter().zip(expected) {
        assert!((v - 1.0 - d).abs() < 1e-12, "{seen:?}");
    }

    // The first improvement is taken: first it goes up to the limit.
    let (x, _, _) = search(vec![vec![1.0]], &bounds, |x: &[f64]| Ok(((), (x[0] - 1.0).powi(2)))).unwrap();
    assert_eq!(x, vec![2.5]);

    // A maximum inside is found to within one step (in both directions).
    for peak in [0.87, 2.11] {
        let (x, _, _) = search(vec![vec![1.0]], &bounds, |x: &[f64]| Ok(((), -(x[0] - peak).powi(2)))).unwrap();
        assert!((x[0] - peak).abs() <= 0.025, "{x:?} statt {peak}");
    }
}

#[test]
fn progress_estimate_of_the_search() {
    let req = Request {
        samples: 10,
        paths: 100,
        check_paths: 1000,
        ..Default::default()
    };
    // Fixed rate: 10 samples + plan + middle + 14 steps, plus checking strategy and plan.
    assert_eq!(
        progress_total(&req, &[OptStrategy::FixedRate], 1).unwrap(),
        26 * 100 + 2 * 1000
    );
    // All: 7 × 12 starting points + 22 + 14 + 46 + 110 + 40 + 74 + 90 steps (#6: «3-Topf» + guardrails)
    assert_eq!(
        progress_total(&req, &all_strategies(), 1).unwrap(),
        (84 + 396) * 100 + 8 * 1000
    );
    // One of two parameters held fixed: half the number of steps; all fixed: one run.
    let fix = |keys: &[&str]| -> Ranges {
        [(
            "fixed_rate".to_string(),
            keys.iter()
                .map(|k| {
                    (
                        k.to_string(),
                        crate::model::ParamRange {
                            fixed: Some(true),
                            lo: None,
                            hi: None,
                        },
                    )
                })
                .collect(),
        )]
        .into()
    };
    let one = Request {
        ranges: fix(&["stockShare"]),
        ..req.clone()
    };
    assert_eq!(
        progress_total(&one, &[OptStrategy::FixedRate], 1).unwrap(),
        19 * 100 + 2 * 1000
    );
    let all = Request {
        ranges: fix(&["stockShare", "rate"]),
        ..req.clone()
    };
    assert_eq!(
        progress_total(&all, &[OptStrategy::FixedRate], 1).unwrap(),
        100 + 2 * 1000
    );
}

fn emergency_plan() -> Value {
    let mut e = calm(20_000.0);
    e["realestate"]["emergencyMonths"] = json!(6);
    e["realestate"]["properties"] = json!([{"name": "Haus", "status": "owned", "price": 300000, "worth": 300000,
            "sell": "never", "fixCosts": 0, "inflation": false}]);
    e["taxes"]["propertyGain"] = json!({"brackets": [[0, 0]]});
    e
}

#[test]
fn evaluate_averages_over_paths() {
    let plan = parse_plan(&calm(100_000.0)).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let paths = Paths::List(vec![path.clone(), path.clone(), path]);
    let m = evaluate(&plan, &paths, &Objective::default()).unwrap();
    assert_eq!((m.runs, m.ruin, m.emergency_share), (3, 1.0, 0.0));
    assert!((m.volatility - 0.4375).abs() < 1e-12);
    assert!((m.draw_rate - 0.3).abs() < 1e-12);
    assert_eq!(m.planned, 12_000.0);

    let plan = parse_plan(&emergency_plan()).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let res = sim.run(&path, true);
    assert!(path_stats(&sim, &res, sim.retire_at().unwrap(), &Objective::default()).emergency);
    let m = evaluate(
        &plan,
        &Paths::List(vec![path.clone(), path.clone(), path]),
        &Objective::default(),
    )
    .unwrap();
    assert_eq!(m.emergency_share, 1.0);
}

#[test]
fn splitmix_values() {
    let mut r = Rng(0);
    assert_eq!(r.next(), 0.8833108082136426);
    assert_eq!(r.next(), 0.43152799704850997);
}

#[test]
fn search_margin_and_start_points() {
    // 1.5 standard errors at 100 paths: 1.5 × √(0.05 × 0.95 / 100)
    let o = Objective::default();
    let f = fit_objective(&o, 100);
    assert!((f.max_ruin - (0.05 - 1.5 * (0.05f64 * 0.95 / 100.0).sqrt())).abs() < 1e-15);
    assert_eq!(fit_objective(&o, 1).max_ruin, 0.0);
    assert_eq!(fit_objective(&o, 0).max_ruin, 0.0);

    let defs = param_defs(OptStrategy::FixedRate)[..2].to_vec(); // rate 2–8 %, stock share 10–100 %
    let plan = json!({"withdrawal": {"fixedRate": {"rate": 0.03}}, "wealth": {"stockShare": 1.5}});
    let st = Settings { samples: 20, seed: 4 };
    let s = start_points(&plan, &defs, &st);
    assert_eq!(s.len(), 22);
    // Value of the plan (stock share outside ⇒ middle), then the middle
    assert_eq!(s[0], vec![0.03, 0.55]);
    assert_eq!(s[1], vec![0.05, 0.55]);
    for x in &s[2..] {
        assert!((0.02..=0.08).contains(&x[0]) && (0.1..=1.0).contains(&x[1]), "{x:?}");
    }
    let spread = |i: usize| {
        s[2..].iter().map(|x| x[i]).fold(f64::INFINITY, f64::min) < s[2..].iter().map(|x| x[i]).fold(0.0, f64::max)
    };
    assert!(spread(0) && spread(1));
    assert_eq!(start_points(&plan, &[], &st).len(), 1);
    // Random starting points from Rng(seed XOR 0xA5A5_5A5A); seed 10 overlaps the bits of the constant.
    let s = start_points(&plan, &defs, &Settings { samples: 1, seed: 10 });
    let mut r = Rng(10 ^ 0xA5A5_5A5A);
    let at = |d: &ParamDef, u: f64| d.lo + (d.hi - d.lo) * u;
    assert_eq!(s[2], vec![at(&defs[0], r.next()), at(&defs[1], r.next())]);
}

// The pattern search finds the optimum of the withdrawal rate (fine grid for comparison).
// slow: pattern search compared with a fine grid
#[test]
fn search_finds_the_optimum() {
    let mut f = calm(400_000.0);
    f["withdrawal"]["strategy"] = json!("fixed_rate");
    let plan = parse_plan(&f).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let retire = sim.retire_at().unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let paths = Paths::List(vec![path.clone(), path]);
    let ranges: Ranges = [(
        "fixed_rate".to_string(),
        [(
            "stockShare".to_string(),
            crate::model::ParamRange {
                fixed: Some(true),
                lo: None,
                hi: None,
            },
        )]
        .into(),
    )]
    .into();
    let o = Objective::default();
    let out = optimize_strategy(
        &f,
        OptStrategy::FixedRate,
        retire,
        PathSets {
            fit: &paths,
            check: &paths,
        },
        &o,
        &Settings { samples: 3, seed: 1 },
        &ranges,
    )
    .unwrap();
    assert!(out.feasible);
    assert_eq!(out.params.len(), 1);
    assert_eq!(
        out.fixed.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(),
        ["stockShare", "floor", "ceiling"]
    );
    let rate = out.params[0].2;
    let fit = |r: f64| {
        let p = parse_plan(&with_params(
            &f,
            OptStrategy::FixedRate,
            &param_defs(OptStrategy::FixedRate)[..1],
            &[r],
            retire,
        ))
        .unwrap();
        evaluate(&p, &paths, &o).unwrap().fitness(&o)
    };
    let (best_r, best_f) = (0..=120)
        .map(|i| 0.02 + i as f64 * 0.0005)
        .map(|r| (r, fit(r)))
        .fold((0.0, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
    assert!((rate - best_r).abs() < 0.002, "Suche {rate}, Raster {best_r}");
    assert!(fit(rate) >= best_f - 1.0, "{} < {best_f}", fit(rate));
    assert_eq!(out.patch["withdrawal"]["fixedRate"]["rate"], json!(rate));
}

#[test]
#[allow(clippy::too_many_lines, reason = "test scenario: one flow with its data and checks")]
fn request_defaults_and_checks() {
    let r: Request = serde_json::from_value(json!({})).unwrap();
    assert_eq!((r.max_ruin, r.weight_median, r.vol_weight), (0.05, 0.5, 1.0));
    assert_eq!((r.paths, r.check_paths, r.samples, r.seed), (5000, 10_000, 30, 1));
    let r = Request {
        max_ruin: 0.1,
        weight_median: 0.6,
        vol_weight: 2.0,
        min_consumption: 0.8,
        ruin_age: Some(90.0),
        max_vol: Some(0.2),
        goal: Goal::KeepProperty,
        ..Default::default()
    };
    let o = r.objective();
    assert_eq!(
        (
            o.max_ruin,
            o.weight_median,
            o.vol_weight,
            o.min_consumption,
            o.ruin_age,
            o.max_vol,
            o.goal
        ),
        (0.1, 0.6, 2.0, 0.8, Some(90.0), Some(0.2), Goal::KeepProperty)
    );
    let list = |s: &[&str]| {
        Request {
            strategies: s.iter().map(|x| x.to_string()).collect(),
            ..Default::default()
        }
        .strategy_list()
        .unwrap()
        .len()
    };
    assert_eq!(
        (list(&[]), list(&["all"]), list(&["vpw", "all"]), list(&["vpw"])),
        (7, 7, 7, 1)
    );

    let dir = std::path::Path::new(".");
    let err = |base: &Value, r: Request| run_request(base, dir, None, &r).unwrap_err().to_string();
    let plain = calm(100_000.0);
    assert!(err(
        &plain,
        Request {
            check_paths: 0,
            ..Default::default()
        }
    )
    .contains("number of paths"));
    assert!(err(
        &plain,
        Request {
            paths: 0,
            ..Default::default()
        }
    )
    .contains("number of paths"));
    // Goal 1 needs no property (the unknown strategy ends the request afterwards).
    let unknown = || Request {
        strategies: vec!["x".into()],
        ..Default::default()
    };
    assert!(err(&plain, unknown()).contains("Unknown strategy"));
    // Goal 2 needs a property that is not rented, and a minimum consumption between 0 and 200 %.
    let keep = |min: f64| Request {
        goal: Goal::KeepProperty,
        min_consumption: min,
        ..unknown()
    };
    assert!(err(&plain, keep(0.9)).contains("at least one property"));
    let mut rent = calm(100_000.0);
    rent["realestate"]["properties"] = json!([{"name": "Miete", "status": "rent", "price": 0, "fixCosts": 0, "inflation": false, "from": "start", "rent": 1000}]);
    assert!(err(&rent, keep(0.9)).contains("at least one property"));
    let owned = emergency_plan();
    assert!(err(&owned, keep(2.5)).contains("minimum consumption"));
    assert!(err(&owned, keep(0.9)).contains("Unknown strategy"));
}

fn outcome(feasible: bool, ruin: f64) -> Outcome {
    let m = Metrics {
        ruin,
        volatility: 0.0,
        ..metrics()
    };
    Outcome {
        strategy: Message::default(),
        params: vec![],
        fixed: vec![],
        fitted: m,
        validated: m,
        feasible,
        evaluations: 0,
        patch: Value::Null,
        never_sell: false,
    }
}

#[test]
fn ranking_of_outcomes() {
    let o = Objective::default();
    assert!((rank(&outcome(true, 0.01), &o) - outcome(true, 0.01).validated.score(&o)).abs() < 1e-12);
    // Infeasible: −1e9 × (1 + violation)
    assert!((rank(&outcome(false, 0.15), &o) - -1e9 * 1.1).abs() < 1e-3);
    assert!(rank(&outcome(false, 0.10), &o) > rank(&outcome(false, 0.15), &o));
}

#[test]
fn report_time_in_milliseconds() {
    let mut v = calm(400_000.0);
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"] = json!({"paths": 2, "mu": 0.05, "sigma": 0.1, "df": 0});
    let r = Request {
        strategies: vec!["standard".into()],
        paths: 2,
        check_paths: 2,
        samples: 0,
        ranges: [(
            "standard".to_string(),
            [(
                "reserveMonths".to_string(),
                crate::model::ParamRange {
                    fixed: Some(true),
                    lo: None,
                    hi: None,
                },
            )]
            .into(),
        )]
        .into(),
        ..Default::default()
    };
    let t = std::time::Instant::now();
    let rep = run_request(&v, std::path::Path::new("."), None, &r).unwrap();
    let outer_ms = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!((rep.fit_paths, rep.check_paths, rep.outcomes.len()), (2, 2, 1));
    // Measured time in milliseconds, at most as long as the whole call.
    assert!(
        rep.elapsed_ms > 0.01 && rep.elapsed_ms <= outer_ms,
        "{} > {outer_ms}",
        rep.elapsed_ms
    );
}

// ---- #205 ----

/// #205/AK4: wealth as cash, AHV 3'000 and spending 9'000 per month, fixed rate 4 %, floor 80 %, fixed returns 0.
fn floor_plan(cash: f64) -> Value {
    let mut v = calm(cash);
    v["pension"]["ahv"]["monthly"] = json!(3000);
    v["flows"]["spending"] = json!(9000);
    v["withdrawal"]["strategy"] = json!("fixed_rate");
    v["withdrawal"]["fixedRate"] = json!({"rate": 0.04});
    v["withdrawal"]["floor"] = json!(0.8);
    v
}

fn floor_metrics(v: &Value) -> Metrics {
    let plan = parse_plan(v).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    evaluate(&plan, &Paths::List(vec![path.clone(), path]), &Objective::default()).unwrap()
}

#[test]
fn issue_205_ak1_ak4_floor_share_with_little_wealth_is_full() {
    // #205/AK4: 4 % of 300'000 = 1'000 per month plus AHV is below 80 % of 9'000: every month at the floor.
    let m = floor_metrics(&floor_plan(300_000.0));
    assert_eq!(m.floor_share, Some(1.0));
    assert!(m.floor_share.unwrap() >= FLOOR_HINT_SHARE);
}

#[test]
fn issue_205_ak4_no_floor_month_in_the_first_year_with_much_wealth() {
    // #205/AK4: 4 % of 3'000'000 = 10'000 per month plus AHV is above the floor in the first year.
    let plan = parse_plan(&floor_plan(3_000_000.0)).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let res = sim.run(&crate::market::fixed_path(&sim.fixed, sim.start, sim.months()), true);
    let retire = sim.retire_at().unwrap();
    let first: Vec<_> = res.records.iter().filter(|r| r.month >= retire).take(12).collect();
    assert_eq!(first.len(), 12);
    assert!(first.iter().all(|r| !r.at_floor));
    // Over all months from retirement the share is the mean of the flags and below the hint threshold.
    let share = path_stats(&sim, &res, retire, &Objective::default()).floor_share;
    let flags: Vec<bool> = res
        .records
        .iter()
        .filter(|r| r.month >= retire)
        .map(|r| r.at_floor)
        .collect();
    let expected = flags.iter().filter(|f| **f).count() as f64 / flags.len() as f64;
    assert!((share - expected).abs() < 1e-12);
    assert!(share < FLOOR_HINT_SHARE, "{share}");
    assert_eq!(floor_metrics(&floor_plan(3_000_000.0)).floor_share, Some(share));
}

#[test]
fn issue_205_ak1_floor_share_is_averaged_over_the_paths() {
    // Wealth in stocks: a path without returns and one with high stock returns give different shares.
    let mut v = floor_plan(0.0);
    v["wealth"] = json!({"stocks": 1_000_000, "bonds": 0, "cash": 0, "stockShare": 1, "reserveMonths": 0});
    let plan = parse_plan(&v).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let retire = sim.retire_at().unwrap();
    let flat = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let mut rich = flat.clone();
    rich.stocks.iter_mut().for_each(|r| *r = 0.02);
    let share = |p| path_stats(&sim, &sim.run(p, true), retire, &Objective::default()).floor_share;
    let (a, b) = (share(&flat), share(&rich));
    assert!(a > b, "{a} {b}");
    let m = evaluate(&plan, &Paths::List(vec![flat, rich]), &Objective::default()).unwrap();
    assert!((m.floor_share.unwrap() - (a + b) / 2.0).abs() < 1e-12);
}

#[test]
fn issue_205_ak3_strategies_without_floor_have_no_share() {
    let base = floor_plan(300_000.0);
    let without = |f: &dyn Fn(&mut Value)| {
        let mut v = base.clone();
        f(&mut v);
        floor_metrics(&v).floor_share
    };
    assert_eq!(without(&|v| v["withdrawal"]["strategy"] = json!("standard")), None);
    assert_eq!(without(&|v| v["withdrawal"]["strategy"] = json!("three_buckets")), None);
    assert_eq!(without(&|v| v["withdrawal"]["floor"] = json!(0)), None);
    // 3 buckets with guardrails have a floor (#204).
    let with = without(&|v| {
        v["withdrawal"]["strategy"] = json!("three_buckets");
        v["withdrawal"]["buckets"]["spending"] = json!("guardrails");
    });
    assert!(with.is_some(), "{with:?}");
    // Missing in the JSON without a floor, present with one.
    let mut m = metrics();
    assert!(serde_json::to_value(m).unwrap().get("floorShare").is_none());
    m.floor_share = Some(0.25);
    assert_eq!(serde_json::to_value(m).unwrap()["floorShare"], json!(0.25));
}

// ---- #215 ----

/// Made-up plan on parametric paths without a series, for the optimization with and without kept paths.
fn reuse_plan() -> Value {
    let mut v = calm(400_000.0);
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"] = json!({"paths": 6, "mu": 0.04, "sigma": 0.15, "df": 0});
    v
}

fn report_without_time(r: Report) -> Value {
    Value::from_iter(
        serde_json::to_value(Report { elapsed_ms: 0.0, ..r })
            .unwrap()
            .as_object()
            .unwrap()
            .clone(),
    )
}

/// #215/AK2, AK3, AK5: The search keeps the search and check paths for all evaluations; the report is bit for bit
/// the same as without kept paths (budget 0: every evaluation generates its paths again).
// slow: runs the search twice, with and without kept paths
#[test]
fn issue_215_ak2_search_with_kept_paths_is_bit_identical() {
    let v = reuse_plan();
    let r = Request {
        strategies: vec!["fixed_rate".into(), "guardrails".into()],
        paths: 5,
        check_paths: 7,
        samples: 1,
        ..Default::default()
    };
    let dir = std::path::Path::new(".");
    let kept = run_request(&v, dir, None, &r).unwrap();
    assert_eq!((kept.fit_paths, kept.check_paths, kept.outcomes.len()), (5, 7, 2));
    let fresh = run_request_within(&v, dir, None, &r, 0).unwrap();
    assert_eq!(report_without_time(kept), report_without_time(fresh));
}

/// #215/AK2, AK3, AK5: The comparison of the strategies is the same with and without kept paths.
// slow: compares all strategies twice, with and without kept paths
#[test]
fn issue_215_ak2_compare_with_kept_paths_is_bit_identical() {
    let v = reuse_plan();
    let r = Request {
        compare: true,
        ..Default::default()
    };
    let dir = std::path::Path::new(".");
    let kept = run_request(&v, dir, None, &r).unwrap();
    assert_eq!((kept.fit_paths, kept.outcomes.len()), (6, 7));
    let fresh = run_request_within(&v, dir, None, &r, 0).unwrap();
    assert_eq!(report_without_time(kept), report_without_time(fresh));
}

// ---- #248 ----

/// Monthly course of `wealth.<key>` as the simulation reads it, from the start to the end of [`calm`].
fn issue_248_course(v: &Value, key: &str) -> Vec<(YearMonth, f64)> {
    let p = parse_plan(v).unwrap();
    // The plan with the changed course must still be accepted by the simulation.
    Simulator::new(&p).unwrap();
    let r = crate::resolve::Resolver::new(&p).unwrap();
    let s = match key {
        "stockShare" => p.wealth.stock_share.as_series().unwrap(),
        _ => &p.wealth.reserve_months,
    };
    let c = crate::resolve::Curve::compile(s, &r).unwrap();
    let (start, end) = (r.milestone("start").unwrap(), r.milestone("end").unwrap());
    (0..=start.until(end))
        .map(|k| start.plus(k))
        .map(|m| (m, c.at(m)))
        .collect()
}

/// #248/AK1: The optimization of `key` with the value `x` keeps the course `course` before retirement (2031-11 in
/// [`calm`]) month by month and sets `x` from retirement on.
fn issue_248_keeps_course(key: &str, course: Value, x: f64) {
    let retire = "2031-11";
    let mut before = calm(100_000.0);
    before["wealth"][key] = course.clone();
    let mut after = before.clone();
    set(&mut after, key, x, retire);
    let (old, new) = (issue_248_course(&before, key), issue_248_course(&after, key));
    let r: YearMonth = retire.parse().unwrap();
    for ((m, a), (_, b)) in old.iter().zip(&new) {
        let expected = if *m < r { *a } else { x };
        assert_eq!(*b, expected, "{key} {course} in {}", m.iso());
    }
    // The course differs from the optimized value before retirement, so a replaced course would be noticed.
    assert!(old.iter().any(|(m, a)| *m < r && *a != x), "{course}");
}

#[test]
fn issue_248_ak2_const_stock_share_and_reserve() {
    issue_248_keeps_course("stockShare", json!({"mode": "const", "value": 0.4}), 0.7);
    issue_248_keeps_course("stockShare", json!(0.4), 0.7);
    issue_248_keeps_course("reserveMonths", json!({"mode": "const", "value": 6}), 9.0);
    issue_248_keeps_course("reserveMonths", json!(6), 9.0);
}

/// #363/AK1, AK3: A milestone entry after the cut («ahv» after the pension fund payout) is dropped like a date;
/// the optimized value applies from retirement on, also for the reserve.
#[test]
fn issue_363_ak1_ak3_milestone_after_retirement_is_cut() {
    let rows =
        |a: f64, b: f64| json!({"mode": "timed", "rows": [{"from": "start", "value": a}, {"from": "ahv", "value": b}]});
    for (key, a, b, x) in [("stockShare", 0.6, 0.4, 0.7), ("reserveMonths", 6.0, 3.0, 9.0)] {
        let mut v = calm(100_000.0);
        let course = rows(a, b);
        // Pension fund payout at 62 (2028-11), AHV at 65 (2031-11).
        v["milestones"][1] = json!({"id": "retire", "kind": "age", "person": "A", "years": 62});
        v["wealth"][key] = course;
        set(&mut v, key, x, "2028-11");
        let from: Vec<_> = v["wealth"][key]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["from"].clone())
            .collect();
        assert_eq!(from, [json!("start"), json!("2028-11")], "{key}");
        let r: YearMonth = "2028-11".parse().unwrap();
        for (m, y) in issue_248_course(&v, key) {
            assert_eq!(y, if m < r { a } else { x }, "{key} in {}", m.iso());
        }
    }
}

/// #363/AK2, AK3: With `retire2` as the last retirement the entry «retire» before it remains.
#[test]
fn issue_363_ak2_ak3_retire_before_retire2_remains() {
    let rows = |a: f64, b: f64| json!({"mode": "timed", "rows": [{"from": "start", "value": a}, {"from": "retire", "value": b}]});
    for (key, course, x) in [
        ("stockShare", rows(0.6, 0.5), 0.7),
        ("reserveMonths", rows(6.0, 4.0), 9.0),
    ] {
        let mut v = calm(100_000.0);
        v["milestones"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "retire2", "kind": "date", "date": "2033-01"}));
        v["wealth"][key] = course;
        set(&mut v, key, x, "2033-01");
        let from: Vec<_> = v["wealth"][key]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["from"].clone())
            .collect();
        assert_eq!(from, [json!("start"), json!("retire"), json!("2033-01")], "{key}");
    }
}

#[test]
fn issue_248_ak2_timed_stock_share_and_reserve() {
    let rows = |a: f64, b: f64, c: f64| {
        json!({"mode": "timed", "rows": [{"from": "start", "value": a}, {"from": "2029-01", "value": b},
                {"from": "retire", "value": c}, {"from": "2034-01", "value": a}]})
    };
    issue_248_keeps_course("stockShare", rows(0.3, 0.5, 0.8), 0.7);
    issue_248_keeps_course("reserveMonths", rows(3.0, 6.0, 12.0), 9.0);
}

#[test]
fn issue_248_ak2_linear_stock_share_and_reserve() {
    // From age 61 to 70, across retirement at 65; also entirely before retirement (by date).
    let line =
        |a: f64, b: f64| json!({"mode": "linear", "start": {"age": 61, "value": a}, "end": {"age": 70, "value": b}});
    issue_248_keeps_course("stockShare", line(0.8, 0.4), 0.7);
    issue_248_keeps_course("reserveMonths", line(4.0, 12.0), 9.0);
    let early = json!({"mode": "linear", "start": {"at": "2027-01", "value": 2}, "end": {"at": "2030-01", "value": 8}});
    issue_248_keeps_course("reserveMonths", early, 9.0);
}

#[test]
fn issue_248_ak2_table_stock_share_and_reserve() {
    for interpolation in ["linear", "step"] {
        let table = |a: f64, b: f64, c: f64| {
            json!({"mode": "table", "interpolation": interpolation, "points": [{"age": 60, "value": a},
                    {"at": "2029-06", "value": b}, {"age": 68, "value": c}]})
        };
        issue_248_keeps_course("stockShare", table(0.9, 0.7, 0.3), 0.6);
        issue_248_keeps_course("reserveMonths", table(3.0, 6.0, 12.0), 9.0);
    }
}

#[test]
fn issue_248_ak2_factor_stock_share_and_reserve() {
    let factor = |base: f64| {
        json!({"mode": "factor", "base": base, "factor": {"mode": "linear",
                "start": {"at": "2028-01", "value": 1}, "end": {"at": "retire", "value": 0.5}}})
    };
    issue_248_keeps_course("stockShare", factor(0.8), 0.7);
    issue_248_keeps_course("reserveMonths", factor(12.0), 9.0);
}

/// #248: A characteristic curve (#218) cannot be cut at a point in time; the optimized stock share applies from
/// the start (decision in the issue).
#[test]
fn issue_248_ak2_curve_stock_share_becomes_the_optimized_value() {
    let mut v = calm(100_000.0);
    v["wealth"]["stockShare"] = json!({"mode": "curve", "input": "age", "points": [[60, 0.8], [70, 0.4]]});
    set(&mut v, "stockShare", 0.7, "2031-11");
    assert!(issue_248_course(&v, "stockShare").iter().all(|(_, a)| *a == 0.7));
}

/// #248/AK1: The optimization itself (search and patch) keeps the straight line before retirement.
#[test]
fn issue_248_ak1_optimized_patch_keeps_the_line_before_retirement() {
    let mut v = calm(100_000.0);
    let line = json!({"mode": "linear", "start": {"age": 61, "value": 0.8}, "end": {"age": 70, "value": 0.4}});
    v["wealth"]["stockShare"] = line;
    let retire = YearMonth::new(2031, 11);
    let x = [0.55];
    let defs = [STOCK_SHARE];
    let patched = with_params(&v, OptStrategy::FixedRate, &defs, &x, retire);
    let old = issue_248_course(&v, "stockShare");
    let new = issue_248_course(&patched, "stockShare");
    for ((m, a), (_, b)) in old.iter().zip(&new) {
        assert_eq!(*b, if *m < retire { *a } else { 0.55 }, "{}", m.iso());
    }
}

// ---- #400 ----

/// Lines of code of a source file: without empty lines and comment lines.
fn code_lines(source: &str) -> usize {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

/// #400/AK1: `optimize.rs` is split into one module per section under `optimize/`; every file has at most about 500
/// lines of code (without tests).
#[test]
fn issue_400_ak1_one_module_per_section_and_files_short() {
    let files = [
        ("optimize.rs", include_str!("../optimize.rs")),
        ("adjust.rs", include_str!("adjust.rs")),
        ("metrics.rs", include_str!("metrics.rs")),
        ("search.rs", include_str!("search.rs")),
        ("request.rs", include_str!("request.rs")),
    ];
    let has = |name: &str, text: &str| files.iter().any(|(n, s)| *n == name && s.contains(text));
    assert!(has("optimize.rs", "pub struct Objective {"));
    assert!(has("optimize.rs", "pub fn param_defs("));
    assert!(has("optimize.rs", "pub fn catalog("));
    assert!(has("adjust.rs", "pub fn with_params("));
    assert!(has("adjust.rs", "fn model_default("));
    assert!(has("metrics.rs", "pub fn evaluate_metrics("));
    assert!(has("metrics.rs", "pub fn evaluate("));
    assert!(has("search.rs", "pub fn optimize_strategy("));
    assert!(has("search.rs", "pub fn compare_strategy("));
    assert!(has("request.rs", "pub struct Request {"));
    assert!(has("request.rs", "pub fn run_request("));
    assert!(!has("optimize.rs", "pub fn run_request("));
    for (name, source) in files {
        let lines = code_lines(source);
        assert!(lines <= 500, "{name} has {lines} lines of code");
    }
}

/// Numbers rounded to 6 significant digits, so that the last bits of the floating point library of another
/// platform do not change the fingerprint.
fn rounded(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => json!(format!("{:.5e}", n.as_f64().unwrap())),
        Value::Array(a) => Value::Array(a.iter().map(rounded).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), rounded(x))).collect()),
        other => other.clone(),
    }
}

/// FNV-1a over the text with rounded numbers: a fingerprint of a report.
fn fingerprint(report: Report) -> u64 {
    rounded(&report_without_time(report))
        .to_string()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// #400/AK2: The results of the optimization (search over two strategies, comparison of all strategies) are those
/// before the split (fingerprints of the reports computed with the code before #400).
#[test]
fn issue_400_ak2_results_of_the_optimization_unchanged() {
    let v = reuse_plan();
    let dir = std::path::Path::new(".");
    let search = Request {
        strategies: vec!["fixed_rate".into(), "guardrails".into()],
        paths: 5,
        check_paths: 7,
        samples: 1,
        ..Default::default()
    };
    let compare = Request {
        compare: true,
        ..Default::default()
    };
    let got: Vec<u64> = [search, compare]
        .iter()
        .map(|r| fingerprint(run_request(&v, dir, None, r).unwrap()))
        .collect();
    // #487: the comparison of all strategies changed with the English names of two parameters only (weight of current
    // wealth, sell rule of bucket 3), not with its numbers
    assert_eq!(got, [0x1a42_f61c_a7ba_9c02, 0x3dda_9daf_a70b_ac97], "{got:x?}");
}

/// #422/AK3: cases of the mutation test of 6.12.2026 in the optimization.
mod issue_422;
