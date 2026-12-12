//! #326/AK2: CMA-ES: eigensystem, population, limit of the dimensions and the search on test functions.

use super::*;

/// The eigensystem gives back the matrix: B · D² · Bᵀ = C, B orthonormal.
#[test]
fn issue_326_ak2_eigen_reconstructs_the_matrix() {
    let c = vec![vec![4.0, 1.0, 0.5], vec![1.0, 3.0, 0.2], vec![0.5, 0.2, 2.0]];
    let (b, d) = eigen(&c);
    for i in 0..3 {
        for j in 0..3 {
            let back: f64 = (0..3).map(|k| b[i][k] * d[k] * d[k] * b[j][k]).sum();
            assert!((back - c[i][j]).abs() < 1e-9, "{i} {j}: {back}");
            let dot: f64 = (0..3).map(|k| b[k][i] * b[k][j]).sum();
            assert!((dot - if i == j { 1.0 } else { 0.0 }).abs() < 1e-9);
        }
    }
    let (b, d) = eigen(&identity(2));
    assert_eq!((b, d), (identity(2), vec![1.0, 1.0]));
}

/// Population 4 + ⌊3 ln n⌋, evaluations per branch and at most 30 dimensions.
#[test]
fn issue_326_ak2_population_evaluations_and_dimensions() {
    assert_eq!([1, 2, 3, 10, 30].map(population), [4, 6, 7, 10, 14]);
    let branch = |n: usize| {
        let mut b = Branch::default();
        b.ranges = (0..n).map(|i| (format!("p{i}"), 0.0, 1.0)).collect();
        b
    };
    assert_eq!(cma_evals(&[branch(0), branch(1), branch(3)], 10), 1 + 41 + 71);
    assert!(check_dimensions(&[branch(30)]).is_ok());
    let e = check_dimensions(&[branch(2), branch(31)]).unwrap_err();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].code(), "experiment_cma_dimensions");
    assert!(e[0].text().starts_with("Variant 2:"), "{}", e[0].text());
}

/// A quadratic test function with its maximum at `top`.
fn bowl(top: &[f64]) -> impl Fn(&[f64]) -> Result<((), f64)> + '_ {
    move |x: &[f64]| {
        Ok((
            (),
            -x.iter().zip(top).map(|(a, b)| (a - b) * (a - b) * 10.0).sum::<f64>(),
        ))
    }
}

/// The search finds the maximum of a function in 10 dimensions; the same seed gives the same result, another seed
/// other samples; a maximum outside [0, 1] lies at the edge.
#[test]
fn issue_326_ak2_finds_the_maximum_with_the_same_seed() {
    let top: Vec<f64> = (0..10).map(|i| 0.05 + 0.09 * i as f64).collect();
    let mut evals = 0;
    let (x, (), f) = cma_maximize(&[0.5; 10], 200, 3, |x| {
        evals += 1;
        bowl(&top)(x)
    })
    .unwrap();
    for (a, b) in x.iter().zip(&top) {
        assert!((a - b).abs() < 1e-3, "{x:?}");
    }
    assert!(f > -1e-5 && evals <= 1 + 10 * 200, "{f} {evals}");
    let again = cma_maximize(&[0.5; 10], 200, 3, bowl(&top)).unwrap();
    assert_eq!(again.0, x);
    let other = cma_maximize(&[0.5; 10], 3, 4, bowl(&top)).unwrap();
    assert_ne!(other.0, cma_maximize(&[0.5; 10], 3, 3, bowl(&top)).unwrap().0);
    let (x, (), _) = cma_maximize(&[0.5, 0.5], 100, 1, bowl(&[1.5, -0.2])).unwrap();
    assert_eq!(x, vec![1.0, 0.0]);
}

/// Without generations only the starting point (clamped to [0, 1]) is evaluated.
#[test]
fn issue_326_ak2_without_generations_the_starting_point() {
    let mut evals = 0;
    let (x, (), _) = cma_maximize(&[1.4, -0.1], 0, 1, |x| {
        evals += 1;
        bowl(&[0.3, 0.3])(x)
    })
    .unwrap();
    assert_eq!((x, evals), (vec![1.0, 0.0], 1));
}
