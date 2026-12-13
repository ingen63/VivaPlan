//! Validation of a plan: errors prevent the simulation, warnings do not.
//!
//! #317: one file per section of the editor; [`check`] calls the sections in a fixed order, which is the order of the
//! messages.

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::message::{arg, Arg, Message};
use crate::model::{Plan, Series, SeriesDef, SeriesRow};
use crate::resolve::{Curve, Resolver};
use crate::time::{TimeRef, YearMonth};

mod experiment;
mod flows;
mod household;
mod pension;
mod pillar3a;
mod realestate;
mod returns;
mod taxes;
mod withdrawal;

/// #139: Monte Carlo computes at most this many path-months (paths × months of the plan): the bands keep the wealth per
/// path and month (nominal and real as `f32`). Measured at the limit (1.12.2026, #376): heaviest test plan (married
/// couple, four properties, 100 years) about 430 MB, couple over 30 years about 550 MB. Above it the app crashed at
/// 1'000'000 paths for lack of memory.
pub const MAX_PATH_MONTHS: u64 = 50_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// Serialized as `{ severity, section, message, code, params, field? }`: `message` is the German text, `code` and
/// `params` let the user interface translate it (#171).
#[derive(Clone, Debug)]
pub struct Issue {
    pub severity: Severity,
    /// Section in the editor (`general`, `milestones`, `pension`, `flows`, `wealth`, `returns`,
    /// `withdrawal`, `optimize`, `taxes`, `realestate`).
    pub section: &'static str,
    pub message: Message,
    /// Path of the affected field in the plan (for example `household.persons.0.name`); the user interface then shows the
    /// message right at the field.
    pub field: Option<String>,
}

impl Serialize for Issue {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("severity", &self.severity)?;
        m.serialize_entry("section", self.section)?;
        m.serialize_entry("message", self.message.text())?;
        m.serialize_entry("code", self.message.code())?;
        m.serialize_entry("params", &self.message.params())?;
        if let Some(f) = &self.field {
            m.serialize_entry("field", f)?;
        }
        m.end()
    }
}

/// #171: A name of the validation (series, point in time) as a parameter of a message.
fn term(m: Message) -> Arg {
    arg(&m)
}

struct Issues(Vec<Issue>);

impl Issues {
    fn push(&mut self, severity: Severity, section: &'static str, message: Message, field: Option<String>) {
        self.0.push(Issue {
            severity,
            section,
            message,
            field,
        });
    }
    fn err(&mut self, section: &'static str, message: Message) {
        self.push(Severity::Error, section, message, None);
    }
    /// Error at a specific field of the plan.
    fn err_at(&mut self, section: &'static str, field: impl Into<String>, message: Message) {
        self.push(Severity::Error, section, message, Some(field.into()));
    }
    /// Warning at a specific field of the plan.
    fn warn_at(&mut self, section: &'static str, field: impl Into<String>, message: Message) {
        self.push(Severity::Warning, section, message, Some(field.into()));
    }
    fn warn(&mut self, section: &'static str, message: Message) {
        self.push(Severity::Warning, section, message, None);
    }
}

pub fn validate(plan: &Plan) -> Vec<Issue> {
    validate_in(plan, current_year())
}

/// #143/AK5: Validation in the calendar year `year` (the tests give the year instead of reading the clock).
pub fn validate_in(plan: &Plan, year: i32) -> Vec<Issue> {
    let mut v = Issues(vec![]);
    // Take over older pillar 3a on the mortgage as when loading (#52).
    let plan = crate::upgrade::normalized(plan);
    check(&plan, &mut v);
    taxes::check_data_age(&plan, crate::taxdata::builtin().year, year, &mut v);
    v.0
}

/// #435: Checks that need the series of the plan (relative paths from `base_dir`, `library:<file>` in `library`), in
/// addition to [`validate`]: the historical start within the period the computation can use.
pub fn series_issues(plan: &Plan, base_dir: &std::path::Path, library: Option<&std::path::Path>) -> Vec<Issue> {
    let mut v = Issues(vec![]);
    returns::check_series(plan, base_dir, library, &mut v);
    v.0
}

/// Current calendar year (UTC) from the clock of the computer.
fn current_year() -> i32 {
    crate::api::current_month().year()
}

/// The sections in the order of their messages. Without persons, without valid milestones or with the end before the
/// start the further checks stop.
fn check(plan: &Plan, v: &mut Issues) {
    if !household::check_persons(plan, v) {
        return;
    }
    let Some(cx) = household::context(plan, v) else {
        return;
    };
    household::check_period(&cx, v);
    household::check_care_home(&cx, v);
    realestate::check_housing_after_sale(&cx, v);
    let retire_of = pension::check(&cx, v);
    pension::check_ages(&cx, v);
    flows::check(&cx, v);
    returns::check(&cx, v);
    withdrawal::check(&cx, v, retire_of.iter().flatten().max().copied());
    experiment::check_scenarios(plan, v);
    experiment::check_optimization(plan, v);
    taxes::check(&cx, v);
    taxes::check_property_gain(plan, v);
    let indirect = realestate::check(&cx, v);
    pillar3a::check(&cx, v, retire_of, indirect);
}

/// Context of the checks once start and end are known: the plan, its points in time and the simulation period.
struct Ctx<'a> {
    plan: &'a Plan,
    r: Resolver,
    start: YearMonth,
    end: YearMonth,
}

impl Ctx<'_> {
    /// Month of the point in time `t`; an error under the name `what` if it cannot be determined.
    fn resolve(&self, v: &mut Issues, section: &'static str, what: Arg, t: &TimeRef) -> Option<YearMonth> {
        match self.r.resolve(t) {
            Ok(m) => m,
            Err(e) => {
                v.err(section, msg!(labeled, what = what, problem = e.message()));
                None
            }
        }
    }

    /// Checks the series `s` named `what`: rows and points in time, start of the values and, with `range`, the values
    /// within (lo, hi); `hi` infinite means «not negative».
    fn series(&self, v: &mut Issues, section: &'static str, what: Arg, s: &Series, range: Option<(f64, f64)>) {
        let values: Vec<f64> = match s {
            Series::Number(x) | Series::Def(SeriesDef::Const { value: x }) => vec![*x],
            Series::Def(SeriesDef::Timed { rows }) => self.timed_values(v, section, &what, rows),
            // #217: the values of the compiled course (support points, line and base times factor).
            Series::Def(def) => self.curve_values(v, section, &what, s, def),
        };
        if let Some((lo, hi)) = range {
            if hi == f64::INFINITY {
                if values.iter().any(|x| *x < lo) {
                    v.err(section, msg!(amount_negative, what = what));
                }
            } else if values.iter().any(|x| *x < lo || *x > hi) {
                v.err(section, msg!(series_out_of_range, what = what, lo = lo, hi = hi));
            }
        }
    }

    /// Values of a table of rows by point in time.
    fn timed_values(&self, v: &mut Issues, section: &'static str, what: &Arg, rows: &[SeriesRow]) -> Vec<f64> {
        if rows.is_empty() {
            v.err(section, msg!(series_empty, what = what));
        }
        let mut first: Option<YearMonth> = None;
        for row in rows {
            if let Some(m) = self.resolve(v, section, what.clone(), &row.from) {
                first = Some(first.map_or(m, |f| f.min(m)));
            }
        }
        if first.is_some_and(|f| f > self.start) {
            v.warn(section, msg!(series_late_start, what = what));
        }
        rows.iter().map(|r| r.value).collect()
    }

    /// Values of a course (support points, line, factor).
    fn curve_values(&self, v: &mut Issues, section: &'static str, what: &Arg, s: &Series, def: &SeriesDef) -> Vec<f64> {
        if series_def_empty(def) {
            v.err(section, msg!(series_empty, what = what));
        }
        match Curve::compile(s, &self.r) {
            Ok(c) => {
                // A factor with steps: 0 applies before the first step.
                if c.first().is_some_and(|f| f > self.start.0) {
                    v.warn(section, msg!(series_late_start, what = what));
                }
                c.values().collect()
            }
            Err(e) => {
                v.err(section, msg!(labeled, what = what, problem = e.message()));
                vec![]
            }
        }
    }
}

/// Amounts and rates that must not be negative.
fn negative(v: &mut Issues, section: &'static str, field: &str, what: Message, x: f64) {
    if x < 0.0 {
        v.err_at(section, field, msg!(amount_negative, what = term(what)));
    }
}

/// Name of person `i` for a message; «Person n» while the name is still empty.
fn person_name(plan: &Plan, i: usize) -> Arg {
    match plan.household.persons.get(i).map(|p| p.name.trim()) {
        Some(n) if !n.is_empty() => arg(&n.to_string()),
        _ => arg(&msg!(person_n, n = i + 1)),
    }
}

/// #217: a table without support points, or a factor of an empty course.
fn series_def_empty(def: &SeriesDef) -> bool {
    match def {
        SeriesDef::Timed { rows } => rows.is_empty(),
        SeriesDef::Table { points, .. } => points.is_empty(),
        SeriesDef::Factor { factor, .. } => matches!(&**factor, Series::Def(d) if series_def_empty(d)),
        SeriesDef::Const { .. } | SeriesDef::Linear { .. } => false,
    }
}

#[cfg(test)]
mod tests;
