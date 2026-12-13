//! Command `optimize`: search the best withdrawal strategy for a base scenario.

use engine::model::{Goal, Plan, PropertyMode, ReturnSource};
use engine::optimize::{self as opt, Objective, Outcome, Request};

use crate::{chf, count, json_out, opt as option, print_json, project, JsonOut, R};

fn num(args: &[String], name: &str) -> Result<Option<f64>, Box<dyn std::error::Error>> {
    option(args, &[name])
        .map(|s| s.replace(',', ".").trim_end_matches('%').parse::<f64>())
        .transpose()
        .map_err(|_| format!("{name}: number expected").into())
}

fn pct1(v: f64) -> String {
    format!("{:.1} %", v * 100.0)
}

fn metrics_line(label: &str, m: &opt::Metrics) -> String {
    format!(
        "    {label:<12} Ruin {:>7}   Median {:>9}   P10 {:>9}   Volatility {:>7}   Withdrawal rate {:>6}   Emergency sale {:>6}",
        pct1(m.ruin),
        chf(m.median),
        chf(m.p10),
        pct1(m.volatility),
        pct1(m.draw_rate),
        pct1(m.emergency_share)
    )
}

/// #197: Nominal end wealth at 1, 5, 50, 95 and 99 %.
fn end_line(m: &opt::Metrics) -> String {
    let parts: Vec<String> = opt::END_PERCENTS
        .iter()
        .zip(m.end_total)
        .map(|(p, v)| format!("{p} % {}", chf(v)))
        .collect();
    format!("    {:<12} {}", "End wealth", parts.join("   "))
}

/// #205: Share of the months from retirement at the floor («–» without a floor), with the hint from 50 %.
fn floor_line(m: &opt::Metrics) -> String {
    match m.floor_share {
        None => format!("    {:<12} –", "At floor"),
        Some(v) if v >= opt::FLOOR_HINT_SHARE => format!(
            "    {:<12} {} of the months from retirement – the floor mostly sets the spending; the strategy has little effect.",
            "At floor",
            pct1(v)
        ),
        Some(v) => format!("    {:<12} {} of the months from retirement", "At floor", pct1(v)),
    }
}

/// #197: Name of the strategy, with the property setting if the result shows it.
fn outcome_name(o: &Outcome, property: PropertyMode) -> String {
    match (property, o.never_sell) {
        (PropertyMode::Planned, _) => o.strategy.to_string(),
        (_, true) => format!("{} (never sell properties)", o.strategy),
        (_, false) => format!("{} (as planned)", o.strategy),
    }
}

fn outcome_text(o: &Outcome, obj: &Objective, property: PropertyMode, compare: bool) -> String {
    let ok = if o.feasible {
        ""
    } else if obj.goal == Goal::KeepProperty {
        "  – constraints NOT met (ruin limit or minimum consumption)"
    } else {
        "  – ruin limit NOT met"
    };
    let list = |ps: &[(String, engine::message::Message, f64, bool)]| {
        ps.iter()
            .map(|(_, label, v, percent)| {
                if *percent {
                    format!("{label} {:.1} %", v * 100.0)
                } else {
                    format!("{label} {v:.1}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    // #204: the optimization also lists the fixed parameters (plan values), as the app does.
    let params = if compare {
        list(&o.fixed)
    } else if o.fixed.is_empty() {
        list(&o.params)
    } else {
        format!("{}\n    fixed: {}", list(&o.params), list(&o.fixed))
    };
    let target = if obj.goal == Goal::KeepProperty {
        format!(
            "    Goal (check): unplanned property sale in {} of the runs",
            pct1(o.validated.emergency_share)
        )
    } else {
        format!("    Goal (check): {} per year", chf(o.validated.score(obj)))
    };
    let lines = if compare {
        metrics_line("Plan values", &o.validated)
    } else {
        format!(
            "{}\n{}",
            metrics_line("Optimization", &o.fitted),
            metrics_line("Check", &o.validated)
        )
    };
    format!(
        "\n{}{ok}\n    {}\n{lines}\n{}\n{}\n{target}",
        outcome_name(o, property),
        params,
        end_line(&o.validated),
        floor_line(&o.validated)
    )
}

/// Request from the plan's saved settings and the command line options.
fn request_from(plan: &Plan, args: &[String]) -> Result<Request, Box<dyn std::error::Error>> {
    // The plan's saved settings are the starting point; options override them.
    let mut req = plan.optimization.as_ref().map_or_else(Request::default, Request::from);
    if let Some(v) = num(args, "--max-ruin")? {
        req.max_ruin = v / 100.0;
    }
    if let Some(g) = option(args, &["--goal"]) {
        req.goal = match g.as_str() {
            "1" | "consumption" => Goal::Consumption,
            "2" | "keepProperty" | "keep-property" => Goal::KeepProperty,
            _ => return Err("--goal: 1 (consumption) or 2 (keepProperty) expected".into()),
        };
    }
    if let Some(v) = num(args, "--min-consumption")? {
        req.min_consumption = v / 100.0;
    }
    if let Some(v) = num(args, "--ruin-age")? {
        req.ruin_age = Some(v);
    }
    if let Some(v) = num(args, "--weight-median")? {
        req.weight_median = v;
    }
    if let Some(v) = num(args, "--vol-weight")? {
        req.vol_weight = v;
    }
    if let Some(v) = num(args, "--max-vol")? {
        req.max_vol = Some(v / 100.0);
    }
    if let Some(v) = num(args, "--paths")? {
        req.paths = v as usize;
    }
    if let Some(v) = num(args, "--check-paths")? {
        req.check_paths = v as usize;
    }
    if let Some(v) = num(args, "--samples")? {
        req.samples = v as usize;
    }
    if let Some(v) = num(args, "--seed")? {
        req.seed = v as u64;
    }
    if let Some(s) = option(args, &["--strategy"]) {
        req.strategies = s.split(',').map(str::to_string).collect();
    }
    // #197: comparison without search and property setting
    req.compare = args.iter().any(|a| a == "--compare");
    if let Some(p) = option(args, &["--property"]) {
        req.property = match p.as_str() {
            "planned" => PropertyMode::Planned,
            "never-sell" | "neverSell" => PropertyMode::NeverSell,
            "both" => PropertyMode::Both,
            _ => return Err("--property: planned, never-sell or both expected".into()),
        };
    }
    Ok(req)
}

#[allow(
    clippy::too_many_lines,
    reason = "sequence: arguments, notes, computation and the text report of the command in the order of the output"
)]
pub fn cmd_optimize(args: &[String]) -> R {
    let project = project(args)?;
    let (path, base_dir, data, base) = (project.path, &project.base, &project.data, &project.value);
    let plan: Plan = serde_json::from_value(base.clone())?;
    if matches!(plan.returns.source, ReturnSource::Fixed | ReturnSource::Historical) {
        eprintln!(
            "Note: with the return source “{}” there is only one path; ruin is then 0 % or 100 %. \
             For meaningful results, choose bootstrap, parametric or rolling.",
            if plan.returns.source == ReturnSource::Fixed {
                "fixed"
            } else {
                "historical"
            }
        );
    }
    let req = request_from(&plan, args)?;
    let obj = req.objective();
    let report = opt::run_request(base, base_dir, data.library(), &req)?;
    let json = json_out(args);
    if json == JsonOut::Stdout {
        return print_json(&engine::report::optimize(&report));
    }

    if report.compare {
        println!(
            "Comparison of strategies without optimization of “{path}”: retirement {}, {} (as in run)",
            report.retire,
            count(report.check_paths as u64, "path", "paths")
        );
    } else {
        println!(
            "Optimization of “{path}”: retirement {}, {} (search), {} (check)",
            report.retire,
            count(report.fit_paths as u64, "path", "paths"),
            report.check_paths
        );
    }
    match report.property {
        PropertyMode::Planned => {}
        PropertyMode::NeverSell => println!("Properties: never sell (switch on for all strategies)"),
        PropertyMode::Both => println!("Properties: every strategy as planned and with “never sell”"),
    }
    if obj.goal == Goal::KeepProperty {
        println!(
            "Goal 2 “No emergency sale of real estate”: as few unplanned sales as possible, on a tie the lowest probability of ruin; \
             constraints: ruin ≤ {}, median consumption ≥ {} of the planned spending",
            pct1(obj.max_ruin),
            pct1(obj.min_consumption)
        );
    } else {
        println!(
            "Goal: ruin ≤ {}{}; maximize {:.0} % median + {:.0} % P10 of real consumption, minus {:.0} × volatility{}",
            pct1(obj.max_ruin),
            obj.ruin_age
                .map_or(" (until the simulation end)".to_string(), |a| format!(" until age {a}")),
            obj.weight_median * 100.0,
            (1.0 - obj.weight_median) * 100.0,
            obj.vol_weight,
            obj.max_vol
                .map_or(String::new(), |v| format!("; volatility ≤ {}", pct1(v)))
        );
    }
    println!("Consumption in prices of the start month, per year, incl. housing costs, before taxes.");
    println!("\nStarting point ({}, unchanged)", report.reference.strategy);
    println!("{}", metrics_line("Check", &report.reference.metrics));
    println!("{}", end_line(&report.reference.metrics));
    println!("{}", floor_line(&report.reference.metrics));
    for o in &report.outcomes {
        println!("{}", outcome_text(o, &obj, report.property, report.compare));
    }
    if let Some(best) = report.outcomes.first() {
        println!(
            "\nBest strategy after the check: {}{}",
            outcome_name(best, report.property),
            if best.feasible {
                ""
            } else {
                " (none meets the ruin limit)"
            }
        );
    }
    println!("Computing time: {:.1} s", report.elapsed_ms / 1e3);
    if let JsonOut::File(json) = &json {
        std::fs::write(json, serde_json::to_string_pretty(&report.outcomes)?)?;
        println!("Result: {json}");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
