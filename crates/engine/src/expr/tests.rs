use super::*;
use serde_json::json;

const VARS: [&str; 3] = ["x", "y", "liquid"];

fn params() -> BTreeMap<String, f64> {
    BTreeMap::from([("rate".to_string(), 0.04), ("k".to_string(), 2.0)])
}

/// Compiles `tree` with the variables `x`, `y`, `liquid` and the parameters `rate`, `k`.
fn build(tree: Value) -> Result<Expr, Vec<Problem>> {
    let p = params();
    let scope = Scope {
        vars: &VARS,
        params: &p,
    };
    let mut problems = vec![];
    let mut nodes = 0;
    compile(&tree, "r", &scope, &mut nodes, &mut problems).ok_or(problems)
}

/// Value of `tree` with x = 3, y = 4, liquid = 1000.
fn value(tree: Value) -> f64 {
    build(tree).unwrap().eval(&[3.0, 4.0, 1000.0])
}

// #323/AK1: every operator with its definition.
#[test]
fn issue_323_ak1_operators() {
    let cases = [
        (json!({ "add": [1, 2, 3] }), 6.0),
        (json!({ "sub": [10, 4] }), 6.0),
        (json!({ "mul": [2, 3, 4] }), 24.0),
        (json!({ "div": [9, 4] }), 2.25),
        (json!({ "pow": [2, 10] }), 1024.0),
        (json!({ "min": [3, 1, 2] }), 1.0),
        (json!({ "max": [3, 5, 2] }), 5.0),
        (json!({ "clamp": [5, 0, 1] }), 1.0),
        (json!({ "clamp": [-5, 0, 1] }), 0.0),
        (json!({ "clamp": [0.5, 0, 1] }), 0.5),
        (json!({ "clamp": [0.5, 1, 0] }), 0.0),
        (json!({ "neg": [2] }), -2.0),
        (json!({ "abs": [-2] }), 2.0),
        (json!({ "gt": [2, 1] }), 1.0),
        (json!({ "gt": [1, 1] }), 0.0),
        (json!({ "ge": [1, 1] }), 1.0),
        (json!({ "ge": [0, 1] }), 0.0),
        (json!({ "lt": [1, 2] }), 1.0),
        (json!({ "lt": [2, 2] }), 0.0),
        (json!({ "le": [2, 2] }), 1.0),
        (json!({ "le": [3, 2] }), 0.0),
        (json!({ "and": [1, 2, -1] }), 1.0),
        (json!({ "and": [1, 0] }), 0.0),
        (json!({ "and": [0, 1] }), 0.0),
        (json!({ "or": [0, 0, 3] }), 1.0),
        (json!({ "or": [0, 0] }), 0.0),
        (json!({ "or": [2, 0] }), 1.0),
        (json!({ "not": [0] }), 1.0),
        (json!({ "not": [-1] }), 0.0),
        (json!({ "if": [1, 10, 20] }), 10.0),
        (json!({ "if": [-0.5, 10, 20] }), 10.0),
        (json!({ "if": [0, 10, 20] }), 20.0),
        (json!({ "mul": ["$rate", "liquid"] }), 40.0),
        (json!({ "sub": ["y", "x"] }), 1.0),
        (json!({ "pow": ["x", "$k"] }), 9.0),
        (json!(7.5), 7.5),
    ];
    for (tree, want) in cases {
        assert_eq!(value(tree.clone()), want, "{tree}");
    }
}

// #323/AK3: NaN goes through comparisons, min, max and conditions; `if` computes only the chosen branch.
#[test]
fn issue_323_ak3_nan_and_branches() {
    let nan = json!({ "div": [0, 0] });
    for op in ["gt", "ge", "lt", "le", "and", "or", "min", "max"] {
        assert!(value(json!({ op: [nan, 1] })).is_nan(), "{op} left");
        assert!(value(json!({ op: [1, nan] })).is_nan(), "{op} right");
    }
    assert!(value(json!({ "not": [nan] })).is_nan());
    assert!(value(json!({ "if": [nan, 1, 2] })).is_nan());
    assert!(value(json!({ "clamp": [nan, 0, 1] })).is_nan());
    assert!(value(json!({ "clamp": [0.5, nan, 1] })).is_nan());
    assert!(value(json!({ "clamp": [0.5, 0, nan] })).is_nan());
    assert_eq!(value(json!({ "div": [1, 0] })), f64::INFINITY);
    assert_eq!(value(json!({ "if": [1, 5, { "div": [1, 0] }] })), 5.0);
    assert_eq!(value(json!({ "if": [0, { "div": [0, 0] }, 6] })), 6.0);
}

// #323: the variables a tree reads.
#[test]
fn issue_323_uses_variables() {
    let e = build(json!({ "add": ["x", "liquid", "$rate"] })).unwrap();
    assert!(e.uses(0) && !e.uses(1) && e.uses(2));
    assert!(!e.uses(64) && !e.uses(100));
    assert!(!build(json!(1)).unwrap().uses(0));
}

fn problems(tree: Value) -> Vec<(String, String)> {
    build(tree)
        .unwrap_err()
        .into_iter()
        .map(|p| (p.path, p.message.code().to_string()))
        .collect()
}

fn pair(path: &str, code: &str) -> (String, String) {
    (path.to_string(), code.to_string())
}

// #323/AK5: unknown names, number of arguments and invalid nodes with the path of the node.
#[test]
fn issue_323_ak5_problems_with_path() {
    assert_eq!(problems(json!("wealth")), [pair("r", "expr_unknown_name")]);
    assert_eq!(problems(json!("liquit")), [pair("r", "expr_unknown_name_similar")]);
    assert_eq!(problems(json!("$rat")), [pair("r", "expr_unknown_name_similar")]);
    assert_eq!(problems(json!("$zzzz")), [pair("r", "expr_unknown_name")]);
    assert_eq!(problems(json!({ "average": [1, 2] })), [pair("r", "expr_unknown_name")]);
    assert_eq!(
        problems(json!({ "mull": [1, 2] })),
        [pair("r", "expr_unknown_name_similar")]
    );
    for bad in [
        json!(null),
        json!(true),
        json!([1]),
        json!({}),
        json!({ "add": [1, 2], "sub": [1, 2] }),
        json!({ "add": 1 }),
    ] {
        assert_eq!(problems(bad.clone()), [pair("r", "expr_invalid_node")], "{bad}");
    }
    for (tree, code) in [
        (json!({ "add": [1] }), "expr_arity_min"),
        (json!({ "sub": [1] }), "expr_arity"),
        (json!({ "sub": [1, 2, 3] }), "expr_arity"),
        (json!({ "neg": [] }), "expr_arity"),
        (json!({ "if": [1, 2] }), "expr_arity"),
        (json!({ "clamp": [1, 2, 3, 4] }), "expr_arity"),
    ] {
        assert_eq!(problems(tree.clone()), [pair("r", code)], "{tree}");
    }
    let nested = json!({ "max": [0, { "mul": ["wealth", { "neg": [1, 2] }] }, "spending"] });
    assert_eq!(
        problems(nested),
        [
            pair("r.max[1].mul[0]", "expr_unknown_name"),
            pair("r.max[1].mul[1]", "expr_arity"),
            pair("r.max[2]", "expr_unknown_name")
        ]
    );
}

// #323/AK5: the text names the reason, the valid values and the most similar name.
#[test]
fn issue_323_ak5_message_texts() {
    let p = build(json!({ "neg": ["liquit"] })).unwrap_err();
    assert_eq!(
        p[0].message.text(),
        "r.neg[0]: unknown variable “liquit”, did you mean “liquid”? Valid: x, y, liquid"
    );
    let p = build(json!("$zzzz")).unwrap_err();
    assert_eq!(p[0].message.text(), "r: unknown parameter “$zzzz”; valid: $k, $rate");
    let p = build(json!({ "neg": [1, 2] })).unwrap_err();
    assert_eq!(p[0].message.text(), "r: “neg” takes 1 arguments, not 2");
    let p = build(json!({ "min": [1] })).unwrap_err();
    assert_eq!(p[0].message.text(), "r: “min” takes at least 2 arguments, not 1");
}

// #323/AK3: depth and number of nodes.
#[test]
fn issue_323_ak3_depth_and_nodes() {
    let deep = |n: usize| (0..n).fold(json!(1), |t, _| json!({ "abs": [t] }));
    assert!(build(deep(MAX_DEPTH - 1)).is_ok());
    let p = build(deep(MAX_DEPTH + 5)).unwrap_err();
    assert_eq!(p.len(), 1, "one message for a tree that is too deep");
    assert_eq!(p[0].message.code(), "expr_too_deep");
    assert_eq!(p[0].path.matches("abs[0]").count(), MAX_DEPTH);
    // the counter of nodes goes over all trees of a rule
    let p = params();
    let scope = Scope {
        vars: &VARS,
        params: &p,
    };
    let (mut nodes, mut problems) = (0, vec![]);
    compile(&json!({ "add": [1, 2, "x"] }), "a", &scope, &mut nodes, &mut problems).unwrap();
    compile(&json!(1), "b", &scope, &mut nodes, &mut problems).unwrap();
    assert_eq!(nodes, 5);
    check_size("r", MAX_NODES, &p, &mut problems);
    assert!(problems.is_empty());
    check_size("r", MAX_NODES + 1, &p, &mut problems);
    assert_eq!(problems[0].message.code(), "expr_too_many_nodes");
    assert_eq!(problems[0].path, "r");
}

// #323/AK3: at most 20 parameters with valid names.
#[test]
fn issue_323_ak3_parameters() {
    let many = |n: usize| (0..n).map(|i| (format!("p{i}"), 1.0)).collect::<BTreeMap<_, _>>();
    let mut problems = vec![];
    check_size("r", 1, &many(MAX_PARAMS), &mut problems);
    assert!(problems.is_empty());
    check_size("r", 1, &many(MAX_PARAMS + 1), &mut problems);
    assert_eq!(
        problems
            .iter()
            .map(|p| (p.path.as_str(), p.message.code()))
            .collect::<Vec<_>>(),
        [("r.params", "expr_too_many_params")]
    );
    for (name, ok) in [
        ("a", true),
        ("rate_2", true),
        ("A1", true),
        ("", false),
        ("1a", false),
        ("_a", false),
        ("a-b", false),
        ("a.b", false),
        ("ä", false),
    ] {
        assert_eq!(param_name_ok(name), ok, "{name}");
    }
    let mut problems = vec![];
    check_size("r", 1, &BTreeMap::from([("a b".to_string(), 1.0)]), &mut problems);
    assert_eq!(problems[0].path, "r.params.a b");
    assert_eq!(problems[0].message.code(), "expr_param_name");
}

// #323/AK5: the most similar name for a typing error, none for an unrelated name.
#[test]
fn issue_323_ak5_similar_names() {
    let names = ["liquid", "liquidReal", "prevBudget", "age", "memory"];
    assert_eq!(similar("liquit", &names), Some("liquid"));
    assert_eq!(similar("prevbudget", &names), Some("prevBudget"));
    assert_eq!(similar("PrevBudgte", &names), Some("prevBudget"));
    assert_eq!(similar("ag", &names), Some("age"));
    assert_eq!(similar("memroy", &names), Some("memory"));
    assert_eq!(similar("wealth", &names), None);
    // a third of the length: 11 characters allow 3 edits
    assert_eq!(similar("prevBudgxyz", &names), Some("prevBudget"));
    assert_eq!(similar("liquxyz", &names), None);
    assert_eq!(similar("x", &[]), None);
    assert_eq!(distance("", "abc"), 3);
    assert_eq!(distance("kitten", "sitting"), 3);
    assert_eq!(distance("abc", "abc"), 0);
    assert_eq!(distance("abc", ""), 3);
}

// #323: names and number of arguments of the operators.
#[test]
fn issue_323_operator_names() {
    for op in Op::ALL {
        assert_eq!(Op::parse(op.name()), Some(op));
        let (lo, hi) = op.arity();
        assert!(lo >= 1 && lo <= hi);
    }
    assert_eq!(Op::parse("ADD"), None);
    assert_eq!(op_names().len(), 18);
}

// #323: a scope with more than 64 variables (for #324): the variables from index 64 on compute, `uses` does not
// know them.
#[test]
fn issue_323_more_than_64_variables() {
    let names: Vec<String> = (0..65).map(|i| format!("v{i}")).collect();
    let vars: Vec<&str> = names.iter().map(String::as_str).collect();
    let p = BTreeMap::new();
    let scope = Scope {
        vars: &vars,
        params: &p,
    };
    let (mut nodes, mut problems) = (0, vec![]);
    let e = compile(
        &json!({ "add": ["v63", "v64"] }),
        "r",
        &scope,
        &mut nodes,
        &mut problems,
    )
    .unwrap();
    let values: Vec<f64> = (0..65).map(f64::from).collect();
    assert_eq!(e.eval(&values), 127.0);
    assert!(e.uses(63) && !e.uses(64));
}
