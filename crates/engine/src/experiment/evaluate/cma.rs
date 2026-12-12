//! #326: Search `cma`: CMA-ES (evolution strategy with an adapted covariance, after Hansen's tutorial) in the continuous
//! dimensions of a branch (ranges and weights of simplexes), scaled to [0, 1]. A sample outside is set to the edge and
//! counts there (also in the update of the distribution). The variants of a generation run one after the other on
//! the paths of the stage; the samples come from the seed of the search, so the same seed gives the same result.

use super::*;

/// Step size at the start, in the scaled dimensions.
const SIGMA_START: f64 = 0.3;

/// The search stops when the largest step of the distribution falls below this (scaled).
const SIGMA_STOP: f64 = 1e-4;

/// Salt of the seed of the samples (other numbers than the starting points of the pattern search).
const SAMPLE_SALT: u64 = 0x00C3_A0E5;

/// Population of CMA-ES in `n` dimensions: 4 + ⌊3 ln n⌋.
pub(super) fn population(n: usize) -> usize {
    4 + (3.0 * (n.max(1) as f64).ln()).floor() as usize
}

/// Evaluations of `cma` over all branches with `generations` generations: per branch the starting point and a
/// population per generation (one evaluation without continuous dimensions).
pub(super) fn cma_evals(branches: &[Branch], generations: usize) -> usize {
    branches
        .iter()
        .map(|b| match b.bounds().len() {
            0 => 1,
            n => 1 + population(n) * generations,
        })
        .sum()
}

/// #326/AK2: At most [`CMA_MAX_DIMENSIONS`] continuous dimensions per branch; at most 20 messages.
pub(super) fn check_dimensions(branches: &[Branch]) -> std::result::Result<(), Vec<Message>> {
    let errors: Vec<Message> = branches
        .iter()
        .enumerate()
        .map(|(i, b)| (i, b.bounds().len()))
        .filter(|&(_, n)| n > CMA_MAX_DIMENSIONS)
        .take(20)
        .map(|(i, n)| {
            msg!(
                experiment_cma_dimensions,
                variant = i + 1,
                max = CMA_MAX_DIMENSIONS,
                count = n
            )
        })
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Normally distributed numbers (Box-Muller) from the generator of the optimization.
struct Normal(optimize::Rng);

impl Normal {
    fn sample(&mut self) -> f64 {
        let u1 = 1.0 - self.0.next();
        let u2 = self.0.next();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }
}

fn identity(n: usize) -> Vec<Vec<f64>> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect()
}

/// Eigenvectors (columns of the first matrix) and the roots of the eigenvalues of the symmetric matrix `c` (cyclic
/// Jacobi method; eigenvalues below 1e-20 count as 1e-20).
pub(super) fn eigen(c: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<f64>) {
    let n = c.len();
    let mut a = c.to_vec();
    let mut v = identity(n);
    // Rotation of the columns p and q (`columns`) or of the rows p and q.
    let rotate = |m: &mut Vec<Vec<f64>>, p: usize, q: usize, cs: f64, sn: f64, columns: bool| {
        let turn = |x: f64, y: f64| (cs * x - sn * y, sn * x + cs * y);
        if columns {
            for row in m.iter_mut() {
                (row[p], row[q]) = turn(row[p], row[q]);
            }
        } else {
            let (rp, rq) = (m[p].clone(), m[q].clone());
            for (k, (x, y)) in rp.into_iter().zip(rq).enumerate() {
                (m[p][k], m[q][k]) = turn(x, y);
            }
        }
    };
    for _ in 0..100 {
        let off: f64 = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
            .map(|(i, j)| a[i][j] * a[i][j])
            .sum();
        if off < 1e-30 {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let cs = 1.0 / (t * t + 1.0).sqrt();
                let sn = t * cs;
                rotate(&mut a, p, q, cs, sn, true);
                rotate(&mut a, p, q, cs, sn, false);
                rotate(&mut v, p, q, cs, sn, true);
            }
        }
    }
    let d = (0..n).map(|i| a[i][i].max(1e-20).sqrt()).collect();
    (v, d)
}

/// Constants of CMA-ES in `n` dimensions with `mu` parents.
struct Constants {
    weights: Vec<f64>,
    mueff: f64,
    cc: f64,
    cs: f64,
    c1: f64,
    cmu: f64,
    damps: f64,
    chi_n: f64,
}

impl Constants {
    fn new(n: usize, mu: usize) -> Constants {
        let raw: Vec<f64> = (1..=mu).map(|i| (mu as f64 + 0.5).ln() - (i as f64).ln()).collect();
        let sum: f64 = raw.iter().sum();
        let weights: Vec<f64> = raw.iter().map(|w| w / sum).collect();
        let mueff = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();
        let nf = n as f64;
        let cs = (mueff + 2.0) / (nf + mueff + 5.0);
        let c1 = 2.0 / ((nf + 1.3).powi(2) + mueff);
        Constants {
            cc: (4.0 + mueff / nf) / (nf + 4.0 + 2.0 * mueff / nf),
            cs,
            c1,
            cmu: (1.0 - c1).min(2.0 * (mueff - 2.0 + 1.0 / mueff) / ((nf + 2.0).powi(2) + mueff)),
            damps: 1.0 + 2.0 * (((mueff - 1.0) / (nf + 1.0)).sqrt() - 1.0).max(0.0) + cs,
            chi_n: nf.sqrt() * (1.0 - 1.0 / (4.0 * nf) + 1.0 / (21.0 * nf * nf)),
            weights,
            mueff,
        }
    }
}

/// State of the distribution: mean, step size, covariance and evolution paths.
struct State {
    mean: Vec<f64>,
    sigma: f64,
    cov: Vec<Vec<f64>>,
    pc: Vec<f64>,
    ps: Vec<f64>,
}

impl State {
    /// Update after a generation with the parents `best` (best first) and the eigensystem `(b, d)` of the covariance.
    fn update(&mut self, k: &Constants, best: &[&[f64]], (b, d): (&[Vec<f64>], &[f64]), generation: usize) {
        let n = self.mean.len();
        let old = std::mem::replace(
            &mut self.mean,
            (0..n)
                .map(|i| best.iter().zip(&k.weights).map(|(x, w)| w * x[i]).sum())
                .collect(),
        );
        let step: Vec<f64> = (0..n).map(|i| (self.mean[i] - old[i]) / self.sigma).collect();
        // C^(-1/2) · step = B · D^(-1) · Bᵀ · step
        let bt: Vec<f64> = (0..n)
            .map(|j| (0..n).map(|i| b[i][j] * step[i]).sum::<f64>() / d[j])
            .collect();
        let a = (k.cs * (2.0 - k.cs) * k.mueff).sqrt();
        for (ps, row) in self.ps.iter_mut().zip(b) {
            *ps = (1.0 - k.cs) * *ps + a * row.iter().zip(&bt).map(|(x, y)| x * y).sum::<f64>();
        }
        let ps_norm = self.ps.iter().map(|x| x * x).sum::<f64>().sqrt();
        let decay = (1.0 - (1.0 - k.cs).powi(2 * (generation as i32 + 1))).sqrt();
        let h = if ps_norm / decay / k.chi_n < 1.4 + 2.0 / (n as f64 + 1.0) {
            1.0
        } else {
            0.0
        };
        let a = (k.cc * (2.0 - k.cc) * k.mueff).sqrt();
        for (pc, s) in self.pc.iter_mut().zip(&step) {
            *pc = (1.0 - k.cc) * *pc + h * a * s;
        }
        let ys: Vec<Vec<f64>> = best
            .iter()
            .map(|x| (0..n).map(|i| (x[i] - old[i]) / self.sigma).collect())
            .collect();
        for i in 0..n {
            for j in 0..n {
                let rank_mu: f64 = ys.iter().zip(&k.weights).map(|(y, w)| w * y[i] * y[j]).sum();
                let rank_one = self.pc[i] * self.pc[j] + (1.0 - h) * k.cc * (2.0 - k.cc) * self.cov[i][j];
                self.cov[i][j] = (1.0 - k.c1 - k.cmu) * self.cov[i][j] + k.c1 * rank_one + k.cmu * rank_mu;
            }
        }
        self.sigma = (self.sigma * ((k.cs / k.damps) * (ps_norm / k.chi_n - 1.0)).exp()).min(1.0);
    }
}

/// Searches the maximum of `eval` in [0, 1]ⁿ from `x0` over at most `generations` generations with the seed `seed`.
/// Result: the best point, its extra value and its fitness (the starting point included).
pub(super) fn cma_maximize<T>(
    x0: &[f64],
    generations: usize,
    seed: u64,
    mut eval: impl FnMut(&[f64]) -> Result<(T, f64)>,
) -> Result<(Vec<f64>, T, f64)> {
    let n = x0.len();
    let clamp = |x: Vec<f64>| -> Vec<f64> { x.into_iter().map(|v| v.clamp(0.0, 1.0)).collect() };
    let start = clamp(x0.to_vec());
    let (t, f) = eval(&start)?;
    let mut best = (start.clone(), t, f);
    let (lambda, mu) = (population(n), population(n) / 2);
    let k = Constants::new(n, mu);
    let mut st = State {
        mean: start,
        sigma: SIGMA_START,
        cov: identity(n),
        pc: vec![0.0; n],
        ps: vec![0.0; n],
    };
    let mut rng = Normal(optimize::Rng(seed ^ SAMPLE_SALT));
    for g in 0..generations {
        let (b, d) = eigen(&st.cov);
        let mut pop = Vec::with_capacity(lambda);
        for _ in 0..lambda {
            let z: Vec<f64> = (0..n).map(|_| rng.sample()).collect();
            let x = clamp(
                (0..n)
                    .map(|i| st.mean[i] + st.sigma * (0..n).map(|j| b[i][j] * d[j] * z[j]).sum::<f64>())
                    .collect(),
            );
            let (t, f) = eval(&x)?;
            pop.push((x, t, f));
        }
        pop.sort_by(|a, b| b.2.total_cmp(&a.2));
        let parents: Vec<&[f64]> = pop[..mu].iter().map(|p| p.0.as_slice()).collect();
        st.update(&k, &parents, (&b, &d), g);
        let top = pop.into_iter().next().expect("population of at least 4");
        if top.2 > best.2 {
            best = top;
        }
        let spread = d.iter().copied().fold(0.0, f64::max);
        if st.sigma * spread < SIGMA_STOP {
            break;
        }
    }
    Ok(best)
}

impl Run<'_> {
    /// #326/AK2: Search `cma` in the continuous dimensions of the branch `b`, from the plan's values (the middle if a
    /// value is missing or outside); hints for values at the edge of a range.
    pub(super) fn cma_search(
        &self,
        b: &Branch,
        stage: &Stage,
        evaluations: &mut usize,
        hints: &mut Vec<Message>,
    ) -> Result<(Settings, Values, f64)> {
        let (ctx, exp) = (self.ctx, self.ctx.exp);
        let bounds = b.bounds();
        let values = start_values(b, &ctx.plan(&b.fixed)?);
        let x0 = starting_points(&bounds, &values, exp.search.seed, 0).swap_remove(0);
        let unit: Vec<f64> = x0
            .iter()
            .zip(&bounds)
            .map(|(x, (lo, hi))| if hi > lo { (x - lo) / (hi - lo) } else { 0.0 })
            .collect();
        let scaled =
            |u: &[f64]| -> Vec<f64> { u.iter().zip(&bounds).map(|(u, (lo, hi))| lo + u * (hi - lo)).collect() };
        let (u, (s, v), f) = cma_maximize(&unit, self.generations.get(), exp.search.seed, |u| {
            *evaluations += 1;
            let s = settings_of(b, &scaled(u), &exp.set)?;
            let v = ctx.run(&ctx.plan(&s)?, stage)?;
            let f = ctx.fitness(&v);
            Ok(((s, v), f))
        })?;
        range_edge_hints(b, &scaled(&u), hints);
        Ok((s, v, f))
    }
}

#[cfg(test)]
mod tests;
