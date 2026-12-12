use super::*;

/// Codes of the hints of the experiment `exp` on a plan with the strategy `strategy`.
fn codes(strategy: &str, exp: Value) -> Vec<String> {
    let plan = json!({ "withdrawal": { "strategy": strategy } });
    let exp = parse(&exp).expect("experiment");
    next_hints(&plan, &exp).iter().map(|m| m.code().to_string()).collect()
}

fn range(path: &str) -> Value {
    json!({ "path": path, "range": [0.0, 1.0, 0.1] })
}

/// Five continuous dimensions.
fn five() -> Vec<Value> {
    ["a", "b", "c", "d", "e"]
        .iter()
        .map(|p| range(&format!("wealth.{p}")))
        .collect()
}

/// #327/AK3: A grid with more than `MAX_VARIANTS` variants points to the pattern search or `cma`.
#[test]
fn issue_327_ak3_grid_too_large_points_to_a_search() {
    let big = json!({ "vary": [range("wealth.a"), range("wealth.b"), range("wealth.c"), range("wealth.d")] });
    assert_eq!(count(&parse(&big).unwrap().vary), 11u128.pow(4));
    assert!(codes("standard", big).contains(&"experiment_next_search".to_string()));
    // the same as a pattern search, and a small grid: no hint
    let pattern = json!({ "vary": [range("wealth.a"), range("wealth.b"), range("wealth.c"), range("wealth.d")],
        "search": { "method": "pattern" } });
    assert!(!codes("standard", pattern).contains(&"experiment_next_search".to_string()));
    let small = json!({ "vary": [range("wealth.a"), range("wealth.b"), range("wealth.c")] });
    assert!(codes("standard", small).is_empty());
}

/// #327/AK3: More than 4 continuous dimensions with the pattern search point to `cma` (a simplex counts with its
/// weights); 4 do not, and `cma` itself not.
#[test]
fn issue_327_ak3_pattern_with_many_dimensions_points_to_cma() {
    let with = |vary: Vec<Value>, method: &str| {
        codes(
            "standard",
            json!({ "vary": vary, "search": { "method": method }, "budget": { "holdout": { "splitYear": 1970 } } }),
        )
    };
    assert_eq!(with(five(), "pattern"), ["experiment_next_cma"]);
    assert!(with(five()[..4].to_vec(), "pattern").is_empty());
    assert!(with(five(), "cma").is_empty());
    let simplex = vec![
        range("wealth.a"),
        json!({ "simplex": ["wealth.b", "wealth.c", "wealth.d", "wealth.e"] }),
    ];
    assert_eq!(with(simplex, "pattern"), ["experiment_next_cma"]);
}

/// #327/AK3: An own rule or more than 4 dimensions without `holdout` warn of overfitting; with `holdout` or without
/// anything varied not.
#[test]
fn issue_327_ak3_own_rule_or_many_dimensions_without_holdout_warn_of_overfitting() {
    let over = vec!["experiment_next_holdout".to_string()];
    let rate = json!({ "path": "withdrawal.custom.params.rate", "values": [0.03, 0.04] });
    // the own rule in the plan, in set, in a group or as a varied value
    assert_eq!(
        codes(
            "custom",
            json!({ "vary": [ { "path": "wealth.stockShare", "values": [0.5, 0.6] } ] })
        ),
        over
    );
    assert_eq!(codes("standard", json!({ "vary": [rate] })), over);
    assert_eq!(
        codes(
            "standard",
            json!({ "set": { "withdrawal.strategy": "custom" },
            "vary": [ { "path": "wealth.stockShare", "values": [0.5, 0.6] } ] })
        ),
        over
    );
    assert_eq!(
        codes(
            "standard",
            json!({ "vary": [ { "group": [ { "set": { "withdrawal.strategy": "custom" } },
            { "set": { "withdrawal.strategy": "vpw" } } ] } ] })
        ),
        over
    );
    assert_eq!(
        codes(
            "standard",
            json!({ "vary": [ { "path": "withdrawal.strategy", "values": ["custom", "vpw"] } ] })
        ),
        over
    );
    // five dimensions in the grid (values with numbers count), four not
    let grid: Vec<Value> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|p| json!({ "path": format!("wealth.{p}"), "values": [0.1, 0.2] }))
        .collect();
    assert_eq!(codes("standard", json!({ "vary": grid })), over);
    assert!(codes("standard", json!({ "vary": grid[..4] })).is_empty());
    // with holdout, or nothing varied: no hint
    assert!(codes(
        "custom",
        json!({ "vary": [rate], "budget": { "holdout": { "splitYear": 1970 } } })
    )
    .is_empty());
    assert!(codes("custom", json!({})).is_empty());
}
