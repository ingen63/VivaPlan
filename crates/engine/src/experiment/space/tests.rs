//! #326/AK1: number and steps of the points of a simplex.

use super::*;

/// #326/AK1: Number of the points of a simplex C(n + k − 1, k − 1), as many as the grid lists; saturating.
#[test]
fn issue_326_ak1_simplex_count() {
    for (k, n) in [(0, 5), (1, 7), (2, 4), (3, 10), (4, 10), (3, 0)] {
        assert_eq!(simplex_count(k, n), simplex_points(k, n).len() as u128, "k {k}, n {n}");
    }
    assert_eq!(simplex_count(3, 10), 66);
    assert_eq!(simplex_count(4, 10), 286);
    assert!(
        simplex_count(30, u64::MAX) > u128::from(u64::MAX),
        "no overflow, far too many"
    );
}

/// #326/AK1: Steps of a simplex: total / step rounded; 0 without a valid step.
#[test]
fn issue_326_ak1_simplex_steps() {
    assert_eq!(simplex_steps(1.0, 0.1), 10);
    assert_eq!(simplex_steps(0.8, 0.1), 8);
    assert_eq!(simplex_steps(1.0, 0.0), 0);
    assert_eq!(simplex_steps(1.0, -0.1), 0);
    assert_eq!(simplex_steps(1.0, f64::NAN), 0);
}
