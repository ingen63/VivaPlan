//! #106: options and output of the command `optimize`, without running the optimization itself.
use super::*;
use engine::optimize::Metrics;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn plan() -> Plan {
    serde_json::from_value(engine::api::example_plan()).unwrap()
}

fn metrics(ruin: f64) -> Metrics {
    Metrics {
        runs: 100,
        ruin,
        median: 100_000.0,
        p10: 80_000.0,
        volatility: 0.05,
        draw_rate: 0.04,
        emergency_share: 0.125,
        planned: 120_000.0,
        end_total: [1.0, 5.0, 50.0, 95.0, 99.0],
        floor_share: None,
    }
}

fn outcome(feasible: bool) -> Outcome {
    Outcome {
        strategy: engine::msg!(opt_strategy_guardrails),
        params: vec![
            ("rate".into(), engine::msg!(opt_param_initial_rate), 0.045, true),
            ("cashYears".into(), engine::msg!(opt_param_cash_years), 2.5, false),
        ],
        fixed: vec![],
        fitted: metrics(0.02),
        validated: metrics(0.03),
        feasible,
        evaluations: 10,
        patch: serde_json::json!({}),
        never_sell: false,
    }
}

#[test]
fn every_option_overrides_the_saved_settings() {
    let a = args(&[
        "p.vplan",
        "--max-ruin",
        "7,5%",
        "--goal",
        "2",
        "--min-consumption",
        "85",
        "--ruin-age",
        "90",
        "--weight-median",
        "0.6",
        "--vol-weight",
        "2",
        "--max-vol",
        "25",
        "--paths",
        "111",
        "--check-paths",
        "222",
        "--samples",
        "5",
        "--seed",
        "9",
        "--strategy",
        "standard,vpw",
    ]);
    let r = request_from(&plan(), &a).unwrap();
    assert!((r.max_ruin - 0.075).abs() < 1e-12);
    assert_eq!(r.goal, Goal::KeepProperty);
    assert!((r.min_consumption - 0.85).abs() < 1e-12);
    assert_eq!(r.ruin_age, Some(90.0));
    assert_eq!((r.weight_median, r.vol_weight), (0.6, 2.0));
    assert!((r.max_vol.unwrap() - 0.25).abs() < 1e-12);
    assert_eq!((r.paths, r.check_paths, r.samples, r.seed), (111, 222, 5, 9));
    assert_eq!(r.strategies, ["standard", "vpw"]);
}

#[test]
fn without_options_the_defaults_stay_and_bad_values_are_errors() {
    let r = request_from(&plan(), &args(&["p.vplan"])).unwrap();
    assert_eq!(r.goal, Goal::Consumption);
    assert_eq!(r.max_vol, None);
    let goal = request_from(&plan(), &args(&["p.vplan", "--goal", "3"])).unwrap_err();
    assert!(goal.to_string().contains("--goal"));
    let n = request_from(&plan(), &args(&["p.vplan", "--paths", "many"])).unwrap_err();
    assert_eq!(n.to_string(), "--paths: number expected");
    for g in ["1", "consumption"] {
        assert_eq!(
            request_from(&plan(), &args(&["p.vplan", "--goal", g])).unwrap().goal,
            Goal::Consumption
        );
    }
    for g in ["keepProperty", "keep-property"] {
        assert_eq!(
            request_from(&plan(), &args(&["p.vplan", "--goal", g])).unwrap().goal,
            Goal::KeepProperty
        );
    }
}

#[test]
fn metrics_line_shows_all_six_figures() {
    let l = metrics_line("Check", &metrics(0.02));
    assert!(l.starts_with("    Check"), "{l}");
    for part in [
        "Ruin   2.0 %",
        "Volatility   5.0 %",
        "Withdrawal rate  4.0 %",
        "Emergency sale 12.5 %",
    ] {
        assert!(l.contains(part), "{part} in {l}");
    }
    assert!(l.contains("Median") && l.contains("P10"));
}

#[test]
fn outcome_text_names_strategy_parameters_and_the_goal() {
    let consumption = request_from(&plan(), &args(&["p.vplan"])).unwrap().objective();
    let keep = request_from(&plan(), &args(&["p.vplan", "--goal", "2"]))
        .unwrap()
        .objective();
    let ok = outcome_text(&outcome(true), &consumption, PropertyMode::Planned, false);
    assert!(
        ok.starts_with("\nGuardrails\n    Initial rate 4.5 %, Bucket 1: cash 2.5\n"),
        "{ok}"
    );
    assert!(ok.contains("Optimization") && ok.contains("Check"));
    assert!(ok.contains("Goal (check): ") && ok.ends_with(" per year"), "{ok}");
    assert!(!ok.contains("NOT"));
    let bad = outcome_text(&outcome(false), &consumption, PropertyMode::Planned, false);
    assert!(bad.starts_with("\nGuardrails  – ruin limit NOT met\n"), "{bad}");
    let bad_keep = outcome_text(&outcome(false), &keep, PropertyMode::Planned, false);
    assert!(bad_keep.contains("constraints NOT met"), "{bad_keep}");
    assert!(
        bad_keep.ends_with("unplanned property sale in 12.5 % of the runs"),
        "{bad_keep}"
    );
    // without a violated constraint, goal 2 shows no warning
    assert!(!outcome_text(&outcome(true), &keep, PropertyMode::Planned, false).contains("NOT"));
}

// #197/AK4: options --compare and --property, output of the comparison
#[test]
fn issue_197_ak4_compare_and_property_options() {
    let r = request_from(&plan(), &args(&["p.vplan"])).unwrap();
    assert!(!r.compare);
    assert_eq!(r.property, PropertyMode::Planned);
    let r = request_from(&plan(), &args(&["--compare", "p.vplan", "--property", "both"])).unwrap();
    assert!(r.compare);
    assert_eq!(r.property, PropertyMode::Both);
    for (v, m) in [
        ("planned", PropertyMode::Planned),
        ("never-sell", PropertyMode::NeverSell),
        ("neverSell", PropertyMode::NeverSell),
    ] {
        assert_eq!(
            request_from(&plan(), &args(&["p.vplan", "--property", v]))
                .unwrap()
                .property,
            m
        );
    }
    let e = request_from(&plan(), &args(&["p.vplan", "--property", "sometimes"])).unwrap_err();
    assert!(e.to_string().starts_with("--property:"), "{e}");
    // --compare takes no value: the file after it is still the project file
    let a = args(&["--compare", "p.vplan"]);
    assert_eq!(crate::positional(&a).map(String::as_str), Some("p.vplan"));
}

#[test]
fn issue_197_ak4_output_shows_end_wealth_and_variant() {
    let l = end_line(&metrics(0.02));
    assert!(l.starts_with("    End wealth"), "{l}");
    for p in ["1 % ", "5 % ", "50 % ", "95 % ", "99 % "] {
        assert!(l.contains(p), "{p} in {l}");
    }
    let mut o = outcome(true);
    assert_eq!(outcome_name(&o, PropertyMode::Planned), "Guardrails");
    assert_eq!(outcome_name(&o, PropertyMode::Both), "Guardrails (as planned)");
    o.never_sell = true;
    assert_eq!(
        outcome_name(&o, PropertyMode::NeverSell),
        "Guardrails (never sell properties)"
    );
    // comparison: one line with the plan values, the fixed values as parameters
    o.fixed = vec![("rate".into(), engine::msg!(opt_param_initial_rate), 0.05, true)];
    let obj = request_from(&plan(), &args(&["p.vplan"])).unwrap().objective();
    let t = outcome_text(&o, &obj, PropertyMode::Both, true);
    assert!(t.contains("Initial rate 5.0 %"), "{t}");
    assert!(t.contains("Plan values") && !t.contains("Optimization"), "{t}");
    assert!(t.contains("End wealth"), "{t}");
}

#[test]
fn issue_205_ak1_ak2_ak3_floor_line_with_share_and_hint() {
    let mut m = metrics(0.02);
    // AK3: without a floor «–» and no hint
    assert_eq!(floor_line(&m), "    At floor     –");
    // AK1: share without hint below 50 %
    m.floor_share = Some(0.25);
    let l = floor_line(&m);
    assert!(
        l.contains("25.0 % of the months from retirement") && !l.contains("mostly"),
        "{l}"
    );
    // AK2: hint from 50 %
    m.floor_share = Some(0.5);
    let l = floor_line(&m);
    assert!(
        l.contains("50.0 %") && l.contains("the floor mostly sets the spending"),
        "{l}"
    );
    // in the text of a strategy (comparison and optimization)
    let mut o = outcome(true);
    o.validated.floor_share = Some(1.0);
    let obj = request_from(&plan(), &args(&["p.vplan"])).unwrap().objective();
    for compare in [true, false] {
        let t = outcome_text(&o, &obj, PropertyMode::Planned, compare);
        assert!(t.contains("At floor     100.0 %") && t.contains("little effect"), "{t}");
    }
}
