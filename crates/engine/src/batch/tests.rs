use super::*;
use crate::sim::Summary;

// ---- #215 ----

fn parametric(paths: usize, seed: u64, spending_factor: f64) -> Plan {
    let mut v = crate::api::example_plan();
    v["returns"]["source"] = serde_json::json!("parametric");
    v["returns"]["parametric"] = serde_json::json!({"paths": paths, "seed": seed, "mu": 0.05, "sigma": 0.12, "df": 0});
    v["flows"]["spendingFactor"] = serde_json::json!(spending_factor);
    serde_json::from_value(v).unwrap()
}

/// Bit for bit equal paths.
fn same(a: &Paths, b: &Paths) -> bool {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    a.len() == b.len()
        && (0..a.len()).all(|i| {
            let (p, q) = (a.get(i), b.get(i));
            p.label == q.label
                && [
                    (&p.stocks, &q.stocks),
                    (&p.bonds, &q.bonds),
                    (&p.inflation, &q.inflation),
                ]
                .into_iter()
                .chain([
                    (&p.saron, &q.saron),
                    (&p.yield10, &q.yield10),
                    (&p.pre_stocks, &q.pre_stocks),
                ])
                .all(|(x, y)| bits(x) == bits(y))
        })
}

/// #215/AK1: A second variant with the same path inputs (only the spending differs) uses the kept paths; other
/// inputs (seed) generate new ones. The kept paths are those generated while computing.
#[test]
fn issue_215_ak1_cache_generates_paths_once_per_inputs() {
    let mut cache = PathCache::default();
    let (a, b, c) = (parametric(4, 1, 1.0), parametric(4, 1, 1.2), parametric(4, 2, 1.0));
    for (plan, generated) in [(&a, 1), (&b, 1), (&a, 1), (&c, 2), (&a, 3)] {
        let sim = Simulator::new(plan).unwrap();
        let paths = cache.paths(path_source(plan, &sim, None).unwrap());
        assert!(matches!(paths, Paths::Shared(_)));
        assert!(same(&paths, &path_source(plan, &sim, None).unwrap()));
        drop(paths);
        assert_eq!(cache.generated, generated);
    }
    // Fixed paths are not generated per run and pass through unchanged.
    let mut fixed = parametric(4, 1, 1.0);
    fixed.returns.source = ReturnSource::Fixed;
    let sim = Simulator::new(&fixed).unwrap();
    assert!(matches!(
        cache.paths(path_source(&fixed, &sim, None).unwrap()),
        Paths::List(_)
    ));
    assert_eq!(cache.generated, 3);
}

/// #215/AK5: Above the limit nothing is kept: the paths are generated while computing, and earlier kept paths
/// are released.
#[test]
fn issue_215_ak5_cache_respects_the_limit() {
    assert_eq!(PATH_CACHE_BYTES, 512 << 20);
    let plan = parametric(4, 1, 1.0);
    let sim = Simulator::new(&plan).unwrap();
    let bytes = path_bytes(4, sim.months());
    assert_eq!(
        bytes,
        4 * ((5 * sim.months() + market::PRE_MONTHS) * 8 + std::mem::size_of::<MarketPath>())
    );
    assert_eq!(path_bytes(usize::MAX, 1), usize::MAX);
    let mut cache = PathCache::with_limit(bytes);
    assert!(matches!(
        cache.paths(path_source(&plan, &sim, None).unwrap()),
        Paths::Shared(_)
    ));
    cache.limit = bytes - 1;
    let other = parametric(4, 2, 1.0);
    let other_sim = sim_of(&other);
    let paths = cache.paths(path_source(&other, &other_sim, None).unwrap());
    assert!(matches!(paths, Paths::Parametric(_)));
    drop(paths);
    assert!(cache.key.is_none() && cache.paths.is_empty());
}

fn sim_of(plan: &Plan) -> Simulator {
    Simulator::new(plan).unwrap()
}

/// #215/AK2, AK5: `prepare` keeps the paths within the budget and reduces it by their memory; above it the paths
/// stay a generator and the budget unchanged.
#[test]
fn issue_215_ak2_prepare_keeps_paths_within_the_budget() {
    let plan = parametric(3, 1, 1.0);
    let sim = sim_of(&plan);
    let bytes = path_bytes(3, sim.months());
    let mut budget = bytes + 5;
    let kept = prepare(path_source(&plan, &sim, None).unwrap(), &mut budget);
    assert!(matches!(kept, Paths::List(_)));
    assert!(same(&kept, &path_source(&plan, &sim, None).unwrap()));
    assert_eq!(budget, 5);
    // Exactly at the limit the paths are still kept.
    let mut budget = bytes;
    assert!(matches!(
        prepare(path_source(&plan, &sim, None).unwrap(), &mut budget),
        Paths::List(_)
    ));
    assert_eq!(budget, 0);
    let mut budget = bytes - 1;
    assert!(matches!(
        prepare(path_source(&plan, &sim, None).unwrap(), &mut budget),
        Paths::Parametric(_)
    ));
    assert_eq!(budget, bytes - 1);
    let mut fixed = plan.clone();
    fixed.returns.source = ReturnSource::Fixed;
    let mut budget = 0;
    assert!(matches!(
        prepare(path_source(&fixed, &sim_of(&fixed), None).unwrap(), &mut budget),
        Paths::List(_)
    ));
}

fn result(f: impl FnOnce(&mut Summary)) -> SimResult {
    let mut summary = Summary::default();
    f(&mut summary);
    SimResult {
        label: crate::message::Message::default(),
        summary,
        events: vec![],
        renewals: vec![],
        property_events: vec![],
        bucket_refills: vec![],
        records: vec![],
        pillar3a: vec![],
        wealth_tax: vec![],
    }
}

// #249, #139/AK4: A run of many does not keep the taxable wealth per tax year (preview only).
#[test]
fn issue_249_summary_only_drops_wealth_tax() {
    let mut r = result(|_| {});
    r.wealth_tax = vec![crate::sim::WealthTaxYear {
        year: 2030,
        liquid: 1.0,
        properties: vec![],
        ongoing: 0.0,
        one_off: 0.0,
        taxable: 1.0,
    }];
    assert!(summary_only(r).wealth_tax.is_empty());
}

// #376/AK1: nor the monthly pillar 3a balances and payouts per account (preview only).
#[test]
fn issue_376_ak1_summary_only_drops_pillar3a() {
    let mut r = result(|_| {});
    r.pillar3a = vec![crate::sim::Pillar3aView {
        balances: vec![1.0; 360],
        ..Default::default()
    }];
    assert!(summary_only(r).pillar3a.is_empty());
}

// #40: Number of paths between 1 and 1'000'000 (limits included); `is_empty` follows the length.
#[test]
fn path_count_limits() {
    let mut v: serde_json::Value = serde_json::from_str(include_str!("../../assets/new.vplan")).unwrap();
    v["returns"]["source"] = serde_json::json!("parametric");
    let source = |v: &serde_json::Value, n: usize| {
        let mut v = v.clone();
        v["returns"]["parametric"] = serde_json::json!({"paths": n, "mu": 0.07, "sigma": 0.15, "df": 6});
        let plan: Plan = serde_json::from_value(v).unwrap();
        // `Simulator::new` already rejects invalid path counts; here the limit is checked in `path_source`.
        let mut ok = plan.clone();
        ok.returns.parametric = None;
        let sim = Simulator::new(&ok).unwrap();
        path_source(&plan, &sim, None).map(|p| (p.len(), p.is_empty()))
    };
    assert!(source(&v, 0).is_err());
    assert_eq!(source(&v, 1).unwrap(), (1, false));
    assert_eq!(source(&v, 1_000_000).unwrap(), (1_000_000, false));
    assert!(source(&v, 1_000_001).is_err());
    assert!(Paths::List(vec![]).is_empty());
}

#[test]
fn summary_of_no_runs_and_counters() {
    let s = summarize(&[]);
    assert_eq!((s.runs, s.success_rate, s.percentiles.len()), (0, 0.0, 0));

    let runs = vec![
        result(|s| s.lump_sums = 2),
        result(|s| s.affordability_sales = 1),
        result(|s| {
            s.emergency_sales = 3;
            s.affordability_sales = 1;
        }),
        result(|s| s.unaffordable_renewals = 2),
        result(|_| {}),
    ];
    let s = summarize(&runs);
    assert_eq!(
        (s.lump_sum_runs, s.affordability_sale_runs, s.emergency_sale_runs),
        (1, 2, 1)
    );
    // #199/AK2: runs with at least one renewal kept only because of «Immobilien nie verkaufen».
    assert_eq!(s.unaffordable_renewal_runs, 1);
    assert_eq!(s.success_rate, 1.0);
    assert_eq!(s.percentiles.len(), 10);
}

// #265/AK1: Invented runs whose nominal and real order differ (high inflation: nominally high, really low). In the
// real order the real end wealth ascends, in the nominal order the nominal one; label, index, both end wealths and
// the events belong to the same run.
#[test]
fn issue_265_ak1_percentiles_in_nominal_and_real_order() {
    // (nominal, real, emergency sales): nominal order 0..9, real order reversed for the high-inflation runs
    let runs: Vec<SimResult> = (0..10)
        .map(|k| {
            let mut r = result(|s| {
                s.end_total = 100.0 * (k + 1) as f64;
                s.end_total_real = if k % 2 == 0 {
                    1000.0 - 10.0 * k as f64
                } else {
                    5.0 * k as f64
                };
                s.emergency_sales = k;
                s.depleted = (k == 3).then(|| YearMonth::new(2040, 1));
            });
            r.label = crate::msg!(raw_error, detail = format!("run {k}"));
            r
        })
        .collect();
    let s = summarize(&runs);
    assert_eq!(s.percentiles_real.len(), s.percentiles.len());
    let ascending = |v: Vec<f64>| v.windows(2).all(|w| w[0] <= w[1]);
    assert!(ascending(s.percentiles.iter().map(|p| p.end_total).collect()));
    assert!(ascending(
        s.percentiles_real.iter().map(|p| p.end_total_real.unwrap()).collect()
    ));
    // The orders differ: the nominal order does not ascend in real terms, the real one not nominally.
    assert!(!ascending(
        s.percentiles.iter().map(|p| p.end_total_real.unwrap()).collect()
    ));
    assert!(!ascending(s.percentiles_real.iter().map(|p| p.end_total).collect()));
    for p in s.percentiles.iter().chain(&s.percentiles_real) {
        let run = &runs[p.index];
        assert_eq!(p.label, run.label);
        assert_eq!(
            (p.end_total, p.end_total_real),
            (run.summary.end_total, Some(run.summary.end_total_real))
        );
        assert_eq!(
            (p.emergency_sales, p.depleted),
            (run.summary.emergency_sales, run.summary.depleted)
        );
    }
    // Worst run of each order: nominal run 0, real run 1 (real 5).
    assert_eq!((s.percentiles[0].index, s.percentiles_real[0].index), (0, 1));
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(json["percentilesReal"].as_array().unwrap().len(), 10);
    assert!(serde_json::to_value(summarize(&[]))
        .unwrap()
        .get("percentilesReal")
        .is_none());
}

// #135/AK1: Bands with 0, 1 and 2 runs. Without runs all values are 0 (previously a panic from `len() - 1`).
// With 2 runs [1, 3]: index = round(p × 1), so up to p25 the first, from p50 the second run (round(0.5) = 1).
#[test]
fn issue_135_ak1_bands_with_zero_one_and_two_runs() {
    let months = vec![YearMonth::new(2030, 1), YearMonth::new(2030, 2)];
    let b = Bands::from_columns(months.clone(), &[]);
    for v in [&b.min, &b.p1, &b.p5, &b.p25, &b.p50, &b.p75, &b.p95, &b.p99] {
        assert_eq!(v, &vec![0.0, 0.0]);
    }
    assert_eq!(b.months, months);

    let b = Bands::from_columns(months.clone(), &[vec![1.0, 2.0]]);
    for v in [&b.min, &b.p1, &b.p5, &b.p25, &b.p50, &b.p75, &b.p95, &b.p99] {
        assert_eq!(v, &vec![1.0, 2.0]);
    }

    let b = Bands::from_columns(months, &[vec![3.0, 4.0], vec![1.0, 5.0]]);
    assert_eq!(b.min, vec![1.0, 4.0]);
    assert_eq!((b.p1[0], b.p5[0], b.p25[0]), (1.0, 1.0, 1.0));
    assert_eq!((b.p50[0], b.p75[0], b.p95[0], b.p99[0]), (3.0, 3.0, 3.0, 3.0));
    assert_eq!((b.p25[1], b.p50[1]), (4.0, 5.0));
}

#[test]
fn histogram_edge_cases() {
    assert!(Histogram::of(&[1.0, 2.0], 0).is_none());
    assert!(Histogram::of(&[], 3).is_none());
    assert!(Histogram::of(&[f64::NAN], 3).is_none());
    // All values equal: class width 1.
    let h = Histogram::of(&[5.0, 5.0], 2).unwrap();
    assert_eq!(h.edges, vec![5.0, 6.0, 7.0]);
    assert_eq!(h.counts, vec![2, 0]);
    let h = Histogram::of(&[0.0, 1.0, 2.0, 3.0, 4.0], 2).unwrap();
    assert_eq!(h.edges, vec![0.0, 2.0, 4.0]);
    assert_eq!(h.counts, vec![2, 3]);
}
