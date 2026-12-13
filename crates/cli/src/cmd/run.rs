//! Command `run`.

use std::time::{Duration, Instant};

use engine::batch::{self, Paths};
use engine::market::MarketPath;
use engine::model::Plan;
use engine::sim::{SimResult, Simulator};

use super::bench::rayon_threads;
use super::validate::print_issues;
use crate::data::Project;
use crate::{chf, count, json_out, opt, ordinal, print_json, project, JsonOut, R};

/// #214: The metrics given with `--metric` (JSON; each a metric or a list of metrics).
fn metric_args(args: &[String]) -> Result<Vec<serde_json::Value>, String> {
    if args.last().is_some_and(|a| a == "--metric") {
        return Err("--metric needs a metric as JSON".into());
    }
    args.windows(2)
        .filter(|w| w[0] == "--metric")
        .map(|w| serde_json::from_str(&w[1]).map_err(|e| format!("--metric {}: {e}", w[1])))
        .collect()
}

/// #214: Prints the metrics after the result of `run`.
fn print_metrics(project: &Project, metrics: &[serde_json::Value]) -> R {
    let data = &project.data;
    let values =
        engine::api::measure(&project.value, metrics, &project.base, data.library()).map_err(|e| e.to_string())?;
    println!("\nMetrics:");
    let number = |v: f64| {
        if v.abs() >= 100.0 {
            chf(v)
        } else {
            format!("{v:.4}")
        }
    };
    for m in values {
        let value = m.value.map_or_else(|| "–".to_string(), number);
        let error = m.std_error.map(|e| format!(" ± {}", number(e))).unwrap_or_default();
        println!("  {:<36} {value:>15}{error}  (n = {})", m.name, m.values);
    }
    Ok(())
}

pub(crate) fn cmd_run(args: &[String]) -> R {
    let json = json_out(args);
    let metrics = metric_args(args)?;
    let project = project(args)?;
    if json == JsonOut::Stdout {
        return run_json(&project, &metrics);
    }
    let plan = project.plan()?;
    print_issues(&plan);
    let t0 = Instant::now();
    let sim = Simulator::new(&plan)?;
    let series = batch::load_series(&plan, &project.base, project.data.library())?;
    let paths = batch::path_source(&plan, &sim, series.as_ref())?;
    let prep = t0.elapsed();
    if paths.len() == 1 {
        run_single(args, &sim, &paths.get(0), prep, &json)?;
    } else {
        run_paths(&plan, &sim, &paths, &json)?;
    }
    if !metrics.is_empty() {
        print_metrics(&project, &metrics)?;
    }
    Ok(())
}

/// #207: `run --json`: the result in a fixed format on the standard output.
fn run_json(project: &Project, metrics: &[serde_json::Value]) -> R {
    let (plan, base, library) = (&project.value, &project.base, project.data.library());
    let mut report = engine::api::run_report(plan, base, library);
    if !metrics.is_empty() && report.error.is_none() {
        match engine::api::measure(plan, metrics, base, library) {
            Ok(v) => report.metrics = Some(v),
            Err(e) => report.error = Some(e),
        }
    }
    print_json(&report)?;
    match report.error {
        Some(e) => Err(e.to_string().into()),
        None => Ok(()),
    }
}

/// One return path: yearly values, key figures, optionally the events, the monthly values and the result as JSON.
fn run_single(args: &[String], sim: &Simulator, path: &MarketPath, prep: Duration, json: &JsonOut) -> R {
    let t1 = Instant::now();
    let res = sim.run(path, true);
    let dt = t1.elapsed();
    print_single(sim, &res, args.iter().any(|a| a == "--events"));
    println!(
        "\nComputing time: {:.3} ms (preparation {:.3} ms)",
        dt.as_secs_f64() * 1e3,
        prep.as_secs_f64() * 1e3
    );
    if let Some(csv) = opt(args, &["--csv"]) {
        write_csv(&csv, &res)?;
        println!("Monthly values: {csv}");
    }
    if let JsonOut::File(json) = json {
        std::fs::write(json, serde_json::to_string_pretty(&res)?)?;
        println!("Result: {json}");
    }
    Ok(())
}

/// Several return paths: success rate, earliest depletion, percentiles of the wealth at the end.
fn run_paths(plan: &Plan, sim: &Simulator, paths: &Paths, json: &JsonOut) -> R {
    let t1 = Instant::now();
    let results = batch::run_paths(sim, paths);
    let dt = t1.elapsed();
    let s = batch::summarize(&results);
    println!(
        "{} ({})",
        count(s.runs as u64, "run", "runs"),
        plan.returns.source_label()
    );
    println!(
        "Wealth lasts until the end in {:.1} % of the runs",
        s.success_rate * 100.0
    );
    if let Some((m, label)) = &s.earliest_depletion {
        println!("Earliest depletion: {m} (age {:.1}) – {label}", sim.age_at(*m));
    }
    if s.unaffordable_renewal_runs > 0 {
        println!(
            "Unaffordable mortgage renewed in full (never sell) in {} ({:.1} %)",
            count(s.unaffordable_renewal_runs as u64, "run", "runs"),
            s.unaffordable_renewal_runs as f64 / s.runs as f64 * 100.0
        );
    }
    println!("\nTotal wealth at the end (nominal):");
    for p in &s.percentiles {
        let name = if p.percent == 0 {
            "Worst run".to_string()
        } else {
            format!("{:>5} percentile", ordinal(u64::from(p.percent)))
        };
        println!("  {name:<18} {:>15}  {}", chf(p.end_total), p.label);
    }
    println!(
        "\nComputing time: {:.1} ms for {} ({:.1} µs per run, {} cores)",
        dt.as_secs_f64() * 1e3,
        count(s.runs as u64, "run", "runs"),
        dt.as_secs_f64() * 1e6 / s.runs as f64,
        rayon_threads()
    );
    if let JsonOut::File(json) = json {
        std::fs::write(json, serde_json::to_string_pretty(&s)?)?;
    }
    Ok(())
}

trait SourceLabel {
    fn source_label(&self) -> &'static str;
}
impl SourceLabel for engine::model::Returns {
    fn source_label(&self) -> &'static str {
        use engine::model::ReturnSource::*;
        match self.source {
            Fixed => "fixed returns",
            Historical => "historical",
            Rolling => "all historical start dates",
            Bootstrap => "Monte Carlo from history",
            Parametric => "parametric Monte Carlo",
        }
    }
}

fn print_single(sim: &Simulator, res: &SimResult, events: bool) {
    let s = &res.summary;
    println!("{}  ·  {} – {}", res.label, sim.start, sim.end);
    println!(
        "\n{:>7} {:>6} {:>14} {:>14} {:>14} {:>12} {:>14}",
        "Year", "Age", "Liquid", "Real estate", "Pension fund", "Pillar 3a", "Total"
    );
    for (i, r) in res.records.iter().enumerate() {
        if r.month.is_december() || i == 0 || i + 1 == res.records.len() {
            println!(
                "{:>7} {:>6.1} {:>14} {:>14} {:>14} {:>12} {:>14}",
                r.month.to_string(),
                r.age,
                chf(r.liquid),
                chf(r.property_equity),
                chf(r.pension_fund),
                chf(r.pillar3a),
                chf(r.total)
            );
        }
    }
    println!();
    if let Some(t) = s.total_at_retirement {
        println!("Wealth at retirement:         {}", chf(t));
    }
    println!(
        "Pension fund lump sum net:    {} (estimated tax {})",
        chf(s.lumpsum_net),
        chf(s.lumpsum_tax)
    );
    println!("Pension fund annuity / month: {}", chf(s.pension_fund_monthly));
    println!("Wealth at the end:            {}", chf(s.end_total));
    println!("Estimated taxes total:        {}", chf(s.taxes_total));
    match s.depleted {
        Some(m) => println!("Wealth depleted:              {m} (age {:.1})", sim.age_at(m)),
        None => println!("Wealth lasts until the end."),
    }
    if let Some(m) = s.min_liquid_month {
        println!("Lowest liquid wealth:         {} ({m})", chf(s.min_liquid));
    }
    if s.unaffordable_renewals > 0 {
        println!("Unaffordable renewals kept:   {} (never sell)", s.unaffordable_renewals);
    }
    if events {
        println!("\nEvents:");
        for e in &res.events {
            println!("  {} (age {:.1})  {}", e.month, sim.age_at(e.month), e.text);
        }
    }
}

fn write_csv(path: &str, res: &SimResult) -> R {
    let mut out = String::from(
        "month,age,cash,stocks,bonds,liquid,property_equity,pension_fund,pillar3a,total,income,spending,taxes_estimated\n",
    );
    for r in &res.records {
        out.push_str(&format!(
            "{},{:.4},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
            r.month.iso(),
            r.age,
            r.cash,
            r.stocks,
            r.bonds,
            r.liquid,
            r.property_equity,
            r.pension_fund,
            r.pillar3a,
            r.total,
            r.income,
            r.spending,
            r.taxes
        ));
    }
    std::fs::write(path, out)?;
    Ok(())
}
