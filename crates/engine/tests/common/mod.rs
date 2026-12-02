//! #392: Shared helpers of the integration tests: computing a plan with fixed returns and comparing numbers with a
//! tolerance. Test files use these instead of copies of their own; the test at the end reports new copies.
//!
//! The helpers do not change a plan: a test that needs open age limits passes `crate::any_age(v)` or uses the
//! `*_any_age` variants, as before.

use std::borrow::Borrow;

use engine::batch;
use engine::market::MarketPath;
use engine::model::Plan;
use engine::sim::{SimResult, Simulator};
use engine::time::YearMonth;
use serde_json::Value;

/// Reads a plan from JSON.
pub fn plan(v: impl Borrow<Value>) -> Plan {
    serde_json::from_value(v.borrow().clone()).expect("plan readable")
}

/// Reads a plan from JSON with open age limits (`crate::any_age`).
pub fn plan_any_age(v: impl Borrow<Value>) -> Plan {
    plan(crate::any_age(v.borrow().clone()))
}

/// Computes a plan with its fixed returns: `Simulator::new` → `fixed_path` → `run`.
pub fn run(v: impl Borrow<Value>) -> SimResult {
    run_plan(&plan(v))
}

/// As [`run`], with open age limits (`crate::any_age`).
pub fn run_any_age(v: impl Borrow<Value>) -> SimResult {
    run_plan(&plan_any_age(v))
}

/// Computes a read plan with its fixed returns.
pub fn run_plan(p: &Plan) -> SimResult {
    run_with(p, |_, _| {})
}

/// As [`run_plan`], but `change` may first alter the fixed path (for example a crash in one month); it gets the path
/// and the start month of the plan.
pub fn run_with(p: &Plan, change: impl FnOnce(&mut MarketPath, YearMonth)) -> SimResult {
    let sim = Simulator::new(p).expect("plan valid");
    let mut path = engine::market::fixed_path(&sim.fixed, sim.start, sim.months());
    change(&mut path, sim.start);
    sim.run(&path, true)
}

/// Computes the first path of the return source of the plan (`batch::market_paths` without a data set). With fixed
/// returns the same as [`run_plan`]; with Monte Carlo the first generated path.
pub fn run_first_path(p: &Plan) -> SimResult {
    let sim = Simulator::new(p).expect("plan valid");
    let paths = batch::market_paths(p, &sim, None).expect("paths of the plan");
    sim.run(&paths[0], true)
}

/// As [`run_first_path`], read from JSON with open age limits (`crate::any_age`).
pub fn run_first_path_any_age(v: impl Borrow<Value>) -> SimResult {
    run_first_path(&plan_any_age(v))
}

/// Tolerance of a comparison: a difference counts as equal if it is below `max(abs, rel · |expected|)`.
#[derive(Clone, Copy, Debug)]
pub struct Tol {
    abs: f64,
    rel: f64,
}

impl Tol {
    /// Absolute tolerance: |actual − expected| < `abs`.
    pub const fn abs(abs: f64) -> Tol {
        Tol { abs, rel: 0.0 }
    }

    /// Relative tolerance with the floor 1: |actual − expected| < `rel` · max(|expected|, 1).
    pub const fn rel(rel: f64) -> Tol {
        Tol { abs: rel, rel }
    }

    /// Both: |actual − expected| < max(`abs`, `rel` · |expected|).
    pub const fn new(abs: f64, rel: f64) -> Tol {
        Tol { abs, rel }
    }

    fn bound(self, expected: f64) -> f64 {
        self.abs.max(self.rel * expected.abs())
    }

    /// Whether `actual` equals `expected` within the tolerance.
    pub fn holds(self, actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < self.bound(expected)
    }

    /// Fails with `what`, both numbers and the tolerance if `actual` differs from `expected`.
    pub fn close(self, actual: f64, expected: f64, what: &str) {
        assert!(
            self.holds(actual, expected),
            "{what}: {actual} instead of {expected} (tolerance {:e})",
            self.bound(expected)
        );
    }

    /// As [`Tol::close`], for comparisons without a description.
    pub fn assert(self, actual: f64, expected: f64) {
        self.close(actual, expected, "value");
    }
}

/// Default tolerance of the integration tests: relative 1e-6, at least 1e-6.
pub const DEFAULT: Tol = Tol::rel(1e-6);

/// Compares with the default tolerance ([`DEFAULT`]).
pub fn close(actual: f64, expected: f64, what: &str) {
    DEFAULT.close(actual, expected, what);
}

/// Compares with an absolute tolerance given per call.
pub fn close_abs(actual: f64, expected: f64, tol: f64, what: &str) {
    Tol::abs(tol).close(actual, expected, what);
}

/// #392/AK2: No test file defines its own `run` or `close` any more; new copies use the helpers above.
#[test]
fn issue_392_ak2_no_copies_of_run_or_close() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut copies = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            if defines_run_or_close(line) {
                copies.push(format!(
                    "{}:{}: {}",
                    path.file_name().unwrap().to_string_lossy(),
                    n + 1,
                    line.trim()
                ));
            }
        }
    }
    assert!(
        copies.is_empty(),
        "own copies of run/close, use crates/engine/tests/common/mod.rs instead:\n{}",
        copies.join("\n")
    );
}

/// Whether a line starts the definition of a function `run` or `close`.
fn defines_run_or_close(line: &str) -> bool {
    let l = line.trim_start();
    let l = l.strip_prefix("pub ").unwrap_or(l);
    let Some(rest) = l.strip_prefix("fn ") else {
        return false;
    };
    ["run", "close"].iter().any(|name| {
        rest.strip_prefix(name)
            .is_some_and(|r| r.starts_with('(') || r.starts_with('<'))
    })
}

/// #392/AK2: The search finds definitions and ignores calls and other names.
#[test]
fn issue_392_ak2_search_for_copies() {
    assert!(defines_run_or_close("fn run(v: &Value) -> SimResult {"));
    assert!(defines_run_or_close("    pub fn close(a: f64, b: f64) {"));
    assert!(defines_run_or_close("fn run<T>(v: T) -> SimResult {"));
    assert!(!defines_run_or_close("    let r = run(&v);"));
    assert!(!defines_run_or_close("fn run_valid(v: &Value) -> Option<SimResult> {"));
    assert!(!defines_run_or_close("fn closed_form() {"));
}

/// #392/AK1, AK3: Absolute, relative and combined tolerance, each strict (a difference equal to the bound fails).
#[test]
fn issue_392_ak1_tolerances() {
    assert!(Tol::abs(0.01).holds(1.0, 1.009));
    assert!(!Tol::abs(0.01).holds(1.0, 1.02));
    assert!(!Tol::abs(0.5).holds(1.5, 1.0));
    assert!(DEFAULT.holds(1e9 + 100.0, 1e9));
    assert!(!DEFAULT.holds(1e9 + 2000.0, 1e9));
    assert!(DEFAULT.holds(0.0, 5e-7));
    assert!(!DEFAULT.holds(0.0, 2e-6));
    assert!(Tol::new(0.01, 1e-9).holds(1e9 + 0.9, 1e9));
    assert!(!Tol::new(0.01, 1e-9).holds(1e9 + 1.1, 1e9));
    let err = std::panic::catch_unwind(|| close(1.0, 2.0, "pension")).unwrap_err();
    let msg = err.downcast_ref::<String>().unwrap();
    assert!(msg.starts_with("pension: 1 instead of 2"), "{msg}");
}
