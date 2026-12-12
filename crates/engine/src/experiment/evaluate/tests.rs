//! #422/AK2: hints at the edge of a range or grid, starting points of the pattern search and the generated paths of
//! the estimate.

use super::*;

fn branch(ranges: &[(f64, f64)], grid: &[&[f64]]) -> Branch {
    let mut b = Branch::default();
    b.ranges = ranges
        .iter()
        .enumerate()
        .map(|(i, r)| (format!("p{i}"), r.0, r.1))
        .collect();
    b.grid = grid
        .iter()
        .enumerate()
        .map(|(i, g)| (format!("g{i}"), g.to_vec()))
        .collect();
    b
}

fn codes(hints: &[Message]) -> Vec<&'static str> {
    hints.iter().map(Message::code).collect()
}

/// #422/AK2: A value of the pattern search counts as at the edge within 1e-9 of the width of its range (at least 1).
#[test]
fn issue_422_ak2_range_edge_within_the_tolerance() {
    let b = branch(&[(100.0, 200.0)], &[]);
    let hints = |x: f64| {
        let mut h = vec![];
        range_edge_hints(&b, &[x], &mut h);
        codes(&h)
    };
    // tolerance 1e-9 × 100 = 1e-7
    assert_eq!(hints(100.0), ["experiment_edge_low"]);
    assert_eq!(hints(100.0 + 5e-8), ["experiment_edge_low"]);
    assert!(hints(100.0 + 2e-7).is_empty());
    assert!(hints(150.0).is_empty());
    assert_eq!(hints(200.0 - 5e-8), ["experiment_edge_high"]);
    assert!(hints(200.0 - 2e-7).is_empty());
    // narrow range: tolerance 1e-9 × 1
    let narrow = branch(&[(0.2, 0.3)], &[]);
    let mut h = vec![];
    range_edge_hints(&narrow, &[0.2 + 5e-10, 0.3], &mut h);
    assert_eq!(codes(&h), ["experiment_edge_low"]);
}

/// #422/AK2: The best variant of a grid with at least three values is at the edge at the smallest or the largest
/// value; with two values there is no hint.
#[test]
fn issue_422_ak2_grid_edge_needs_three_values() {
    let hints = |values: &[f64], x: f64| {
        let b = branch(&[], &[values]);
        let mut h = vec![];
        grid_edge_hints(&b, &[("g0".to_string(), json!(x))], &mut h);
        codes(&h)
    };
    assert_eq!(hints(&[1.0, 2.0, 3.0], 1.0), ["experiment_edge_low"]);
    assert_eq!(hints(&[1.0, 2.0, 3.0], 3.0), ["experiment_edge_high"]);
    assert!(hints(&[1.0, 2.0, 3.0], 2.0).is_empty());
    assert!(hints(&[1.0, 3.0], 1.0).is_empty());
    assert!(hints(&[1.0, 3.0], 3.0).is_empty());
}

/// #422/AK2: Starting points: the plan's value inside the range (else the middle), the middle, random points from the
/// seed of the search.
#[test]
fn issue_422_ak2_starting_points_of_the_pattern_search() {
    let bounds = [(1.0, 3.0), (10.0, 20.0)];
    let s = starting_points(&bounds, &[Some(1.5), Some(25.0)], 7, 2);
    assert_eq!(s.len(), 4);
    assert_eq!(s[0], vec![1.5, 15.0]);
    assert_eq!(s[1], vec![2.0, 15.0]);
    let mut rng = optimize::Rng(7 ^ optimize::START_SALT);
    for x in &s[2..] {
        let want = vec![1.0 + 2.0 * rng.next(), 10.0 + 10.0 * rng.next()];
        assert_eq!(x, &want);
    }
    assert_eq!(starting_points(&bounds, &[None, Some(10.0)], 7, 0)[0], vec![2.0, 10.0]);
}

/// #422/AK2: Generated paths of the estimate: Monte Carlo search paths plus the confirmation paths if variants are
/// confirmed; none without Monte Carlo.
#[test]
fn issue_422_ak2_generated_paths_of_the_estimate() {
    assert_eq!(generated_paths(true, 100, 400, 0), 100.0);
    assert_eq!(generated_paths(true, 100, 400, 1), 500.0);
    assert_eq!(generated_paths(true, 100, 400, 3), 500.0);
    assert_eq!(generated_paths(false, 100, 400, 3), 0.0);
}

/// #326/AK1: The pattern search starts at the values of the plan: a range at its value, a weight at its share in the
/// total of the simplex.
#[test]
fn issue_326_ak1_start_values_of_a_simplex() {
    let mut b = branch(&[(0.0, 1.0)], &[]);
    b.simplexes = vec![Simplex {
        paths: vec!["w0".into(), "w1".into()],
        total: 2.0,
    }];
    let plan = serde_json::json!({ "p0": 0.4, "w0": 2.0, "w1": 0.5 });
    assert_eq!(start_values(&b, &plan), [Some(0.4), Some(1.0), Some(0.25)]);
}
