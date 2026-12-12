use super::*;
use std::collections::BTreeMap;

fn rule(params: &[(&str, f64)], budget: Value, memory: Option<Value>) -> CustomRule {
    CustomRule {
        params: params
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>(),
        budget,
        memory,
    }
}

// #323/AK2: the enum Var and the list VARS are in the same order.
#[test]
fn issue_323_ak2_variable_order() {
    let all = [
        Var::Age,
        Var::LiquidReal,
        Var::WithdrawalRate,
        Var::FundedRatio,
        Var::StockReturn12m,
        Var::Drawdown,
        Var::Liquid,
        Var::Planned,
        Var::PrevBudget,
        Var::InitialBudget,
        Var::InitialRate,
        Var::Inflation,
        Var::YearsLeft,
        Var::YearsSinceStart,
        Var::Memory,
    ];
    let names = var_names();
    for (i, v) in all.into_iter().enumerate() {
        assert_eq!(v as usize, i);
        let r = compile(&rule(&[], json!(names[i]), None), "c").unwrap();
        assert!(r.uses(v), "{}", names[i]);
        assert_eq!(all.iter().filter(|w| r.uses(**w)).count(), 1);
    }
    assert!(VARS.iter().all(|(_, d)| !d.is_empty()));
}

// #323/AK1: budget and memory are translated; `uses` looks into both trees.
#[test]
fn issue_323_ak1_budget_and_memory() {
    let r = compile(
        &rule(
            &[("rate", 0.04)],
            json!({ "mul": ["$rate", "liquid"] }),
            Some(json!({ "add": ["memory", 1] })),
        ),
        "c",
    )
    .unwrap();
    let mut v = [0.0; 15];
    v[Var::Liquid as usize] = 1000.0;
    v[Var::Memory as usize] = 2.0;
    assert_eq!(r.budget.eval(&v), 40.0);
    assert_eq!(r.memory.as_ref().unwrap().eval(&v), 3.0);
    assert!(r.uses(Var::Liquid) && r.uses(Var::Memory) && !r.uses(Var::Age));
    let r = compile(&rule(&[], json!(1), None), "c").unwrap();
    assert!(r.memory.is_none() && !r.uses(Var::Memory));
}

// #323/AK3/AK5: problems of both trees with their paths; the nodes count over both trees.
#[test]
fn issue_323_ak5_problems_of_both_trees() {
    let paths = |r: CustomRule| -> Vec<String> { compile(&r, "c").unwrap_err().into_iter().map(|p| p.path).collect() };
    assert_eq!(paths(rule(&[], json!("wealth"), None)), ["c.budget"]);
    assert_eq!(paths(rule(&[], json!(1), Some(json!("wealth")))), ["c.memory"]);
    assert_eq!(
        paths(rule(&[], json!("wealth"), Some(json!({ "neg": [] })))),
        ["c.budget", "c.memory"]
    );
    assert_eq!(paths(rule(&[("a b", 1.0)], json!(1), None)), ["c.params.a b"]);
    let half = |n: usize| json!({ "add": vec![json!(1); n] });
    assert!(compile(
        &rule(&[], half(expr::MAX_NODES / 2 - 1), Some(half(expr::MAX_NODES / 2 - 1))),
        "c"
    )
    .is_ok());
    assert_eq!(
        paths(rule(&[], half(expr::MAX_NODES / 2), Some(half(expr::MAX_NODES / 2)))),
        ["c"]
    );
}

// #323/AK2: the schema knows every variable and every operator.
#[test]
fn issue_323_ak2_schema_lists_variables_and_operators() {
    let vars = variable_schema();
    let listed: Vec<&str> = vars["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["enum"][0].as_str().unwrap())
        .collect();
    assert_eq!(listed, var_names());
    let tree = expr_schema().to_string();
    for op in expr::Op::ALL {
        assert!(tree.contains(&format!("\"{}\"", op.name())), "{}", op.name());
    }
}
