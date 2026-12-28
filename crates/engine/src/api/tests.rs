use super::*;
use serde_json::json;

fn example() -> Value {
    serde_json::from_str(include_str!("../../assets/new.vplan")).unwrap()
}

/// #279/AK4: With fewer than 10 years of inflation from the first year of the settings the parametric run stops
/// with an error at the setting; AK7: the historical sources do not depend on it.
// slow: runs of the example plan with several return sources
#[test]
fn issue_279_ak4_ak7_too_few_years_stop_only_the_parametric_model() {
    let mut v = example();
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"]["paths"] = json!(10);
    v["limits"] = json!({ "inflationFrom": 2100 });
    let out = run(&v, Path::new("."), None);
    assert!(out.batch.is_none() && out.single.is_none());
    let e = out.error.unwrap();
    assert_eq!(e.code(), "inflation_from_too_few", "{e}");
    assert!(e.contains("from 2100 (settings)"), "{e}");
    let i = out.issues.iter().find(|i| i.message == e).unwrap();
    assert_eq!(
        (i.severity, i.field.as_deref()),
        (Severity::Error, Some("limits.inflationFrom"))
    );
    // A year before the series and the default compute
    for from in [json!(1800), json!(null)] {
        v["limits"] = json!({ "inflationFrom": from });
        if from.is_null() {
            v.as_object_mut().unwrap().remove("limits");
        }
        let out = run(&v, Path::new("."), None);
        assert!(out.error.is_none() && out.batch.is_some(), "{:?}", out.error);
    }
    // AK7: historical sources ignore the setting
    v["limits"] = json!({ "inflationFrom": 2100 });
    for (src, k) in [
        ("historical", "single"),
        ("rolling", "batch"),
        ("bootstrap", "batch"),
        ("fixed", "single"),
    ] {
        let mut w = v.clone();
        w["returns"]["source"] = json!(src);
        w["returns"]["bootstrap"]["paths"] = json!(10);
        let with = serde_json::to_value(run(&w, Path::new("."), None)).unwrap();
        w.as_object_mut().unwrap().remove("limits");
        let without = serde_json::to_value(run(&w, Path::new("."), None)).unwrap();
        assert!(
            with["error"].is_null() && !with[k].is_null(),
            "{src}: {}",
            with["error"]
        );
        assert_eq!(with[k], without[k], "{src}");
    }
}

/// #279/AK2: The preview of the parametric model shows the inflation from the first year of the settings.
// slow: preview of the example plan twice
#[test]
fn issue_279_ak2_preview_inflation_from_the_first_year() {
    let mut v = example();
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"]["paths"] = json!(10);
    let p: Plan = serde_json::from_value(v.clone()).unwrap();
    let ds = batch::returns_series(&p, Path::new("."), None).unwrap().unwrap();
    let y = crate::calibrate::yearly(&ds);
    let want = |from| crate::calibrate::joint(&y, from).unwrap().inflation_mean;
    let shown = |v: &Value| preview(v, Path::new("."), None).basis.unwrap().to_string();
    let default = shown(&v);
    v["limits"] = json!({ "inflationFrom": 1800 });
    let whole = shown(&v);
    assert_ne!(default, whole);
    let pct = |x: f64| format!("inflation {:.1} %", x * 100.0);
    assert!(default.contains(&pct(want(1950))), "{default}");
    assert!(whole.contains(&pct(want(1800))), "{whole}");
}

/// #162/AK1: The temporary file is in the folder of the target file (otherwise the replacement would not be atomic and would fail
/// between two disks); without a folder in the path, in the working directory.
#[test]
fn issue_162_ak1_temporary_file_lies_next_to_the_target() {
    let pid = std::process::id();
    let dir = std::env::temp_dir().join("ordner");
    assert_eq!(
        temp_path(&dir.join("planung.vplan")),
        dir.join(format!(".planung.vplan.{pid}.tmp"))
    );
    assert_eq!(
        temp_path(Path::new("planung.vplan")),
        Path::new(".").join(format!(".planung.vplan.{pid}.tmp"))
    );
}

// #40: Preview with the parametric model: expected geometric stock return exp(μ − σ²/2 + λ·μJ) − 1.
// slow: preview of the example plan for each return source
#[test]
fn preview_basis_for_each_source() {
    let mut v = example();
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"] =
        json!({"paths": 10, "mu": 0.08, "sigma": 0.2, "df": 6, "jumpLambda": 0.5, "jumpMu": -0.1});
    // 0.08 − 0.02 − 0.05 = 0.01 ⇒ e^0.01 − 1 ≈ 1.005 %
    let out = preview(&v, Path::new("."), None);
    // #101: with an investment strategy also the means of bonds and inflation of the series
    let basis = out.basis.unwrap();
    assert!(
            basis.starts_with("Preview with the model's expected stock return (1.0 % per year) and the averages of the time series: bonds "),
            "{basis}"
        );
    v["returns"]["parametric"]["mu"] = json!(0.16);
    let out = preview(&v, Path::new("."), None);
    assert!(out.basis.unwrap().contains("(9.4 % per year)"));
    // Without a series only the stock return
    let mut w = v.clone();
    w["returns"]["strategy"]["stocks"] = json!("worldCustom");
    w["returns"]["strategy"]["weights"] = json!({"ch": 1.0, "usa": 1.0, "eu": 0.0, "apac": 0.0});
    let out = preview(&w, Path::new("."), None);
    assert_eq!(
        out.basis.as_deref(),
        Some("Preview with the model's expected stock return (9.4 % per year).")
    );
    // #100: with «auto» the suggested values of the stock index instead of the saved ones
    v["returns"]["parametric"]["auto"] = json!(true);
    let out = preview(&v, Path::new("."), None);
    assert!(!out.basis.unwrap().contains("(9.4 % per year)"));

    // Fixed returns: no information, even if a series is still entered.
    let mut v = example();
    v["returns"]["source"] = json!("fixed");
    v["returns"]["series"] = json!("library:Shiller CHF.csv");
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    assert_eq!(preview(&v, Path::new("."), Some(&lib)).basis, None);
}

#[test]
fn strategies_for_the_optimization() {
    let p = opt_params(&example());
    assert!(!p.is_empty());
    assert_eq!(p.len(), crate::optimize::catalog(&example()).len());
}

#[test]
fn currency_warning_only_for_other_currencies() {
    let mut ds = DataSet {
        name: "Reihe".into(),
        ..Default::default()
    };
    assert!(currency_issue(&ds, "CHF").is_none());
    ds.meta.currency = Some("chf".into());
    assert!(currency_issue(&ds, "CHF").is_none());
    ds.meta.currency = Some("USD".into());
    let i = currency_issue(&ds, "CHF").unwrap();
    assert_eq!(i.severity, Severity::Warning);
    assert!(i.message.contains("“Reihe” is in USD"), "{}", i.message);
}

// Progress: runs of the plan plus runs of all variations; measured time in milliseconds.
#[test]
fn progress_total_and_elapsed_time() {
    let mut v = example();
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"] = json!({"paths": 3, "mu": 0.07, "sigma": 0.15, "df": 6});
    v["scenarios"] = json!({"sweeps": [{"param": "wealth.stockShare", "from": 0.4, "to": 0.6, "step": 0.2}]});
    let out = run(&v, Path::new("."), None);
    assert!(out.error.is_none(), "{:?}", out.error);
    assert_eq!(out.scenarios.as_ref().unwrap().results.len(), 2);
    assert_eq!(crate::progress::snapshot().total, 3 + 2 * 3);
    assert!(out.batch.is_some());
    assert!(out.elapsed_ms > 0.01 && out.elapsed_ms < 900.0, "{}", out.elapsed_ms);

    let mut v = example();
    v["returns"]["source"] = json!("fixed");
    let out = run(&v, Path::new("."), None);
    assert!(out.single.is_some());
    assert!(out.elapsed_ms > 0.01 && out.elapsed_ms < 900.0, "{}", out.elapsed_ms);
}

// Measurement: at least 2000 runs; conversion to microseconds.
#[test]
fn bench_run_counts_and_units() {
    assert_eq!(bench_runs(1), (2000, 2000));
    assert_eq!(bench_runs(3), (667, 2001));
    assert_eq!(bench_runs(1000), (2, 2000));
    assert_eq!(bench_runs(5000), (1, 5000));
    assert_eq!(micros_each(0.5, 1000), 500.0);
}

// Runs take time (microseconds per run > 0), with one and with many paths; the number of paths is fixed only
// with «rolling».
// slow: performance measurement with one and with many paths
#[test]
fn bench_measures_runs() {
    let mut v = example();
    v["returns"]["source"] = json!("fixed");
    let b = bench(&v, Path::new("."), None).unwrap();
    assert_eq!(b.fixed_paths, None);
    assert!(b.us_per_run > 0.05 && b.us_per_run.is_finite(), "{b:?}");
    let single = b.us_per_run;
    v["returns"]["source"] = json!("rolling");
    v["returns"]["series"] = json!("library:Shiller CHF.csv");
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let b = bench(&v, Path::new("."), Some(&lib)).unwrap();
    assert!(b.fixed_paths.is_some_and(|n| n > 100), "{b:?}");
    // Same plan, runs of the same length: per run about as much time as with one path (generous limit)
    assert!(b.us_per_run > 0.2 * single, "{b:?}, ein Pfad {single}");
}

/// #207/AK6: path and type are checked by the engine interface; the command line only passes the texts on.
#[test]
fn issue_207_ak6_engine_checks_path_and_type() {
    let plan = example_plan();
    let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let e = set_fields(
        &plan,
        &list(&["wealth.stockShare=0.5", "wealth.nope=1", "wealth.cash=true"]),
    )
    .unwrap_err();
    assert_eq!(
        e.iter().map(Message::code).collect::<Vec<_>>(),
        ["field_path_unknown", "field_type_wrong"]
    );
    let v = set_fields(&plan, &list(&["wealth.stockShare@retire=0.5"])).unwrap();
    assert_eq!(diff_plans(&plan, &v).len(), 3);
    assert!(validate_report(&v).valid);
    let r = run_report(&v, Path::new("."), None);
    assert!(r.error.is_none() && r.single.is_some());
}

/// #273/AK1: new plans carry the flag of the default tax value (not the share: it comes from the engine at run
/// time and reaches the user interface with `tax_locations`); the example plan keeps the market value (#44).
#[test]
fn issue_273_ak1_new_plans_use_the_default_tax_value() {
    let p = blank_plan(YearMonth::new(2030, 1));
    assert_eq!(p["realestate"]["defaultTaxValue"], json!(true));
    assert!(example_plan()["realestate"].get("defaultTaxValue").is_none());
    let plan = parse(&p).expect("blank plan readable");
    assert!(plan.realestate.default_tax_value);
    assert_eq!(tax_locations().tax_value_default, crate::model::DEFAULT_TAX_VALUE_RATE);
}

/// #269/AK1: the empty plan of the engine: start month, one person without a name 60 years before the start, no
/// amounts, no partner, properties, pillar 3a, variations or optimization; the rest from the example plan.
#[test]
fn issue_269_ak1_blank_plan_is_empty_and_starts_in_the_given_month() {
    let p = blank_plan(YearMonth::new(2030, 1));
    let ex = example_plan();
    blank_household_and_milestones(&p, &ex);
    blank_amounts_and_pension(&p, &ex);
    blank_flows_and_taxes(&p, &ex);
    blank_wealth_properties_returns_and_withdrawal(&p, &ex);
    blank_plan_reads_with_two_errors(&p);
    assert_eq!(
        blank_plan(YearMonth::new(2026, 12))["household"]["persons"][0]["birth"],
        "1966-12"
    );
}

/// #269/AK1: person, milestones and project of the empty plan.
fn blank_household_and_milestones(p: &Value, ex: &Value) {
    assert_eq!(
        p["household"],
        json!({ "persons": [{ "id": "A", "name": "", "birth": "1970-01" }] })
    );
    assert_eq!(
        p["milestones"][0],
        json!({ "id": "start", "kind": "date", "date": "2030-01", "fixed": true })
    );
    let ms: Vec<_> = p["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (m["id"].clone(), m["years"].clone()))
        .collect();
    assert_eq!(
        ms,
        [
            (json!("start"), Value::Null),
            (json!("retire"), json!(65)),
            (json!("ahv"), json!(65)),
            (json!("end"), json!(95))
        ]
    );
    assert_eq!(p["project"]["name"], "");
    assert_eq!(p["project"]["currency"], ex["project"]["currency"]);
    assert!(p.get("partner").is_none() && p.get("optimization").is_none());
    assert_eq!(p["pillar3a"], json!([]));
}

/// #269/AK1: no amounts; pension fund and AHV at their milestones.
fn blank_amounts_and_pension(p: &Value, ex: &Value) {
    for path in [
        "/wealth/stocks",
        "/wealth/bonds",
        "/wealth/cash",
        "/pension/pk/capital",
        "/pension/pk/lumpsum",
        "/pension/ahv/monthly",
        "/flows/income/value",
        "/flows/spending/value",
    ] {
        assert_eq!(p.pointer(path), Some(&json!(0)), "{path}");
    }
    assert_eq!(p["pension"]["pk"]["at"], "retire");
    assert_eq!(
        p["pension"]["pk"]["interest"],
        json!({ "mode": "const", "value": 0.02 })
    );
    assert_eq!(p["pension"]["pk"]["conversion"], ex["pension"]["pk"]["conversion"]);
    assert_eq!(p["pension"]["ahv"]["at"], "ahv");
    assert_eq!(p["pension"]["ahv"]["indexed"], ex["pension"]["ahv"]["indexed"]);
}

/// #269/AK1: flows and taxes of the empty plan.
fn blank_flows_and_taxes(p: &Value, ex: &Value) {
    assert_eq!(p["flows"]["extras"], json!([]));
    // #306/AK6: no exception from inflation (no flag, the marker of the example)
    assert_eq!(p["indexedByDefault"], true);
    assert_eq!(p["flows"].get("incomeIndexed"), None);
    assert_eq!(p["taxes"].get("indexed"), None);
    for k in ["incomeEndsAtRetirement", "spendingIncludesHousing", "amortExcluded"] {
        assert_eq!(p["flows"][k], true, "{k}");
    }
    assert_eq!(p["taxes"]["deductPillar3a"], true);
    assert_eq!(p["taxes"]["deductions"][1]["from"], "retire");
    assert_eq!(p["taxes"]["income"], ex["taxes"]["income"]);
}

/// #269/AK1: wealth, properties, variations, returns and withdrawal of the empty plan.
fn blank_wealth_properties_returns_and_withdrawal(p: &Value, ex: &Value) {
    assert_eq!(p["wealth"]["stockShare"], ex["wealth"]["stockShare"]);
    assert_eq!(p["realestate"]["properties"], json!([]));
    assert_eq!(p["realestate"]["emergencyMonths"], ex["realestate"]["emergencyMonths"]);
    assert_eq!(p["scenarios"]["sweeps"], json!([]));
    assert_eq!(p["returns"], ex["returns"]);
    assert_eq!(p["withdrawal"], ex["withdrawal"]);
}

/// #269/AK1: a plan the engine reads with the expected errors.
fn blank_plan_reads_with_two_errors(p: &Value) {
    // a plan the engine reads; the only errors are the missing name of the person and (#272/AK4) municipality
    assert!(parse(p).is_ok());
    let errors: Vec<_> = validate(p)
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| i.field)
        .collect();
    assert_eq!(
        errors,
        [
            Some("household.persons.0.name".to_string()),
            Some("taxes.location.municipality".to_string())
        ]
    );
}

/// #269: month of a day since 1970 (leap years, turn of the year and century) and the current month.
#[test]
fn issue_269_month_of_day_and_current_month() {
    for (days, y, m) in [
        (0, 1970, 1),
        (30, 1970, 1),
        (31, 1970, 2),
        (59, 1970, 3),
        (365, 1971, 1),
        (11_016, 2000, 2),
        (11_017, 2000, 3),
        (20_512, 2026, 2),
        (20_513, 2026, 3),
        (20_453, 2025, 12),
        (20_454, 2026, 1),
        (-1, 1969, 12),
        (47_540, 2100, 2),
        (47_541, 2100, 3),
    ] {
        assert_eq!(month_of_day(days), YearMonth::new(y, m), "{days}");
    }
    assert_eq!(month_of_secs(1_764_547_199), YearMonth::new(2025, 11));
    assert_eq!(month_of_secs(1_764_547_200), YearMonth::new(2025, 12));
    let now = current_month();
    assert!(now >= YearMonth::new(2026, 1) && now < YearMonth::new(2200, 1), "{now}");
}

// #396/AK1, AK2: the preview carries the amortization plan per property (one list of periods per tranche) and the
// housing share contained in the entered living costs, which the sim deducts in the start month.
#[test]
fn issue_396_preview_mortgages_and_housing_share() {
    let v = example_plan();
    let out = preview(&v, Path::new("."), None);
    let props = v["realestate"]["properties"].as_array().unwrap();
    assert_eq!(out.mortgages.len(), props.len());
    for (m, p) in out.mortgages.iter().zip(props) {
        let n = p["mortgage"]["tranches"].as_array().map_or(0, Vec::len);
        assert_eq!(m.tranches.len(), n, "{}", p["name"]);
    }
    assert!(out.mortgages.iter().any(|m| m.interest_monthly > 0.0));
    let plan = parse(&v).unwrap();
    let r = crate::resolve::Resolver::new(&plan).unwrap();
    let share = out.housing_share.unwrap();
    assert!(
        (share - crate::housing::start_housing(&plan, &r)).abs() < 1e-6,
        "{share}"
    );
    let mut w = v.clone();
    w["flows"]["spendingIncludesHousing"] = json!(false);
    assert_eq!(preview(&w, Path::new("."), None).housing_share, Some(0.0));
    let bad = preview(&json!({ "project": 1 }), Path::new("."), None);
    assert!(bad.mortgages.is_empty() && bad.housing_share.is_none());
}

// #396/AK3: the defaults of the settings and of the results of the optimization come from the engine, in the form the
// user interface reads (camelCase, shares as fractions).
#[test]
fn issue_396_ak3_defaults() {
    let d = serde_json::to_value(defaults()).unwrap();
    assert_eq!(d["limits"]["ahvMin"], json!(63.0));
    assert_eq!(d["limits"]["pillar3aMaxLarge"], json!(36288.0));
    assert_eq!(d["limits"]["inflationFrom"], json!(1950.0));
    assert_eq!(d["affordability"]["maxLoanToValue"], json!(0.8));
    assert_eq!(
        d["affordability"]["saronMargin"],
        json!(crate::model::DEFAULT_SARON_MARGIN)
    );
    assert_eq!(d["affordability"]["wealthDrawdown"], json!(false));
    assert_eq!(d["affordability"]["wealthContribution"], json!(0.03));
    assert_eq!(d["endPercents"], json!([1, 5, 50, 95, 99]));
    assert_eq!(d["floorHintShare"], json!(0.5));
    let via = crate::dispatch::call("defaults", &json!({}), Path::new("."), Path::new(".")).unwrap();
    assert_eq!(via, d);
}

/// #496/AK3: The answer names the folder of the data library; without a folder it is empty and the series are the same.
#[test]
fn issue_496_ak3_library_list_names_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let with = library_list(dir.path()).unwrap();
    let without = library_list(Path::new(library::NO_FOLDER)).unwrap();
    assert_eq!(with.dir, dir.path().to_string_lossy());
    assert_eq!(without.dir, "");
    let files = |l: &LibraryOut| l.entries.iter().map(|e| e.file.clone()).collect::<Vec<_>>();
    assert_eq!(files(&with), files(&without));
}
