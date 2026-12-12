//! #216: Space of variations: branches of lists, ranges, groups and coupled values, their count and the
//! settings of a variant (#401: module of `experiment`).

use super::*;

/// A coupled value: `path` = value of `follows` + `offset`.
#[derive(Clone, Debug)]
struct Couple {
    path: String,
    follows: String,
    offset: f64,
}

/// #326: Weights on a simplex in the searches: one coordinate in [0, 1] per field path, scaled to the sum `total`.
#[derive(Clone, Debug)]
pub(super) struct Simplex {
    pub(super) paths: Vec<String>,
    pub(super) total: f64,
}

/// A part of the space without further choice: fixed values, ranges and simplexes (searches) and couplings.
#[derive(Clone, Debug, Default)]
pub(super) struct Branch {
    pub(super) fixed: Vec<(String, Value)>,
    pub(super) ranges: Vec<(String, f64, f64)>,
    /// #326: Simplexes of the searches; their coordinates follow those of the ranges.
    pub(super) simplexes: Vec<Simplex>,
    couples: Vec<Couple>,
    /// Numeric variations of this branch with their values (hint «at the edge of the grid»).
    pub(super) grid: Vec<(String, Vec<f64>)>,
}

fn cat<T: Clone>(a: &[T], b: &[T]) -> Vec<T> {
    a.iter().chain(b).cloned().collect()
}

impl Branch {
    fn merged(&self, other: &Branch) -> Branch {
        Branch {
            fixed: cat(&self.fixed, &other.fixed),
            ranges: cat(&self.ranges, &other.ranges),
            simplexes: cat(&self.simplexes, &other.simplexes),
            couples: cat(&self.couples, &other.couples),
            grid: cat(&self.grid, &other.grid),
        }
    }

    /// #326: Bounds of the continuous dimensions of the searches: the ranges, then [0, 1] per weight of a simplex.
    pub(super) fn bounds(&self) -> Vec<(f64, f64)> {
        let weights = self.simplexes.iter().map(|s| s.paths.len()).sum();
        self.ranges
            .iter()
            .map(|r| (r.1, r.2))
            .chain(std::iter::repeat_n((0.0, 1.0), weights))
            .collect()
    }
}

/// #326: Number of the points of a simplex with `k` weights in `n` steps: C(n + k − 1, k − 1) (saturating).
pub(super) fn simplex_count(k: usize, n: u64) -> u128 {
    if k == 0 {
        return 1;
    }
    let mut c: u128 = 1;
    for i in 1..k as u128 {
        // C(n + i, i) = C(n + i − 1, i − 1) · (n + i) / i, exact in every step
        c = c.saturating_mul(u128::from(n) + i) / i;
    }
    c
}

/// #326: Number of steps of a simplex (`total` / `step`, rounded); 0 without a valid step.
pub(super) fn simplex_steps(total: f64, step: f64) -> u64 {
    let n = (total / step).round();
    if n.is_finite() && n >= 0.0 {
        n as u64
    } else {
        0
    }
}

/// #326: All points of a simplex with `k` weights as multiples of 1/`n`, in lexicographic order.
fn simplex_points(k: usize, n: u64) -> Vec<Vec<u64>> {
    if k <= 1 {
        return vec![vec![n; k]];
    }
    (0..=n)
        .rev()
        .flat_map(|first| {
            simplex_points(k - 1, n - first).into_iter().map(move |mut rest| {
                rest.insert(0, first);
                rest
            })
        })
        .collect()
}

/// #326: The weights of a simplex for the coordinates `x` (each in [0, 1]): scaled to the sum `total`; equal parts if
/// all are 0.
pub(super) fn simplex_weights(x: &[f64], total: f64) -> Vec<f64> {
    let x: Vec<f64> = x.iter().map(|v| v.clamp(0.0, 1.0)).collect();
    let sum: f64 = x.iter().sum();
    if sum <= 0.0 {
        return vec![tidy(total / x.len().max(1) as f64); x.len()];
    }
    x.iter().map(|v| tidy(v / sum * total)).collect()
}

/// Rounded to 12 decimals (a range in steps without binary noise: 0.1 + 0.2 = 0.3).
fn tidy(x: f64) -> f64 {
    (x * 1e12).round() / 1e12
}

/// Index of the last value of a range [from, to, step]; 0 for a range without a valid step (step 0, negative or
/// not finite), which the check reports.
fn last_index([from, to, step]: [f64; 3]) -> u64 {
    let n = ((to - from) / step + 1e-9).floor();
    // `as` turns a negative count into 0 and caps a huge one at u64::MAX
    if n.is_finite() {
        n as u64
    } else {
        0
    }
}

/// Value number `i` of a range [from, to, step].
fn step_value([from, _, step]: [f64; 3], i: u64) -> f64 {
    tidy(from + i as f64 * step)
}

/// Values of a range [from, to, step].
pub(super) fn steps(r: [f64; 3]) -> Vec<f64> {
    (0..=last_index(r)).map(|i| step_value(r, i)).collect()
}

/// Last value of a range [from, to, step], without listing the values before it.
pub(super) fn last_step(r: [f64; 3]) -> f64 {
    step_value(r, last_index(r))
}

/// Number of variants of the grid (saturating).
pub(super) fn count(vary: &[Variation]) -> u128 {
    vary.iter().fold(1u128, |acc, d| {
        let n = if let Some(g) = &d.group {
            g.iter().map(|m| count(&m.vary)).fold(0u128, u128::saturating_add)
        } else if let Some(paths) = &d.simplex {
            simplex_count(
                paths.len(),
                simplex_steps(d.total.unwrap_or(1.0), d.step.unwrap_or(f64::NAN)),
            )
        } else if let Some(v) = &d.values {
            v.len() as u128
        } else if let Some(r) = d.range {
            u128::from(last_index(r)) + 1
        } else {
            1
        };
        acc.saturating_mul(n).min(u128::from(u64::MAX))
    })
}

/// Branches of the space; with `grid` the ranges become values.
pub(super) fn expand(vary: &[Variation], grid: bool) -> Vec<Branch> {
    let mut out = vec![Branch::default()];
    for d in vary {
        let options: Vec<Branch> = if let Some(g) = &d.group {
            g.iter()
                .flat_map(|m| {
                    let set: Vec<(String, Value)> = m.set.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                    expand(&m.vary, grid).into_iter().map(move |b| Branch {
                        fixed: set.iter().cloned().chain(b.fixed).collect(),
                        ..b
                    })
                })
                .collect()
        } else if let Some(paths) = &d.simplex {
            simplex_options(paths, d, grid)
        } else {
            let path = d.path.clone().unwrap_or_default();
            if let Some(f) = &d.follows {
                vec![Branch {
                    couples: vec![Couple {
                        path,
                        follows: f.clone(),
                        offset: d.offset.unwrap_or(0.0),
                    }],
                    ..Branch::default()
                }]
            } else if let (Some([lo, hi, _]), false) = (d.range, grid) {
                vec![Branch {
                    ranges: vec![(path, lo, hi)],
                    ..Branch::default()
                }]
            } else {
                let values: Vec<Value> = match (&d.values, d.range) {
                    (Some(v), _) => v.clone(),
                    (None, Some(r)) => steps(r).into_iter().map(Value::from).collect(),
                    _ => vec![],
                };
                let numbers: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
                let grid_dim = (numbers.len() == values.len()).then(|| (path.clone(), numbers));
                values
                    .into_iter()
                    .map(|v| Branch {
                        fixed: vec![(path.clone(), v)],
                        grid: grid_dim.clone().into_iter().collect(),
                        ..Branch::default()
                    })
                    .collect()
            }
        };
        out = out.iter().flat_map(|b| options.iter().map(|o| b.merged(o))).collect();
    }
    out
}

/// #326: The branches of a simplex: in the grid one per point, in the searches one with the simplex.
fn simplex_options(paths: &[String], d: &Variation, grid: bool) -> Vec<Branch> {
    let total = d.total.unwrap_or(1.0);
    if !grid {
        return vec![Branch {
            simplexes: vec![Simplex {
                paths: paths.to_vec(),
                total,
            }],
            ..Branch::default()
        }];
    }
    let n = simplex_steps(total, d.step.unwrap_or(f64::NAN));
    simplex_points(paths.len(), n)
        .into_iter()
        .map(|point| Branch {
            fixed: paths
                .iter()
                .zip(point)
                .map(|(p, i)| (p.clone(), json!(tidy(total * i as f64 / n.max(1) as f64))))
                .collect(),
            ..Branch::default()
        })
        .collect()
}

/// Assignments `path=value` for the field paths of #207.
pub(super) fn assignments(settings: &[(String, Value)]) -> Vec<String> {
    settings.iter().map(|(p, v)| format!("{p}={v}")).collect()
}

/// The values of a variant: fixed values, the point `x` in the ranges and simplexes, then the coupled values.
pub(super) fn settings_of(b: &Branch, x: &[f64], set: &BTreeMap<String, Value>) -> Result<Vec<(String, Value)>> {
    let mut out: Vec<(String, Value)> = b.fixed.clone();
    out.extend(b.ranges.iter().zip(x).map(|((p, _, _), v)| (p.clone(), json!(v))));
    let mut rest = x.get(b.ranges.len()..).unwrap_or(&[]);
    for s in &b.simplexes {
        let (mine, next) = rest.split_at(s.paths.len().min(rest.len()));
        let weights = simplex_weights(mine, s.total);
        out.extend(s.paths.iter().cloned().zip(weights.into_iter().map(Value::from)));
        rest = next;
    }
    for c in &b.couples {
        let base = out
            .iter()
            .rev()
            .find(|(p, _)| *p == c.follows)
            .map(|(_, v)| v)
            .or_else(|| set.get(&c.follows))
            .and_then(Value::as_f64)
            .ok_or_else(|| {
                Error::Invalid(msg!(
                    experiment_follows_number,
                    path = c.path.as_str(),
                    follows = c.follows.as_str()
                ))
            })?;
        out.push((c.path.clone(), json!(tidy(base + c.offset))));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
