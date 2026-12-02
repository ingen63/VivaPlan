use super::*;
use crate::sim::SimResult;
use serde_json::json;

/// Made-up plan without taxes, inflation and returns: person born 1966-11, start 2026-11 (age 60), retirement
/// 2031-11 (65), end 2061-11 (95), spending 1000 per month, wealth as cash only.
/// #378/AK1: Consumption and planned consumption count the pillar 3a contribution alike, so spending as planned
/// gives the ratio 1 also in the months with a contribution (early retirement, contribution until the AHV payout).
#[test]
fn issue_378_ak1_planned_consumption_counts_pillar3a_contribution() {
    let mut v = serde_json::to_value(calm(1_000_000.0)).unwrap();
    v["pillar3a"] = json!([{"person": "A", "contribution": 7258}]);
    let plan: Plan = serde_json::from_value(v).unwrap();
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let res = sim.run(&path, true);
    let s = &res.summary;
    let with_3a: Vec<_> = res.records.iter().filter(|r| r.pillar3a_in > 0.0).collect();
    assert!(!with_3a.is_empty());
    for r in &res.records {
        let (c, p) = (Quantity::Consumption.of(r, s), Quantity::PlannedConsumption.of(r, s));
        assert!((c - p).abs() < 1e-6, "{}: {c} vs {p}", r.month);
    }
    assert!(with_3a
        .iter()
        .all(|r| Quantity::PlannedConsumption.of(r, s) > r.planned_spending + r.housing));
}

fn calm(cash: f64) -> Plan {
    let mut v: Value = serde_json::from_str(include_str!("../../assets/new.vplan")).unwrap();
    v["limits"] = json!({"pkMax": 130, "ahvMax": 130});
    v["returns"]["fixed"] = json!({"stocks": 0, "bonds": 0, "inflation": 0, "saron": 0});
    v["taxes"] = json!({"multiplier": 1, "income": [[0, 0]], "wealth": [[0, 0]], "capital": [[0, 0]]});
    v["flows"]["spending"] = json!(1000);
    v["wealth"] = json!({"stocks": 0, "bonds": 0, "cash": cash, "stockShare": 0, "reserveMonths": 0});
    serde_json::from_value(v).unwrap()
}

/// Values per metric on the plan's single path, plus the recorded run.
fn measure(plan: &Plan, metrics: Vec<Metric>) -> (Vec<Vec<f64>>, SimResult) {
    let sim = Simulator::new(plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let m = Measurement::new(plan, &sim, metrics).unwrap();
    let per_part = m.path_values(&sim, &path);
    let values = m.part_of.iter().map(|&k| per_part[k].clone()).collect();
    (values, sim.run(&path, true))
}

fn win(from: Option<&str>, to: Option<&str>, ages: (Option<f64>, Option<f64>), years: Option<u32>) -> Window {
    Window {
        from: from.map(str::to_string),
        to: to.map(str::to_string),
        from_age: ages.0,
        to_age: ages.1,
        years,
    }
}

fn m(q: Quantity, r: Reduce, w: Window) -> Metric {
    Metric::new(q, r, Aggregate::Mean).window(w)
}

#[test]
fn issue_214_ak1_windows() {
    use Quantity::{Age, Spending};
    use Reduce::*;
    let plan = calm(1_000_000.0);
    let none = (None, None);
    let (v, _) = measure(
        &plan,
        vec![
            m(Age, AtStart, Window::default()),
            m(Age, AtEnd, Window::default()),
            m(Age, AtStart, win(Some("retirement"), None, none, None)),
            m(Age, AtStart, win(Some("ahv"), Some("2040-06"), none, None)),
            m(Age, AtEnd, win(Some("ahv"), Some("2040-06"), none, None)),
            m(Age, Min, win(None, None, (Some(70.0), Some(75.0)), None)),
            m(Age, Max, win(None, None, (Some(70.0), Some(75.0)), None)),
            m(Spending, Sum, win(None, None, (Some(70.0), Some(75.0)), None)),
            m(Spending, AnnualSums, win(Some("retirement"), None, none, Some(2))),
            m(Age, AtEnd, win(Some("retirement"), None, none, Some(2))),
            // Points outside the simulation are cut to it; the last year is incomplete.
            m(Spending, AnnualSums, win(Some("2020-01"), Some("2028-03"), none, None)),
            m(Age, AtStart, win(Some("end"), None, none, None)),
        ],
    );
    let one = |k: usize| v[k][0];
    assert_eq!((one(0), one(1), one(2)), (60.0, 95.0, 65.0));
    assert_eq!(one(3), 65.0);
    assert!((one(4) - (2040.0 + 5.0 / 12.0 - 1966.0 - 10.0 / 12.0)).abs() < 1e-9);
    assert_eq!((one(5), one(6)), (70.0, 75.0));
    assert_eq!(one(7), 61_000.0);
    assert_eq!(v[8], vec![12_000.0, 12_000.0]);
    assert!((one(9) - (67.0 - 1.0 / 12.0)).abs() < 1e-9);
    assert_eq!(v[10], vec![12_000.0]);
    assert_eq!(one(11), 95.0);
}

#[test]
#[allow(clippy::too_many_lines, reason = "test scenario: one flow with its data and checks")]
fn issue_214_ak1_reductions_and_conditions() {
    use Quantity::*;
    use Reduce::*;
    // 100'000: depleted from February 2035 (age 68.25), afterwards consumption 0.
    let plan = calm(100_000.0);
    let all = Window::default();
    let from_retirement = win(Some("retirement"), None, (None, None), None);
    let below = Condition {
        op: Op::Lt,
        value: 50_000.0,
    };
    let (v, res) = measure(
        &plan,
        vec![
            m(Depleted, FirstWhen, all.clone()),
            m(Depleted, Any, all.clone()),
            m(Depleted, Share, all.clone()),
            m(Liquid, FirstWhen, all.clone()).when(below),
            m(Liquid, Share, all.clone()).when(below),
            m(Liquid, Min, all.clone()),
            m(Consumption, Volatility, from_retirement.clone()),
            m(
                Withdrawal,
                ShareOfStartLiquid,
                win(Some("retirement"), None, (None, None), Some(1)),
            ),
            m(Consumption, AnnualSums, from_retirement.clone()),
            m(AtFloor, Any, all.clone()),
            m(Consumption, Mean, from_retirement.clone()),
            m(Spending, Max, from_retirement),
            m(Liquid, FirstWhen, all).when(Condition { op: Op::Gt, value: 1e9 }),
        ],
    );
    assert_eq!(v[0], vec![68.25]);
    assert_eq!(v[1], vec![1.0]);
    let months = res.records.len() as f64;
    let depleted = res
        .records
        .iter()
        .filter(|r| r.month >= res.summary.depleted.unwrap())
        .count() as f64;
    assert_eq!(v[2], vec![depleted / months]);
    let first = res.records.iter().find(|r| r.liquid < 50_000.0).unwrap();
    assert_eq!(v[3], vec![first.age]);
    let below_n = res.records.iter().filter(|r| r.liquid < 50_000.0).count() as f64;
    assert_eq!(v[4], vec![below_n / months]);
    let min = res.records.iter().map(|r| r.liquid).fold(f64::INFINITY, f64::min);
    assert_eq!(v[5], vec![min]);
    assert!((v[6][0] - 1.75 / 4.0).abs() < 1e-12);
    assert!((v[7][0] - 0.3).abs() < 1e-12);
    assert_eq!(&v[8][..5], &[12_000.0, 12_000.0, 12_000.0, 3_000.0, 0.0]);
    assert_eq!(v[9], vec![0.0]);
    let retire = Simulator::new(&plan).unwrap().retire_at().unwrap();
    let after: Vec<f64> = res
        .records
        .iter()
        .filter(|r| r.month >= retire)
        .map(|r| Quantity::Consumption.of(r, &res.summary))
        .collect();
    assert_eq!(v[10], vec![after.iter().sum::<f64>() / after.len() as f64]);
    assert_eq!(v[8].iter().sum::<f64>(), 39_000.0);
    assert_eq!(v[11], vec![1000.0]);
    assert!(v[12].is_empty(), "never");
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_214_ak1_aggregations() {
    let values: Vec<(f64, usize)> = [5.0, 1.0, 3.0, 2.0, 4.0, 1.0].iter().copied().zip(0..).collect();
    let ag = |a: Aggregate| aggregate(&a, &values, true);
    let c = |op, value| Some(Condition { op, value });
    assert_eq!(ag(Aggregate::Quantile { q: 0.5 }), (Some(3.0), None, Some(2)));
    assert_eq!(ag(Aggregate::Quantile { q: 0.0 }), (Some(1.0), None, Some(1)));
    assert_eq!(ag(Aggregate::Quantile { q: 1.0 }), (Some(5.0), None, Some(0)));
    let (mean, se, _) = ag(Aggregate::Mean);
    assert_eq!(mean, Some(16.0 / 6.0));
    let var = values.iter().map(|v| (v.0 - 16.0 / 6.0).powi(2)).sum::<f64>() / 5.0;
    assert_eq!(se, Some((var / 6.0).sqrt()));
    assert_eq!(
        aggregate(&Aggregate::Mean, &values, false).1,
        None,
        "no standard error when pooled"
    );
    // The first path with the extreme value.
    assert_eq!(ag(Aggregate::Min), (Some(1.0), None, Some(1)));
    assert_eq!(ag(Aggregate::Max), (Some(5.0), None, Some(0)));
    let (p, se, _) = ag(Aggregate::Probability {
        condition: c(Op::Ge, 3.0),
    });
    assert_eq!(p, Some(0.5));
    assert_eq!(se, Some((0.25f64 / 6.0).sqrt()));
    assert_eq!(
        ag(Aggregate::Count {
            condition: c(Op::Le, 1.0)
        })
        .0,
        Some(2.0)
    );
    assert_eq!(ag(Aggregate::Count { condition: None }).0, Some(6.0));
    let cm = |lowest, highest, condition| {
        ag(Aggregate::ConditionalMean {
            lowest,
            highest,
            condition,
        })
        .0
    };
    assert_eq!(cm(Some(0.5), None, None), Some(4.0 / 3.0));
    assert_eq!(cm(None, Some(0.33), None), Some(4.5));
    assert_eq!(cm(None, Some(0.34), None), Some(4.0));
    assert_eq!(cm(None, None, c(Op::Gt, 2.0)), Some(4.0));
    assert_eq!(cm(None, None, c(Op::Gt, 9.0)), None);
    // Without values
    for a in [
        Aggregate::Quantile { q: 0.5 },
        Aggregate::Mean,
        Aggregate::Min,
        Aggregate::Max,
        Aggregate::Probability { condition: None },
    ] {
        assert_eq!(aggregate(&a, &[], true), (None, None, None), "{a:?}");
    }
    assert_eq!(aggregate(&Aggregate::Count { condition: None }, &[], true).0, Some(0.0));
}

/// #214/AK2: The metrics are collected during the run without monthly records, with the same values as from the
/// records.
#[test]
fn issue_214_ak2_collected_during_the_run_without_records() {
    struct Count(usize);
    impl MonthObserver for Count {
        fn month(&mut self, _: &MonthRecord, _: &Summary) {
            self.0 += 1;
        }
    }
    let plan = calm(100_000.0);
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let mut count = Count(0);
    let res = sim.run_observed(&path, false, Some(&mut count));
    assert!(res.records.is_empty());
    assert_eq!(count.0, sim.months());
    let metrics = crate::optimize::evaluate_metrics(&crate::optimize::Objective::default());
    let m = Measurement::new(&plan, &sim, metrics).unwrap();
    let per_part = m.path_values(&sim, &path);
    let streamed: Vec<Vec<f64>> = m.part_of.iter().map(|&k| per_part[k].clone()).collect();
    assert_eq!(streamed, m.replay(&sim.run(&path, true)));
    // Equal parts share one collector (median and P10 of consumption; end wealth at five percentiles).
    assert_eq!(m.parts.len(), m.metrics().len() - 1 - 4);
}

/// Codes of the problems inside the messages «Metric …: problem».
fn codes(e: &[Message]) -> Vec<&'static str> {
    e.iter()
        .map(|m| match m.param("problem") {
            Some(crate::message::Arg::Msg(p)) => p.code(),
            _ => m.code(),
        })
        .collect()
}

/// #214/AK1: Errors as a list, one per problem, with the name of the metric.
#[test]
#[allow(clippy::too_many_lines, reason = "test scenario: one flow with its data and checks")]
fn issue_214_ak1_errors_as_a_list() {
    use Quantity::*;
    use Reduce::*;
    let plan = calm(100_000.0);
    let sim = Simulator::new(&plan).unwrap();
    let none = (None, None);
    let metrics = vec![
        m(Total, AtEnd, win(Some("unbekannt"), None, none, None)).named("a"),
        m(Total, AtEnd, win(None, Some("never"), none, None)),
        Metric::new(Depleted, Any, Aggregate::Mean).real(),
        Metric::new(Total, AtEnd, Aggregate::Quantile { q: 1.5 }),
        Metric::new(
            Total,
            AtEnd,
            Aggregate::ConditionalMean {
                lowest: Some(0.1),
                highest: Some(0.1),
                condition: None,
            },
        ),
        Metric::new(
            Total,
            AtEnd,
            Aggregate::ConditionalMean {
                lowest: Some(0.0),
                highest: None,
                condition: None,
            },
        ),
        m(Total, AtEnd, win(None, None, none, Some(0))),
        m(Total, AtEnd, win(None, None, (Some(100.0), None), None)),
        m(Total, AtEnd, win(Some("2050-01"), Some("2040-01"), none, None)),
        m(Total, AtEnd, win(Some("afterSale"), None, none, None)),
        m(
            Total,
            AtEnd,
            win(Some("retire"), Some("end"), (Some(66.0), Some(90.0)), Some(3)),
        ),
    ];
    let e = Measurement::new(&plan, &sim, metrics.clone()).unwrap_err();
    assert_eq!(
        codes(&e),
        [
            "time_ref_unknown",
            "metric_point_invalid",
            "metric_real_not_amount",
            "metric_quantile_invalid",
            "metric_conditional_mean_invalid",
            "metric_conditional_mean_invalid",
            "metric_years_invalid",
            "metric_window_empty",
            "metric_window_empty",
            "metric_point_invalid",
        ]
    );
    assert!(e.iter().all(|m| m.code() == "metric_invalid"));
    let unknown = msg!(time_ref_unknown, reference = "unbekannt");
    assert_eq!(e[0].to_string(), format!("Metric a: {unknown}"));
    assert!(
        e[1].to_string()
            .starts_with("Metric #2: “never” is not a point in time"),
        "{}",
        e[1]
    );
    assert_eq!(
        e[2].to_string(),
        "Metric #3: “real” applies only to amounts, not to “depleted”"
    );
    // An empty window is allowed for the fixed metrics of the optimization.
    let empty = vec![m(Total, AtEnd, win(None, None, (Some(100.0), None), None))];
    assert!(Measurement::allowing_empty(&plan, &sim, empty).is_ok());
    // Without retirement
    let mut v = serde_json::to_value(&plan).unwrap();
    v["pension"]["pk"]["at"] = json!("never");
    let p: Plan = serde_json::from_value(v).unwrap();
    let s = Simulator::new(&p).unwrap();
    let e = Measurement::new(&p, &s, vec![m(Total, AtEnd, win(Some("retirement"), None, none, None))]).unwrap_err();
    assert_eq!(codes(&e), ["optimize_no_retirement"]);
}

#[test]
fn issue_214_ak1_parse_json_and_schema() {
    let ok = json!({"name": "Ruin bis 85", "quantity": "depleted", "window": {"toAge": 85.0}, "reduce": "any",
            "aggregate": {"kind": "probability"}});
    let list = json!([{"quantity": "consumption", "real": true, "window": {"from": "retirement", "years": 15},
            "reduce": "annualSums", "aggregate": {"kind": "quantile", "q": 0.1}},
            {"quantity": "atFloor", "reduce": "share", "condition": {"op": "gt", "value": 0},
             "aggregate": {"kind": "conditionalMean", "lowest": 0.1}}]);
    let metrics = parse(&[ok.clone(), list]).unwrap();
    assert_eq!(metrics.len(), 3);
    assert_eq!(metrics[0].window.to_age, Some(85.0));
    assert_eq!(metrics[1].window.years, Some(15));
    // Round trip: the definition in the result is the JSON given.
    assert_eq!(serde_json::to_value(&metrics[0]).unwrap(), ok);
    let e = parse(&[
        ok.clone(),
        json!({"quantity": "unbekannt", "reduce": "sum", "aggregate": {"kind": "mean"}}),
        json!([{"quantity": "total", "reduce": "sum", "aggregate": {"kind": "mean"}, "extra": 1}]),
    ])
    .unwrap_err();
    assert_eq!(e.len(), 2);
    assert!(
        e[0].to_string().starts_with("Metric #2: unknown variant `unbekannt`"),
        "{}",
        e[0]
    );
    assert!(
        e[1].to_string().starts_with("Metric #3: unknown field `extra`"),
        "{}",
        e[1]
    );
    let s = schema().to_string();
    for word in [
        "consumption",
        "atFloor",
        "annualSums",
        "shareOfStartLiquid",
        "conditionalMean",
        "toAge",
    ] {
        assert!(s.contains(word), "{word}");
    }
}

#[test]
fn issue_214_ak1_quantities() {
    let plan = calm(100_000.0);
    let sim = Simulator::new(&plan).unwrap();
    let path = crate::market::fixed_path(&sim.fixed, sim.start, sim.months());
    let res = sim.run(&path, true);
    let r = &res.records[0];
    let s = Summary::default();
    let all = schema()["definitions"]["Quantity"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|x| x["enum"].as_array().cloned().unwrap_or_default())
        .collect::<Vec<_>>();
    assert!(all.len() > 30, "{all:?}");
    for name in all {
        let q: Quantity = serde_json::from_value(name.clone()).unwrap();
        let x = q.of(r, &s);
        assert!(x.is_finite(), "{name}");
        assert_eq!(enum_name(&q), name.as_str().unwrap());
    }
    assert_eq!(Quantity::Total.of(r, &s), r.total);
    assert_eq!(
        Quantity::PlannedConsumption.of(r, &s),
        r.planned_spending + r.housing + r.pillar3a_in
    );
    // #271: the care home costs count like the housing costs
    let c = MonthRecord {
        planned_spending: 4000.0,
        housing: 500.0,
        care: 9000.0,
        ..Default::default()
    };
    assert_eq!(Quantity::PlannedConsumption.of(&c, &s), 13_500.0);
    assert!(Quantity::Total.is_amount() && !Quantity::Age.is_amount() && !Quantity::LumpSums.is_amount());
}
