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

/// A part of the space without further choice: fixed values, ranges (pattern search) and couplings.
#[derive(Clone, Debug, Default)]
pub(super) struct Branch {
    pub(super) fixed: Vec<(String, Value)>,
    pub(super) ranges: Vec<(String, f64, f64)>,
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
            couples: cat(&self.couples, &other.couples),
            grid: cat(&self.grid, &other.grid),
        }
    }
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

/// Assignments `path=value` for the field paths of #207.
pub(super) fn assignments(settings: &[(String, Value)]) -> Vec<String> {
    settings.iter().map(|(p, v)| format!("{p}={v}")).collect()
}

/// The values of a variant: fixed values, the point `x` in the ranges, then the coupled values.
pub(super) fn settings_of(b: &Branch, x: &[f64], set: &BTreeMap<String, Value>) -> Result<Vec<(String, Value)>> {
    let mut out: Vec<(String, Value)> = b.fixed.clone();
    out.extend(b.ranges.iter().zip(x).map(|((p, _, _), v)| (p.clone(), json!(v))));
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
