//! #422/AK3: Limits of runs and paths of an optimization and the progress of the comparison of strategies.

use super::*;
use serde_json::json;

/// The example plan with parametric returns (`paths` paths).
fn parametric_plan(paths: usize) -> Value {
    let mut v = crate::api::example_plan();
    v["returns"]["source"] = json!("parametric");
    v["returns"]["parametric"]["paths"] = json!(paths);
    v
}

/// #422/AK3: Exactly the maximum of runs is allowed, more is not. The number of starting points is chosen so that
/// the runs per path divide the maximum.
#[test]
fn issue_422_ak3_runs_up_to_the_maximum() {
    let mut req = Request {
        strategies: vec!["fixed_rate".into()],
        paths: 1,
        check_paths: 0,
        samples: 0,
        ..Request::default()
    };
    let strategies = req.strategy_list().unwrap();
    let per_path = |req: &Request| progress_total(req, &strategies, 1).unwrap();
    while !MAX_RUNS.is_multiple_of(per_path(&req)) {
        req.samples += 1;
    }
    req.paths = (MAX_RUNS / per_path(&req)) as usize;
    assert_eq!(checked_total(&req, &strategies, 1).unwrap(), MAX_RUNS);
    req.paths += 1;
    assert!(checked_total(&req, &strategies, 1).is_err());
}

/// #422/AK3: Monte Carlo paths of an optimization up to the memory limit (path months / months of the plan).
#[test]
fn issue_422_ak3_paths_up_to_the_memory_limit() {
    let p: Plan = serde_json::from_value(parametric_plan(10)).unwrap();
    let sim = Simulator::new(&p).unwrap();
    let max = (crate::validate::MAX_PATH_MONTHS / sim.months() as u64) as usize;
    let req = |paths: usize, check_paths: usize| Request {
        paths,
        check_paths,
        ..Request::default()
    };
    assert!(check_path_memory(&req(max, max), &p, &sim).is_ok());
    assert!(check_path_memory(&req(max + 1, 1), &p, &sim).is_err());
    assert!(check_path_memory(&req(1, max + 1), &p, &sim).is_err());
}

/// #422/AK3: The comparison of strategies counts (strategies × property settings + reference) × paths as progress.
#[test]
fn issue_422_ak3_comparison_counts_its_runs_as_progress() {
    let id: crate::progress::JobId = 422_003;
    let req = json!({ "compare": true, "strategies": ["fixed_rate", "vpw"], "jobId": id });
    crate::api::optimize(&parametric_plan(20), &req, std::path::Path::new("."), None).expect("compare");
    assert_eq!(crate::progress::snapshot_of(id).total, (2 + 1) * 20);
}
