//! #335: Spending per month with the estimated taxes, per row of the spending, for the hint in the editor.
//!
//! The estimate comes from one run with fixed returns (as the preview, but independent of it): the taxes on income
//! and wealth of the first full calendar year in which the row applies, in prices of the start month, as in the
//! annual values.

use crate::message::Message;
use crate::model::{Plan, Series, SeriesDef};
use crate::resolve::Resolver;
use crate::sim::MonthRecord;
use crate::time::YearMonth;
use serde::Serialize;

/// Hint of one row of the spending: either year and amount per month with the taxes, or the reason without a number.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingTax {
    /// Index of the row (`flows.spending.rows.<row>`; 0 for a single value).
    pub row: usize,
    /// First full calendar year in which the row applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// Entered amount per month plus the estimated taxes of the year / 12, in prices of the start month.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly: Option<f64>,
    /// Why there is no number (AK3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Message>,
}

/// Rows of the spending with their value and the months in which they apply (`from` inclusive, `until` exclusive,
/// `None` = to the end). Only a single value and steps over time have rows; other forms have no hint.
fn rows(plan: &Plan, r: &Resolver) -> Vec<(usize, f64, Option<YearMonth>, Option<YearMonth>)> {
    let start = r.milestone("start").ok();
    match &plan.flows.spending {
        Series::Number(x) | Series::Def(SeriesDef::Const { value: x }) => vec![(0, *x, start, None)],
        Series::Def(SeriesDef::Timed { rows }) => {
            let from: Vec<Option<YearMonth>> = rows.iter().map(|x| r.resolve(&x.from).ok().flatten()).collect();
            rows.iter()
                .enumerate()
                .map(|(i, x)| {
                    let until = from[i].and_then(|f| from.iter().flatten().filter(|g| **g > f).min().copied());
                    (i, x.value, from[i], until)
                })
                .collect()
        }
        _ => vec![],
    }
}

/// First calendar year from `from` on (not before the run) that lies completely before `until` and in the run.
fn first_full_year(from: YearMonth, until: Option<YearMonth>, records: &[MonthRecord]) -> Option<i32> {
    let f = from.max(records.first()?.month);
    let year = if f.month() == 1 { f.year() } else { f.year() + 1 };
    let december = YearMonth::new(year, 12);
    (december <= records.last()?.month && until.is_none_or(|u| u > december)).then_some(year)
}

/// Index of every row of the spending (also when its points in time cannot be resolved).
pub fn row_indices(plan: &Plan) -> Vec<usize> {
    match &plan.flows.spending {
        Series::Number(_) | Series::Def(SeriesDef::Const { .. }) => vec![0],
        Series::Def(SeriesDef::Timed { rows }) => (0..rows.len()).collect(),
        _ => vec![],
    }
}

/// #335/AK3: every row with the reason why there is no number (milestones not resolvable).
pub fn all_without(plan: &Plan, reason: &Message) -> Vec<SpendingTax> {
    row_indices(plan)
        .into_iter()
        .map(|row| SpendingTax {
            row,
            year: None,
            monthly: None,
            reason: Some(reason.clone()),
        })
        .collect()
}

/// #335/AK1–AK3: the hint of every row. `run` is the run with fixed returns, or the reason why there is none (an
/// error in the section Taxes or of the plan).
pub fn spending_taxes(plan: &Plan, r: &Resolver, run: Result<&[MonthRecord], Message>) -> Vec<SpendingTax> {
    let rows = rows(plan, r);
    let records = match run {
        Ok(records) => records,
        Err(reason) => {
            return rows
                .into_iter()
                .map(|(row, ..)| SpendingTax {
                    row,
                    year: None,
                    monthly: None,
                    reason: Some(reason.clone()),
                })
                .collect()
        }
    };
    let taxes = crate::digest::year_taxes(records);
    // #335: spending without inflation is nominal: in prices of the start month with the mean price index of the year
    let nominal = !crate::indexation::Indexation::of(plan).spending;
    let today = |value: f64, y: i32| {
        let idx: Vec<f64> = records
            .iter()
            .filter(|m| m.month.year() == y)
            .map(|m| m.price_index)
            .collect();
        let mean = idx.iter().sum::<f64>() / idx.len().max(1) as f64;
        if nominal && mean > 0.0 {
            value / mean
        } else {
            value
        }
    };
    rows.into_iter()
        .map(|(row, value, from, until)| {
            let year = from.and_then(|f| first_full_year(f, until, records));
            match year.and_then(|y| taxes.iter().find(|t| t.0 == y)) {
                Some(&(y, tax)) => SpendingTax {
                    row,
                    year: Some(y),
                    monthly: Some(today(value, y) + tax / 12.0),
                    reason: None,
                },
                None => SpendingTax {
                    row,
                    year: None,
                    monthly: None,
                    reason: Some(msg!(spending_tax_no_full_year)),
                },
            }
        })
        .collect()
}
