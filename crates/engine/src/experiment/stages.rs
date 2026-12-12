//! #216: Paths of the two stages (search and confirmation); #326: the test outside the sample (`budget.holdout`)
//! splits the series at a year: the search uses the years before it, the confirmation the years from then on.

use std::borrow::Cow;

use super::*;
use crate::market::{self, Freq};

/// #326: Side of the split of a test outside the sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// The years before the split year (search).
    Before,
    /// The years from the split year on (confirmation).
    After,
}

/// #326: The split of a stage: year and side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Split {
    pub(super) year: i32,
    pub(super) side: Side,
}

/// #326: Index of the first value of a series starting at `first` in the year `year`, within `0..=len`.
fn split_index(first: crate::time::YearMonth, freq: Freq, len: usize, year: i32) -> usize {
    let i = match freq {
        Freq::Yearly => i64::from(year) - i64::from(first.year()),
        Freq::Monthly => (i64::from(year) - i64::from(first.year())) * 12 - i64::from(first.month()) + 1,
    };
    i.clamp(0, len as i64) as usize
}

/// #326: The values of one side of the series `ds` split at the year `year`.
pub(super) fn side_data(ds: &DataSet, split: Split) -> DataSet {
    let at = split_index(ds.first, ds.freq, ds.len(), split.year);
    let part = |v: &[f64]| -> Vec<f64> {
        match split.side {
            Side::Before => v[..at.min(v.len())].to_vec(),
            Side::After => v[at.min(v.len())..].to_vec(),
        }
    };
    let first = match (split.side, ds.freq) {
        (Side::Before, _) => ds.first,
        (Side::After, Freq::Yearly) => ds.first.plus(12 * at as i32),
        (Side::After, Freq::Monthly) => ds.first.plus(at as i32),
    };
    let stock_series = ds.stock_series.as_ref().map(|s| {
        let at = split_index(s.first, s.freq, s.values.len(), split.year);
        let (values, first) = match split.side {
            Side::Before => (s.values[..at].to_vec(), s.first),
            Side::After => (
                s.values[at..].to_vec(),
                s.first.plus(if s.freq == Freq::Yearly { 12 } else { 1 } * at as i32),
            ),
        };
        market::StockSeries {
            freq: s.freq,
            first,
            values,
        }
    });
    DataSet {
        name: ds.name.clone(),
        meta: ds.meta.clone(),
        freq: ds.freq,
        first,
        stocks: part(&ds.stocks),
        bonds: part(&ds.bonds),
        inflation: part(&ds.inflation),
        saron: ds.saron.as_deref().map(part),
        yield10: ds.yield10.as_deref().map(part),
        stock_series,
    }
}

/// #326: The series of a stage: with a split and Monte Carlo · historical the values of its side, otherwise the
/// whole series (the start dates are chosen in [`stage_source`]).
pub(super) fn stage_data<'d>(p: &Plan, data: Option<&'d DataSet>, split: Option<Split>) -> Option<Cow<'d, DataSet>> {
    match (split, data) {
        (Some(s), Some(ds)) if p.returns.source == ReturnSource::Bootstrap => Some(Cow::Owned(side_data(ds, s))),
        (_, ds) => ds.map(Cow::Borrowed),
    }
}

/// Paths of a stage. Without a split as [`batch::path_source`]; with a split Monte Carlo · historical draws from the
/// series of its side (`data`, see [`stage_data`]), the historical returns take the start dates of the series in the
/// years of its side.
pub(super) fn stage_source<'a>(
    p: &Plan,
    sim: &'a Simulator,
    data: Option<&'a DataSet>,
    split: Option<Split>,
) -> Result<Paths<'a>> {
    let Some(split) = split else {
        return batch::path_source(p, sim, data);
    };
    let empty = || {
        Error::Invalid(msg!(
            experiment_holdout_empty,
            path = "budget.holdout",
            year = split.year
        ))
    };
    match p.returns.source {
        ReturnSource::Bootstrap if data.is_some_and(DataSet::is_empty) => Err(empty()),
        ReturnSource::Bootstrap => batch::path_source(p, sim, data),
        ReturnSource::Rolling | ReturnSource::Historical => {
            let ds = data.ok_or_else(|| Error::Invalid(msg!(historical_series_missing)))?;
            let starts: Vec<_> = market::rolling_starts(ds, sim.start, sim.months())
                .into_iter()
                .filter(|s| (s.year() < split.year) == (split.side == Side::Before))
                .collect();
            if starts.is_empty() {
                return Err(empty());
            }
            starts
                .into_iter()
                .map(|s| market::historical_path(ds, s, sim.start, sim.months(), &p.returns.extrapolation, &sim.fixed))
                .collect::<Result<Vec<_>>>()
                .map(Paths::List)
        }
        _ => Err(Error::Invalid(msg!(experiment_holdout_source, path = "budget.holdout"))),
    }
}

/// The split of the stage `side` of the experiment (`None` without a test outside the sample).
pub(super) fn split_of(exp: &Experiment, side: Side) -> Option<Split> {
    exp.budget.holdout.map(|h| Split {
        year: h.split_year,
        side,
    })
}

/// Plans and paths of the search and of the confirmation.
pub(super) struct Sources<'a> {
    pub(super) fit_plan: Plan,
    pub(super) check_plan: Plan,
    pub(super) fit: Paths<'a>,
    pub(super) check: Paths<'a>,
}

/// Plans and paths of both stages (`fit_data`, `check_data`: their series, see [`stage_data`]); with Monte Carlo paths
/// at most as many paths as fit into memory.
pub(super) fn sources<'a>(
    ctx: &Context,
    p: &Plan,
    sim: &'a Simulator,
    (fit_data, check_data): (Option<&'a DataSet>, Option<&'a DataSet>),
) -> std::result::Result<Sources<'a>, Vec<Message>> {
    let budget = &ctx.exp.budget;
    let stage_plan = |n: usize, offset: u64| -> Result<Plan> {
        serde_json::from_value(optimize::with_paths(&ctx.base, n, offset))
            .map_err(|e| Error::Invalid(msg!(raw_error, detail = e.to_string())))
    };
    let (fit_plan, check_plan) = match (
        stage_plan(budget.paths, 0),
        stage_plan(budget.confirm_paths, optimize::CHECK_SEED_OFFSET),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Err(vec![e.message()]),
    };
    let (fit, check) = stage_source(&fit_plan, sim, fit_data, split_of(ctx.exp, Side::Before))
        .and_then(|f| stage_source(&check_plan, sim, check_data, split_of(ctx.exp, Side::After)).map(|c| (f, c)))
        .map_err(|e| vec![e.message()])?;
    let max_paths = crate::validate::MAX_PATH_MONTHS / sim.months().max(1) as u64;
    if monte_carlo(p) {
        if let Some(&n) = [budget.paths, budget.confirm_paths]
            .iter()
            .find(|&&n| n as u64 > max_paths)
        {
            return Err(vec![msg!(
                paths_memory,
                paths = n as u64,
                months = sim.months(),
                max = max_paths
            )]);
        }
    }
    Ok(Sources {
        fit_plan,
        check_plan,
        fit,
        check,
    })
}

/// The paths are generated (Monte Carlo): the confirmation runs on other paths than the search.
pub(super) fn monte_carlo(p: &Plan) -> bool {
    matches!(p.returns.source, ReturnSource::Bootstrap | ReturnSource::Parametric)
}

#[cfg(test)]
mod tests;
