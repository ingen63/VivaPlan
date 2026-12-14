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

fn close(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-12, "{a:?} != {b:?}");
    }
}

/// One update of the distribution as in Hansen's tutorial: reference values from an independent computation (numpy,
/// `eigh` for C^(-1/2)) with three parents in 2 dimensions; once with h = 1, once with a long path ps (h = 0).
#[test]
fn issue_326_ak2_update_of_the_distribution() {
    let best = [[0.5, 0.55], [0.45, 0.7], [0.3, 0.62]];
    let parents: Vec<&[f64]> = best.iter().map(|x| x.as_slice()).collect();
    let k = Constants::new(2, 3);
    let state = |ps: [f64; 2]| State {
        mean: vec![0.4, 0.6],
        sigma: 0.3,
        cov: vec![vec![1.2, 0.3], vec![0.3, 0.8]],
        pc: vec![0.05, -0.02],
        ps: ps.to_vec(),
    };
    for (ps, generation, (mean, sigma, ps_after, pc, cov)) in update_cases() {
        let mut st = state(ps);
        let (b, d) = eigen(&st.cov);
        st.update(&k, &parents, (&b, &d), generation);
        close(&st.mean, &mean);
        close(&[st.sigma], &[sigma]);
        close(&st.ps, &ps_after);
        close(&st.pc, &pc);
        close(&[st.cov[0][0], st.cov[0][1], st.cov[1][1]], &cov);
        assert_eq!(st.cov[0][1], st.cov[1][0]);
    }
}

/// Expected mean, sigma, ps, pc and the covariance (upper triangle) after one update.
type Expected = ([f64; 2], f64, [f64; 2], [f64; 2], [f64; 3]);

/// Cases of `issue_326_ak2_update_of_the_distribution`: start path ps, generation and the reference values.
fn update_cases() -> [([f64; 2], usize, Expected); 4] {
    [
        (
            [0.1, 0.2],
            2,
            (
                [0.4700940528639483, 0.5981726406081574],
                0.2386052304053176,
                [0.3183766582557138, 0.05702800151216314],
                [0.32720909992773295, -0.015549890006828906],
                [0.9664227579202236, 0.23417617196819918, 0.6327712980482113],
            ),
        ),
        (
            [3.0, -2.0],
            0,
            (
                [0.4700940528639483, 0.5981726406081574],
                0.3830400932375249,
                [1.9243821948585942, -1.1613210262555391],
                [0.01877227304865868, -0.007508909219463471],
                [1.1094931571954232, 0.2748398793161413, 0.7391367772157346],
            ),
        ),
        // Near the threshold of h: below in the first generation, above with a longer path.
        (
            [2.5, 1.2],
            0,
            (
                [0.4700940528639483, 0.5981726406081574],
                0.3394970556448013,
                [1.6474846885477525, 0.610823014133846],
                [0.32720909992773295, -0.015549890006828906],
                [0.9664227579202236, 0.23417617196819918, 0.6327712980482113],
            ),
        ),
        (
            [3.5, 1.8],
            0,
            (
                [0.4700940528639483, 0.5981726406081574],
                0.39715942650631575,
                [2.2012797011694354, 0.9431000217068557],
                [0.01877227304865868, -0.007508909219463471],
                [1.1094931571954232, 0.2748398793161413, 0.7391367772157346],
            ),
        ),
    ]
}

/// The eigensystem of a matrix with equal diagonal (rotation by 45°).
#[test]
fn issue_326_ak2_eigen_with_equal_diagonal() {
    let (b, d) = eigen(&[vec![2.0, 1.0], vec![1.0, 2.0]]);
    let mut d = d;
    d.sort_by(f64::total_cmp);
    close(&d, &[1.0, 3.0_f64.sqrt()]);
    close(&[b[0][0].abs(), b[1][0].abs()], &[0.5_f64.sqrt(), 0.5_f64.sqrt()]);
}

/// The samples come from the seed of the search with a salt: the first sample of a generation is mean + σ · z with
/// z from the normal distribution (Box-Muller); normal numbers have about 68.3 % within one standard deviation.
#[test]
fn issue_326_ak2_samples_from_the_salted_seed() {
    let mut z = Normal(optimize::Rng(1 ^ SAMPLE_SALT));
    let first = (0.5 + SIGMA_START * z.sample()).clamp(0.0, 1.0);
    let mut seen = vec![];
    cma_maximize(&[0.5], 1, 1, |x| {
        seen.push(x[0]);
        Ok(((), 0.0))
    })
    .unwrap();
    assert_eq!(seen[1], first);
    // Reference values of an independent computation (splitmix64 and Box-Muller in Python).
    let mut z = Normal(optimize::Rng(7));
    close(
        &[z.sample(), z.sample(), z.sample()],
        &[0.9884743323187353, -1.8642558067312274, 0.00392020721518934],
    );
    let inside = (0..100_000).filter(|_| z.sample().abs() < 1.0).count();
    assert!((67_300..69_300).contains(&inside), "{inside}");
}

/// With a flat function the starting point stays the best: a sample must be better, not equal.
#[test]
fn issue_326_ak2_flat_function_keeps_the_start() {
    let (x, (), _) = cma_maximize(&[0.3, 0.7], 5, 2, |_| Ok(((), 1.0))).unwrap();
    assert_eq!(x, vec![0.3, 0.7]);
}

/// The search stops early when the distribution has contracted (σ times the largest axis below 1e-4).
#[test]
fn issue_326_ak2_stops_when_the_distribution_has_contracted() {
    let mut evals = 0;
    cma_maximize(&[0.5], 1000, 1, |x| {
        evals += 1;
        bowl(&[0.3])(x)
    })
    .unwrap();
    assert!(evals < 1 + 4 * 1000, "{evals}");
}

/// #450/AK1, AK2: A zero on the diagonal: the rotation angle comes from the difference of the diagonal entries; the
/// eigenvalues of [[0, 1], [1, 1]] are (1 ± √5) / 2, the negative one counts as 1e-20.
#[test]
fn issue_450_ak1_eigen_with_zero_on_the_diagonal() {
    let (_, d) = eigen(&[vec![0.0, 1.0], vec![1.0, 1.0]]);
    let mut d = d;
    d.sort_by(f64::total_cmp);
    close(&d, &[1e-10, ((1.0 + 5.0_f64.sqrt()) / 2.0).sqrt()]);
}

/// #450/AK1, AK2: The search stops in the generation in which σ times the largest axis falls below 1e-4, not before
/// and not after: the evaluations are fixed by the seed (regression value).
#[test]
fn issue_450_ak1_stop_generation_of_the_contracted_distribution() {
    let mut evals = 0;
    cma_maximize(&[0.5], 1000, 1, |x| {
        evals += 1;
        bowl(&[0.3])(x)
    })
    .unwrap();
    // the start and 25 generations of 4 samples
    assert_eq!(evals, 1 + 4 * 25);
}
