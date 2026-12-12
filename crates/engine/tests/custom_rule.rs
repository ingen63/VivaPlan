//! #323: the withdrawal strategy «Eigene Regel» (`custom`): the annual withdrawal from an expression tree with named
//! parameters.
//!
//! Made-up plan: one person born 1960-01 (retired), start 2030-01, end 2049-12, spending 4000 per month, liquid wealth
//! 1.2 million, no returns, no inflation, no pensions and no taxes. The withdrawal starts in January 2030; without
//! income the living costs of a month are the annual withdrawal / 12.

use std::path::{Path, PathBuf};

use crate::common::{run, Tol};
use engine::api;
use engine::batch;
use engine::model::Plan;
use engine::sim::{EventKind, SimResult, Simulator};
use engine::time::YearMonth;
use serde_json::{json, Value};

const TOL: Tol = Tol::abs(1e-6);

fn base() -> Value {
    json!({
        "project": { "name": "Eigene Regel" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1960-01" } ] },
        "milestones": [
            { "id": "start", "kind": "date", "date": "2030-01", "fixed": true },
            { "id": "retire", "kind": "age", "person": "A", "years": 65 },
            { "id": "ahv", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "kind": "date", "date": "2049-12", "fixed": true }
        ],
        "pension": { "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "income": 0, "spending": 4000 },
        "wealth": { "stocks": 600_000, "bonds": 600_000, "cash": 0, "stockShare": 0.5, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0 } },
        "taxes": { "income": [], "wealth": [], "capital": [] }
    })
}

/// The base plan with the own rule `custom` (`withdrawal.custom`).
fn with_rule(custom: Value) -> Value {
    let mut v = base();
    v["withdrawal"] = json!({ "strategy": "custom", "custom": custom });
    v
}

/// Living costs in month `ym`.
fn spending(r: &SimResult, ym: &str) -> f64 {
    let m: YearMonth = ym.parse().unwrap();
    r.records
        .iter()
        .find(|x| x.month == m)
        .expect("month in the plan")
        .spending
}

fn errors(v: &Value) -> Vec<(String, String, String)> {
    api::validate(v)
        .into_iter()
        .filter(|i| i.severity == engine::validate::Severity::Error)
        .map(|i| {
            (
                i.field.unwrap_or_default(),
                i.message.code().to_string(),
                i.message.to_string(),
            )
        })
        .collect()
}

/// Template of `crates/engine/assets/rules/` (#323/AK4).
fn template(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/rules/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------------------------
// AK1: strategy, trees, evaluation at the start and every January, floor and ceiling
// ---------------------------------------------------------------------------------------------

/// #323/AK1: `budget` is the annual withdrawal, computed at the start and every January; `memory` counts the years.
#[test]
fn issue_323_ak1_budget_at_the_start_and_every_january_with_memory() {
    let v = with_rule(json!({
        "params": { "step": 12000 },
        "budget": { "mul": ["$step", { "add": ["memory", 1] }] },
        "memory": { "add": ["memory", 1] }
    }));
    assert!(errors(&v).is_empty(), "{:?}", errors(&v));
    let r = run(&v);
    for (ym, want) in [
        ("2030-01", 1000.0),
        ("2030-12", 1000.0),
        ("2031-01", 2000.0),
        ("2032-06", 3000.0),
    ] {
        TOL.close(spending(&r, ym), want, ym);
    }
    // the start is logged like for the other strategies
    assert!(r
        .events
        .iter()
        .any(|e| e.kind == EventKind::Withdrawal && e.text.code() == "event_withdrawal_start"));
}

/// #323/AK1: floor and ceiling apply afterwards as for the other strategies (shares of the planned spending of 4000).
#[test]
fn issue_323_ak1_floor_and_ceiling_apply() {
    let mut v = with_rule(json!({ "budget": { "mul": [12000, { "add": ["yearsSinceStart", 1] }] } }));
    v["withdrawal"]["floor"] = json!(0.5);
    v["withdrawal"]["ceiling"] = json!(0.6);
    let r = run(&v);
    // 1000 → floor 2000; 2000 → 2000; 3000 → ceiling 2400
    for (ym, want) in [("2030-01", 2000.0), ("2031-01", 2000.0), ("2032-01", 2400.0)] {
        TOL.close(spending(&r, ym), want, ym);
    }
}

/// #323/AK1: every operator in the simulation; comparisons give 1 or 0, `if` takes the branch of the condition.
#[test]
fn issue_323_ak1_operators_in_the_simulation() {
    // 12 × (2 − 1 + 3·2/4 + min(1,2) + max(1,2) + clamp(5,0,1) − neg(−1) + abs(−1) + 2^2 + ...)
    let parts = json!([
        { "sub": [2, 1] }, { "div": [{ "mul": [3, 2] }, 4] }, { "min": [1, 2] }, { "max": [1, 2] },
        { "clamp": [5, 0, 1] }, { "neg": [-1] }, { "abs": [-1] }, { "pow": [2, 2] },
        { "gt": [2, 1] }, { "ge": [1, 1] }, { "lt": [1, 2] }, { "le": [2, 1] },
        { "and": [1, 0] }, { "or": [1, 0] }, { "not": [0] }, { "if": [0, 100, 10] }
    ]);
    // 1 + 1.5 + 1 + 2 + 1 + 1 + 1 + 4 + 1 + 1 + 1 + 0 + 0 + 1 + 1 + 10 = 27.5
    let r = run(with_rule(json!({ "budget": { "mul": [1200, { "add": parts }] } })));
    TOL.close(spending(&r, "2030-01"), 2750.0, "sum of the operators");
}

// ---------------------------------------------------------------------------------------------
// AK2: variables
// ---------------------------------------------------------------------------------------------

/// Living costs of January 2030 and 2031 with `budget` = `tree`.
fn two_years(tree: Value) -> (f64, f64) {
    let r = run(with_rule(json!({ "budget": tree })));
    (spending(&r, "2030-01"), spending(&r, "2031-01"))
}

/// #323/AK2: the state variables of #218 as defined there.
#[test]
fn issue_323_ak2_state_variables_of_218() {
    // age 70 at the start
    TOL.close(two_years(json!({ "mul": ["age", 1200] })).0, 7000.0, "age");
    // liquid wealth in prices of the start: 1.2 million
    TOL.close(two_years(json!({ "div": ["liquidReal", 100] })).0, 1000.0, "liquidReal");
    // funded ratio at the start: 1.2 million / (240 months × 4000) = 1.25
    TOL.close(
        two_years(json!({ "mul": ["fundedRatio", 12000] })).0,
        1250.0,
        "fundedRatio",
    );
    // no returns: no stock return and no drawdown
    let (a, b) = two_years(json!({ "add": [12000, { "mul": ["stockReturn12m", 1e6] }, { "mul": ["drawdown", 1e6] }] }));
    TOL.close(a, 1000.0, "stockReturn12m");
    TOL.close(b, 1000.0, "drawdown");
    // withdrawal rate in January 2031: 48'000 withdrawn / remaining liquid wealth → the same withdrawal again
    let (a, b) =
        two_years(json!({ "if": [{ "gt": ["yearsSinceStart", 0] }, { "mul": ["withdrawalRate", "liquid"] }, 48000] }));
    TOL.close(a, 4000.0, "withdrawalRate start");
    TOL.close(b, 4000.0, "withdrawalRate January");
}

/// #323/AK2: the variables of the withdrawal.
#[test]
fn issue_323_ak2_variables_of_the_withdrawal() {
    TOL.close(two_years(json!({ "div": ["liquid", 100] })).0, 1000.0, "liquid");
    TOL.close(two_years(json!("planned")).0, 4000.0, "planned");
    // prevBudget and initialBudget: 12'000 at the start, then + 1200 a year
    let tree = json!({ "if": [{ "gt": ["yearsSinceStart", 0] }, { "add": ["prevBudget", { "div": ["initialBudget", 10] }] }, 12000] });
    let (a, b) = two_years(tree);
    TOL.close(a, 1000.0, "start");
    TOL.close(b, 1100.0, "prevBudget + initialBudget / 10");
    // initial rate 1 %: 12'000 of 1.2 million
    let tree = json!({ "if": [{ "gt": ["yearsSinceStart", 0] }, { "mul": ["initialRate", 1_200_000] }, 12000] });
    TOL.close(two_years(tree).1, 1000.0, "initialRate");
    // years: 20 years until the end of 2049 at the start, 1 year since the start in January 2031
    let (a, b) = two_years(json!({ "mul": [600, "yearsLeft"] }));
    TOL.close(a, 1000.0, "yearsLeft start");
    TOL.close(b, 950.0, "yearsLeft January 2031");
    TOL.close(
        two_years(json!({ "mul": [12000, "yearsSinceStart"] })).1,
        1000.0,
        "yearsSinceStart",
    );
}

/// #323/AK2: `inflation` is the inflation since the withdrawal was last set: the last 12 months in January.
#[test]
fn issue_323_ak2_inflation_of_the_last_12_months() {
    let mut v = with_rule(json!({ "budget": { "mul": ["inflation", 1_200_000] } }));
    v["returns"]["fixed"]["inflation"] = json!(0.02);
    let r = run(&v);
    TOL.close(spending(&r, "2030-01"), 0.0, "at the start 0");
    TOL.close(spending(&r, "2031-01"), 2000.0, "2 % in January 2031");
    TOL.close(spending(&r, "2032-01"), 2000.0, "2 % in January 2032");
}

/// #323/AK2: every variable is defined in the schema and in the help (four languages).
#[test]
fn issue_323_ak2_variables_defined_in_schema_and_help() {
    let schema: Value = serde_json::from_str(&engine::schema_json()).unwrap();
    let defs = &schema["definitions"];
    let vars: Vec<&str> = defs["WithdrawalVariable"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .inspect(|v| assert!(v["description"].as_str().is_some_and(|d| d.len() > 10), "{v}"))
        .map(|v| v["enum"][0].as_str().unwrap())
        .collect();
    assert_eq!(vars, engine::custom::var_names());
    let budget = &defs["CustomRule"]["properties"]["budget"];
    assert_eq!(budget["allOf"][0]["$ref"], "#/definitions/WithdrawalExpr", "{budget}");
    let help = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/ui/hilfe");
    for language in ["de", "en", "fr", "it"] {
        let text = std::fs::read_to_string(help.join(language).join("30-entnahme.md")).unwrap();
        for v in &vars {
            assert!(text.contains(&format!("`{v}`")), "{language}: {v}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// AK3: limits, negative and not finite results
// ---------------------------------------------------------------------------------------------

/// A chain of `n` nested `neg` around 1.
fn deep(n: usize) -> Value {
    (0..n).fold(json!(1), |t, _| json!({ "neg": [t] }))
}

/// #323/AK3: depth at most 32, at most 500 nodes, at most 20 parameters.
#[test]
fn issue_323_ak3_limits_of_depth_nodes_and_parameters() {
    assert!(
        errors(&with_rule(json!({ "budget": deep(31) }))).is_empty(),
        "32 levels"
    );
    let e = errors(&with_rule(json!({ "budget": deep(32) })));
    assert_eq!(e.len(), 1, "{e:?}");
    assert_eq!(e[0].1, "expr_too_deep");
    assert!(e[0].0.starts_with("withdrawal.custom.budget.neg[0]"), "{e:?}");
    // 500 nodes: add of 499 numbers; 501 with a memory of 2 nodes
    let wide = |n: usize| json!({ "add": vec![1; n] });
    assert!(
        errors(&with_rule(json!({ "budget": wide(499) }))).is_empty(),
        "500 nodes"
    );
    let e = errors(&with_rule(json!({ "budget": wide(499), "memory": { "neg": [1] } })));
    assert_eq!(
        e,
        [("withdrawal.custom".into(), "expr_too_many_nodes".into(), e[0].2.clone())]
    );
    assert!(e[0].2.contains("502") && e[0].2.contains("500"), "{e:?}");
    let params = |n: usize| {
        (0..n)
            .map(|i| (format!("p{i}"), json!(1)))
            .collect::<serde_json::Map<_, _>>()
    };
    assert!(
        errors(&with_rule(json!({ "params": params(20), "budget": 1 }))).is_empty(),
        "20 parameters"
    );
    let e = errors(&with_rule(json!({ "params": params(21), "budget": 1 })));
    assert_eq!(e.len(), 1, "{e:?}");
    assert_eq!(
        (e[0].0.as_str(), e[0].1.as_str()),
        ("withdrawal.custom.params", "expr_too_many_params")
    );
}

/// #323/AK3: a result below 0 counts as 0.
#[test]
fn issue_323_ak3_negative_result_counts_as_zero() {
    let r = run(with_rule(json!({ "budget": -12000 })));
    TOL.close(spending(&r, "2030-01"), 0.0, "negative");
    assert!(r.events.iter().all(|e| e.text.code() != "event_custom_not_finite"));
}

/// #323/AK3: a result that is not finite (division by 0, NaN, also in `memory`) keeps the withdrawal of the previous
/// year, gives an event with the month and the run goes on.
#[test]
fn issue_323_ak3_not_finite_keeps_the_previous_year_with_an_event() {
    for (name, bad) in [
        ("division by 0", json!({ "div": [1, 0] })),
        ("0 / 0", json!({ "div": [0, 0] })),
        (
            "NaN in a comparison",
            json!({ "if": [{ "gt": [{ "div": [0, 0] }, 1] }, 1, 2] }),
        ),
    ] {
        let tree = json!({ "if": [{ "ge": ["yearsSinceStart", 1] }, bad, 12000] });
        let r = run(with_rule(json!({ "budget": tree })));
        TOL.close(spending(&r, "2031-06"), 1000.0, name);
        TOL.close(spending(&r, "2049-12"), 1000.0, name);
        let months: Vec<YearMonth> = r
            .events
            .iter()
            .filter(|e| e.text.code() == "event_custom_not_finite")
            .map(|e| e.month)
            .collect();
        assert_eq!(months.first(), Some(&"2031-01".parse().unwrap()), "{name}");
        assert_eq!(months.len(), 19, "{name}: every January from 2031");
    }
    // at the start there is no previous year: 0
    let r = run(with_rule(json!({ "budget": { "div": [1, 0] } })));
    TOL.close(spending(&r, "2030-01"), 0.0, "start");
    // the memory keeps its value; the budget still applies
    let r = run(with_rule(json!({
        "budget": { "mul": [12000, { "add": ["memory", 1] }] },
        "memory": { "if": [{ "ge": ["yearsSinceStart", 1] }, { "div": [1, 0] }, 1] }
    })));
    TOL.close(spending(&r, "2031-01"), 2000.0, "memory kept");
    TOL.close(spending(&r, "2032-01"), 2000.0, "memory kept");
    let first = r
        .events
        .iter()
        .find(|e| e.text.code() == "event_custom_not_finite")
        .unwrap();
    assert_eq!(first.month, "2031-01".parse().unwrap());
}

/// #323/AK2: without liquid wealth at the start `initialRate` is 0 (not a division by 0).
#[test]
fn issue_323_ak2_initial_rate_without_wealth() {
    let mut v = with_rule(json!({
        "budget": { "if": [{ "gt": ["yearsSinceStart", 0] }, { "mul": ["initialRate", 1_000_000] }, 12000] }
    }));
    v["wealth"] = json!({ "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0.5, "reserveMonths": 0 });
    let r = run(v);
    TOL.close(spending(&r, "2030-01"), 1000.0, "start");
    TOL.close(spending(&r, "2031-01"), 0.0, "initialRate = 0");
    assert!(!r.events.iter().any(|e| e.text.code() == "event_custom_not_finite"));
}

// ---------------------------------------------------------------------------------------------
// AK4: the four strategies as trees
// ---------------------------------------------------------------------------------------------

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// A strategy, its parameter block and the parameters of the template (plan field = parameter).
type StrategyCase = (&'static str, &'static str, &'static [(&'static str, f64)]);

/// Strategies with their parameter block and the parameters of the template (plan field = parameter).
const STRATEGIES: [StrategyCase; 4] = [
    ("fixed_rate", "fixedRate", &[("rate", 0.045)]),
    ("vpw", "vpw", &[("horizonAge", 95.0), ("realReturn", 0.015)]),
    ("endowment", "endowment", &[("rate", 0.045), ("smoothing", 0.4)]),
    (
        "guardrails",
        "guardrails",
        &[("initialRate", 0.05), ("upper", 0.2), ("lower", 0.2), ("adjust", 0.1)],
    ),
];

/// The example plan with the strategy `s` and with the same rule as a tree; returns from `source`.
fn pair(source: &str, (s, block, params): (&str, &str, &[(&str, f64)])) -> (Plan, Plan) {
    let mut fixed = api::example_plan();
    fixed["returns"]["source"] = json!(source);
    fixed["returns"]["series"] = json!("library:Shiller CHF.csv");
    fixed["returns"]["bootstrap"]["paths"] = json!(100);
    let values: serde_json::Map<String, Value> = params.iter().map(|(k, x)| ((*k).to_string(), json!(x))).collect();
    fixed["withdrawal"]["strategy"] = json!(s);
    fixed["withdrawal"][block] = Value::Object(values.clone());
    let mut tree = fixed.clone();
    let mut custom = template(s);
    custom["params"] = Value::Object(values);
    tree["withdrawal"]["strategy"] = json!("custom");
    tree["withdrawal"]["custom"] = custom;
    assert!(errors(&tree).is_empty(), "{s}: {:?}", errors(&tree));
    let read = |v: &Value| serde_json::from_value::<Plan>(v.clone()).unwrap();
    (read(&fixed), read(&tree))
}

/// Living costs and liquid wealth of every calendar year (sums of the months, wealth at the end of the year).
fn yearly(r: &SimResult) -> Vec<(i32, f64, f64)> {
    let mut out: Vec<(i32, f64, f64)> = vec![];
    for m in &r.records {
        match out.last_mut() {
            Some(y) if y.0 == m.month.year() => {
                y.1 += m.spending;
                y.2 = m.liquid;
            }
            _ => out.push((m.month.year(), m.spending, m.liquid)),
        }
    }
    out
}

/// #323/AK4: fixed rate, VPW, endowment and guardrails as trees (the templates in `assets/rules/`) give the same
/// annual values as the strategies: example plan, historical run and 100 bootstrap paths, tolerance 0.005.
// slow: 4 strategies × 2 return sources × 101 paths, each run twice
#[test]
fn issue_323_ak4_templates_give_the_values_of_the_strategies() {
    let tol = Tol::new(1.0, 0.005);
    for strategy in STRATEGIES {
        for source in ["historical", "bootstrap"] {
            let (fixed, tree) = pair(source, strategy);
            let data = batch::load_series(&fixed, &library(), Some(&library())).unwrap();
            let (a, b) = (Simulator::new(&fixed).unwrap(), Simulator::new(&tree).unwrap());
            let paths = batch::market_paths(&fixed, &a, data.as_ref()).unwrap();
            assert_eq!(paths.len(), if source == "historical" { 1 } else { 100 });
            for (i, path) in paths.iter().enumerate() {
                let (x, y) = (yearly(&a.run(path, true)), yearly(&b.run(path, true)));
                assert_eq!(x.len(), y.len());
                for (p, q) in x.iter().zip(&y) {
                    let what = format!("{} {source} path {i} year {}", strategy.0, p.0);
                    tol.close(q.1, p.1, &format!("{what}: living costs"));
                    tol.close(q.2, p.2, &format!("{what}: liquid wealth"));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// AK5: messages of plan_validate
// ---------------------------------------------------------------------------------------------

/// #323/AK5: unknown variable, unknown parameter, wrong number of arguments and exceeded limits with the path of the
/// node, the reason and the valid values; for a typing error the most similar name.
#[test]
fn issue_323_ak5_messages_with_path_reason_and_valid_values() {
    let e = errors(&with_rule(json!({
        "params": { "rate": 0.04 },
        "budget": { "max": [0, { "mul": ["$rat", "liquit"] }, { "neg": [1, 2] }, { "mull": [1, 2] }, "xyz", [1]] }
    })));
    let expect = |p: &str, code: &str, parts: &[&str]| {
        let (_, c, text) = e.iter().find(|x| x.0 == p).unwrap_or_else(|| panic!("{p}: {e:?}"));
        assert_eq!(c, code, "{p}");
        for part in parts {
            assert!(text.contains(part), "{p}: {part} in {text}");
        }
    };
    let at = "withdrawal.custom.budget.max";
    expect(
        &format!("{at}[1].mul[0]"),
        "expr_unknown_name_similar",
        &["“$rat”", "did you mean “$rate”"],
    );
    expect(
        &format!("{at}[1].mul[1]"),
        "expr_unknown_name_similar",
        &["did you mean “liquid”", "yearsSinceStart"],
    );
    expect(&format!("{at}[2]"), "expr_arity", &["“neg” takes 1 arguments, not 2"]);
    expect(
        &format!("{at}[3]"),
        "expr_unknown_name_similar",
        &["operator “mull”, did you mean “mul”", "clamp"],
    );
    // without a similar name only the valid values
    expect(&format!("{at}[4]"), "expr_unknown_name", &["liquid, planned"]);
    expect(&format!("{at}[5]"), "expr_invalid_node", &[]);
    assert_eq!(e.len(), 6, "{e:?}");
    // at least two arguments
    let e = errors(&with_rule(json!({ "budget": { "max": [1] } })));
    assert_eq!(e[0].0, "withdrawal.custom.budget");
    assert!(e[0].2.contains("at least 2 arguments, not 1"), "{e:?}");
    // a parameter name and a rule that is missing
    let e = errors(&with_rule(json!({ "params": { "1x": 1 }, "budget": 1 })));
    assert_eq!(e[0].0, "withdrawal.custom.params.1x");
    let mut v = base();
    v["withdrawal"] = json!({ "strategy": "custom" });
    assert_eq!(errors(&v)[0].1, "custom_rule_missing");
    // the plan with errors is not computed
    assert!(Simulator::new(&serde_json::from_value::<Plan>(v).unwrap()).is_err());
}

// ---------------------------------------------------------------------------------------------
// AK6: evaluate
// ---------------------------------------------------------------------------------------------

fn evaluate(plan: &Value, exp: &Value) -> engine::experiment::ExperimentResult {
    let out = engine::experiment::evaluate(plan, exp, &library(), Some(&library()));
    assert_eq!(out.status, engine::experiment::Status::Done, "{:?}", out.errors);
    out.result.unwrap()
}

/// Experiment plan: the example plan with Monte Carlo and the fixed rate as a tree.
fn experiment_plan() -> Value {
    let mut p = api::example_plan();
    p["returns"]["source"] = json!("parametric");
    p["returns"]["parametric"]["paths"] = json!(100);
    p["withdrawal"]["strategy"] = json!("custom");
    p["withdrawal"]["custom"] = template("fixed_rate");
    p["withdrawal"]["fixedRate"] = json!({ "rate": 0.04 });
    p
}

/// Median of the total wealth at the end.
fn end50() -> Value {
    json!({ "name": "end50", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "quantile", "q": 0.5 } })
}

fn setting<'a>(r: &'a engine::experiment::Ranked, path: &str) -> Option<&'a Value> {
    r.settings.iter().find(|s| s.path == path).map(|s| &s.value)
}

/// #323/AK6: `evaluate` varies `withdrawal.custom.params.<name>` with a list and with a range in the pattern search.
// slow: 3 variants and a pattern search on 100 paths
#[test]
fn issue_323_ak6_evaluate_varies_the_parameters() {
    let p = experiment_plan();
    let r = evaluate(
        &p,
        &json!({ "vary": [ { "path": "withdrawal.custom.params.rate", "values": [0.03, 0.04, 0.05] } ],
            "metrics": [end50()], "objective": { "maximize": "end50" }, "budget": { "top": 3, "paths": 100, "confirmPaths": 200 } }),
    );
    let mut rates: Vec<f64> = r
        .ranking
        .iter()
        .map(|x| setting(x, "withdrawal.custom.params.rate").unwrap().as_f64().unwrap())
        .collect();
    rates.sort_by(f64::total_cmp);
    assert_eq!(rates, [0.03, 0.04, 0.05]);
    let r = evaluate(
        &p,
        &json!({
            "vary": [ { "path": "withdrawal.custom.params.rate", "range": [0.02, 0.06, 0.005] } ],
            "metrics": [end50()], "objective": { "maximize": "end50" },
            "search": { "method": "pattern", "samples": 3, "seed": 1 },
            "budget": { "top": 1, "paths": 100, "confirmPaths": 200 }
        }),
    );
    let best = setting(&r.ranking[0], "withdrawal.custom.params.rate")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!((0.02..=0.06).contains(&best), "{best}");
}

/// #323/AK6: a group compares the own rule with fixed strategies; the fixed rate as a tree gives the numbers of the
/// fixed rate.
// slow: a group of three strategies on 100 paths
#[test]
fn issue_323_ak6_group_compares_own_rule_with_fixed_strategies() {
    let p = experiment_plan();
    let r = evaluate(
        &p,
        &json!({
            "vary": [ { "group": [
                { "set": { "withdrawal.strategy": "custom" } },
                { "set": { "withdrawal.strategy": "fixed_rate" } },
                { "set": { "withdrawal.strategy": "vpw" } }
            ] } ],
            "objective": { "score": {} },
            "budget": { "top": 3, "paths": 100, "confirmPaths": 200 }
        }),
    );
    assert_eq!(r.ranking.len(), 3);
    let of = |s: &str| {
        let x = r
            .ranking
            .iter()
            .find(|x| setting(x, "withdrawal.strategy") == Some(&json!(s)))
            .unwrap();
        serde_json::to_value(&x.search.figures).unwrap()
    };
    let (custom, fixed) = (of("custom"), of("fixed_rate"));
    for (a, b) in custom.as_array().unwrap().iter().zip(fixed.as_array().unwrap()) {
        let (x, y) = (a["value"].as_f64().unwrap_or(0.0), b["value"].as_f64().unwrap_or(0.0));
        assert!((x - y).abs() <= 0.005 * y.abs().max(1.0), "{a} {b}");
    }
}
