//! Command `bench`.

use std::time::Instant;

use engine::batch;
use engine::sim::Simulator;

use crate::{chf, json_out, opt, print_json, project, JsonOut, R};

/// Runs the first return path N times in parallel (load as in a Monte Carlo simulation).
pub(crate) fn cmd_bench(args: &[String]) -> R {
    let project = project(args)?;
    let n: usize = opt(args, &["--paths"]).map_or(Ok(50_000), |s| s.parse())?;
    let plan = project.plan()?;
    let sim = Simulator::new(&plan)?;
    let series = batch::load_series(&plan, &project.base, project.data.library())?;
    let first = batch::path_source(&plan, &sim, series.as_ref())?.get(0).into_owned();
    let paths = vec![first; n];
    let t0 = Instant::now();
    let results = batch::run_all(&sim, &paths);
    let dt = t0.elapsed();
    if json_out(args) == JsonOut::Stdout {
        let check = results[n - 1].summary.end_total;
        return print_json(&engine::report::BenchReport::new(
            n,
            sim.months(),
            dt.as_secs_f64(),
            rayon_threads(),
            check,
        ));
    }
    println!(
        "{n} runs of {} months in {:.0} ms ({:.1} µs per run, {} cores); check: {}",
        sim.months(),
        dt.as_secs_f64() * 1e3,
        dt.as_secs_f64() * 1e6 / n as f64,
        rayon_threads(),
        chf(results[n - 1].summary.end_total)
    );
    Ok(())
}

pub(super) fn rayon_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}
