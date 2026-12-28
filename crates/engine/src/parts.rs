//! #497: Computes a request in parts that run independently of each other (one Web Worker each in the browser) and
//! merges them into the answer of the undivided computation, bit for bit.
//!
//! [`compute`] and [`merge`] get the same request. Both go through the same code as the undivided computation
//! ([`dispatch::call`]); only the source of the expensive results differs ([`Runs`]): computed here, computed for one
//! part and written down, or read from the parts. Percentiles need the values of all paths, so the parts hold these
//! values and no evaluations.
//!
//! - `run_simulation`: every part takes a range of the return paths (path `i` depends only on the seed and `i`), for
//!   the plan and for every combination of the variations.
//! - `optimize`: every part takes whole searches (one strategy in one property setting), because every step of a search
//!   depends on the one before.
//! - `rerun_paths`: every part takes a range of the requested runs.
//!
//! The bytes of a part are only for [`merge`] of the same program version. They contain no error: a part that fails
//! says so, and merging runs into the same error again.

use std::ops::Range;
use std::path::Path;

use serde_json::Value;

use crate::batch::{self, Bands, PathCache, Paths};
use crate::dispatch;
use crate::message::Message;
use crate::sim::{SimResult, Simulator};
use crate::{Error, Result};

pub(crate) mod wire;
use wire::{Reader, Wire};

/// Commands that can be computed in parts.
pub const DIVISIBLE: [&str; 3] = ["run_simulation", "optimize", "rerun_paths"];

/// Most parts of one request.
pub const MAX_PARTS: usize = 1024;

/// One of `count` parts of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    index: usize,
    count: usize,
}

impl Part {
    /// `None` unless `index < count` and `count` is at most [`MAX_PARTS`].
    pub fn new(index: usize, count: usize) -> Option<Part> {
        (index < count && count <= MAX_PARTS).then_some(Part { index, count })
    }

    /// Share of this part in `n` items: the ranges of all parts follow each other and differ by at most one item.
    pub fn range(self, n: usize) -> Range<usize> {
        let at = |k: usize| (n as u64 * k as u64 / self.count as u64) as usize;
        at(self.index)..at(self.index + 1)
    }

    /// Whole searches are dealt out in turn.
    fn takes(self, unit: usize) -> bool {
        unit % self.count == self.index
    }
}

/// Source of the expensive results of a computation.
pub(crate) enum Runs<'a> {
    /// Undivided: compute everything.
    Whole,
    /// Compute the share of one part and write it down; there is no overall result.
    Part { part: Part, out: Vec<u8>, unit: usize },
    /// Read the results from the parts, in the order of their index.
    Merged {
        parts: Vec<Reader<'a>>,
        unit: usize,
        broken: bool,
    },
}

impl<'a> Runs<'a> {
    fn part(part: Part, request: u64) -> Self {
        let mut out = vec![];
        (request, part.index, part.count).put(&mut out);
        Runs::Part { part, out, unit: 0 }
    }

    /// `None` if the parts are not all the parts of this request.
    fn merged(parts: &[&'a [u8]], request: u64) -> Option<Self> {
        let mut read: Vec<(usize, Reader<'a>)> = parts
            .iter()
            .map(|bytes| {
                let mut r = Reader::new(bytes);
                let (of, index, count) = <(u64, usize, usize)>::read_from(&mut r)?;
                (of == request && count == parts.len()).then_some((index, r))
            })
            .collect::<Option<_>>()?;
        read.sort_by_key(|(index, _)| *index);
        let complete = !read.is_empty() && read.iter().enumerate().all(|(i, (index, _))| i == *index);
        complete.then(|| Runs::Merged {
            parts: read.into_iter().map(|(_, r)| r).collect(),
            unit: 0,
            broken: false,
        })
    }

    /// The paths computed here: for a part its share, otherwise all.
    pub(crate) fn share<'p>(&self, paths: Paths<'p>) -> Paths<'p> {
        match self {
            Runs::Part { part, .. } => {
                let range = part.range(paths.len());
                Paths::Range(Box::new(paths), range)
            }
            _ => paths,
        }
    }

    /// The paths of a share kept in `cache` for the next variant; merging generates no paths.
    pub(crate) fn cached<'p>(&self, paths: Paths<'p>, cache: &'p mut PathCache) -> Paths<'p> {
        match self {
            Runs::Merged { .. } => paths,
            _ => cache.paths(paths),
        }
    }

    /// Results of all `paths` (see [`batch::run_paths`]); `None` in a part. `paths` comes from [`Runs::share`].
    pub(crate) fn summaries(&mut self, sim: &Simulator, paths: &Paths) -> Result<Option<Vec<SimResult>>> {
        match self {
            Runs::Whole => Ok(Some(batch::run_paths(sim, paths))),
            Runs::Part { out, .. } => {
                wire::put_results(&batch::run_paths(sim, paths), out);
                Ok(None)
            }
            Runs::Merged { parts, broken, .. } => read(broken, wire::take_results(parts, paths)).map(Some),
        }
    }

    /// Like [`Runs::summaries`], with the bands per month (see [`batch::run_with_bands`]).
    pub(crate) fn with_bands(&mut self, sim: &Simulator, paths: &Paths) -> Result<Option<(Vec<SimResult>, Bands)>> {
        match self {
            Runs::Whole => Ok(Some(batch::run_with_bands(sim, paths))),
            Runs::Part { out, .. } => {
                let (results, nominal, real) = batch::run_with_totals(sim, paths);
                wire::put_results(&results, out);
                wire::put_columns(&nominal, sim.months(), out);
                wire::put_columns(&real, sim.months(), out);
                Ok(None)
            }
            Runs::Merged { parts, broken, .. } => {
                let mut all = || {
                    let results = wire::take_results(parts, paths)?;
                    let mut bands = wire::take_bands(parts, sim)?;
                    bands.real = Some(Box::new(wire::take_bands(parts, sim)?));
                    Some((results, bands))
                };
                let all = all();
                read(broken, all).map(Some)
            }
        }
    }

    /// Is one of the next searches `units` (counted from the first of the request) computed here?
    pub(crate) fn computes(&self, mut units: Range<usize>) -> bool {
        match self {
            Runs::Whole => true,
            Runs::Part { part, .. } => units.any(|u| part.takes(u)),
            Runs::Merged { .. } => false,
        }
    }

    pub(crate) fn is_part(&self) -> bool {
        matches!(self, Runs::Part { .. })
    }

    pub(crate) fn is_whole(&self) -> bool {
        matches!(self, Runs::Whole)
    }

    /// Result of the next search; `None` in a part. A search that failed in its part is computed again while merging,
    /// which gives its error.
    pub(crate) fn unit<T: Wire>(&mut self, compute: impl FnOnce() -> Result<T>) -> Result<Option<T>> {
        match self {
            Runs::Whole => compute().map(Some),
            Runs::Part { part, out, unit } => {
                if part.takes(*unit) {
                    compute().ok().put(out);
                }
                *unit += 1;
                Ok(None)
            }
            Runs::Merged { parts, unit, broken } => {
                let k = *unit % parts.len();
                *unit += 1;
                match read(broken, Option::<T>::read_from(&mut parts[k]))? {
                    Some(found) => Ok(Some(found)),
                    None => compute().map(Some),
                }
            }
        }
    }

    /// The parts did not fit the request, or something of them is left over after an answer without error.
    fn mismatch(&self, answered: bool) -> bool {
        match self {
            Runs::Merged { parts, broken, .. } => *broken || (answered && parts.iter().any(|r| !r.is_empty())),
            _ => false,
        }
    }
}

/// Notes in `broken` that the parts do not hold what the computation expects.
fn read<T>(broken: &mut bool, found: Option<T>) -> Result<T> {
    found.ok_or_else(|| {
        *broken = true;
        Error::Invalid(mismatch())
    })
}

fn mismatch() -> Message {
    msg!(raw_error, detail = "The parts do not belong to this computation.")
}

fn check_divisible(cmd: &str) -> std::result::Result<(), Message> {
    if DIVISIBLE.contains(&cmd) {
        return Ok(());
    }
    Err(msg!(
        raw_error,
        detail = format!("“{cmd}” cannot be computed in parts.")
    ))
}

/// Fingerprint of a request (FNV-1a), so that parts of an earlier request are not merged by mistake.
fn fingerprint(cmd: &str, args: &Value) -> u64 {
    format!("{cmd} {args}").bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Computes one part of the request `cmd` with `args`; arguments as in [`dispatch::call`].
pub fn compute(
    cmd: &str,
    args: &Value,
    library: &Path,
    fallback: &Path,
    part: Part,
) -> std::result::Result<Vec<u8>, Message> {
    check_divisible(cmd)?;
    let mut runs = Runs::part(part, fingerprint(cmd, args));
    if cmd == "rerun_paths" {
        let details = rerun_part(args, library, fallback, part);
        if let Runs::Part { out, .. } = &mut runs {
            details.put(out);
        }
    } else {
        // An error comes again when merging.
        let _ = dispatch::call_with(cmd, args, library, fallback, &mut runs);
    }
    match runs {
        Runs::Part { out, .. } => Ok(out),
        _ => unreachable!("a part stays a part"),
    }
}

/// Merges all parts of a request (in any order) into its answer as JSON text, the same as that of [`dispatch::call`]
/// except for the measured running time.
pub fn merge(
    cmd: &str,
    args: &Value,
    library: &Path,
    fallback: &Path,
    parts: &[&[u8]],
) -> std::result::Result<String, Message> {
    check_divisible(cmd)?;
    let mut runs = Runs::merged(parts, fingerprint(cmd, args)).ok_or_else(mismatch)?;
    if cmd == "rerun_paths" {
        return merge_reruns(args, library, fallback, runs);
    }
    let answer = dispatch::call_with(cmd, args, library, fallback, &mut runs);
    let answered = answer.as_ref().is_ok_and(|v| v["error"].is_null());
    if runs.mismatch(answered) {
        return Err(mismatch());
    }
    answer.map(|v| v.to_string())
}

/// The runs of this part as JSON text of a list without its brackets; `None` on any error.
fn rerun_part(args: &Value, library: &Path, fallback: &Path, part: Part) -> Option<String> {
    let picks = args["picks"].as_array()?;
    if picks.len() > crate::api::MAX_PICKS {
        return None;
    }
    let mut mine = args.clone();
    mine["picks"] = picks[part.range(picks.len())].into();
    let answer = dispatch::call("rerun_paths", &mine, library, fallback).ok()?;
    if !answer["error"].is_null() {
        return None;
    }
    let list = answer["details"].to_string();
    Some(list[1..list.len() - 1].to_string())
}

/// Joins the texts of the parts: read as numbers, the monthly values could change in the last digit. With a failed
/// part everything is computed again (at most [`crate::api::MAX_PICKS`] runs), which gives the error.
fn merge_reruns(args: &Value, library: &Path, fallback: &Path, runs: Runs) -> std::result::Result<String, Message> {
    let Runs::Merged { mut parts, .. } = runs else {
        return Err(mismatch());
    };
    let lists: Vec<Option<String>> = parts
        .iter_mut()
        .map(|r| Option::<String>::read_from(r).filter(|_| r.is_empty()))
        .collect::<Option<_>>()
        .ok_or_else(mismatch)?;
    match lists.into_iter().collect::<Option<Vec<String>>>() {
        Some(lists) => {
            let filled: Vec<String> = lists.into_iter().filter(|l| !l.is_empty()).collect();
            Ok(format!(r#"{{"details":[{}],"error":null}}"#, filled.join(",")))
        }
        None => dispatch::call("rerun_paths", args, library, fallback).map(|v| v.to_string()),
    }
}

#[cfg(test)]
mod tests;
