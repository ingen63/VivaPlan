//! Metrics of the optimization from the measurement layer and their evaluation on a set of paths (#400: module of
//! `optimize`).

use super::*;

/// #214: The metrics of the optimization, composed of the building blocks of the measurement layer (in the order of
/// [`evaluate`]): ruin, median and 10 % percentile of real annual consumption from retirement, fluctuation, withdrawal
/// rate, emergency sales, planned spending, end wealth at [`END_PERCENTS`], months at the floor.
pub fn evaluate_metrics(o: &Objective) -> Vec<Metric> {
    use crate::measure::{Aggregate as A, Quantity as Q, Reduce as R};
    let from_retirement = Window {
        from: Some("retirement".into()),
        ..Window::default()
    };
    let consumption = || {
        Metric::new(Q::Consumption, R::AnnualSums, A::Mean)
            .real()
            .window(from_retirement.clone())
    };
    let quantile = |m: Metric, q: f64| Metric {
        aggregate: A::Quantile { q },
        ..m
    };
    let probability = A::Probability { condition: None };
    let mut out = vec![
        Metric::new(Q::Depleted, R::Any, probability).window(Window {
            to_age: o.ruin_age,
            ..Window::default()
        }),
        quantile(consumption(), 0.5),
        quantile(consumption(), 0.1),
        Metric::new(Q::Consumption, R::Volatility, A::Mean)
            .real()
            .window(from_retirement.clone()),
        Metric::new(Q::Withdrawal, R::ShareOfStartLiquid, A::Quantile { q: 0.5 }).window(Window {
            years: Some(1),
            ..from_retirement.clone()
        }),
        Metric::new(Q::EmergencySales, R::AtEnd, probability),
        Metric::new(Q::PlannedConsumption, R::AnnualSums, A::Quantile { q: 0.5 })
            .real()
            .window(from_retirement.clone()),
    ];
    out.extend(END_PERCENTS.map(|p| {
        Metric::new(
            Q::Total,
            R::AtEnd,
            A::Quantile {
                q: f64::from(p) / 100.0,
            },
        )
    }));
    out.push(Metric::new(Q::AtFloor, R::Share, A::Mean).window(from_retirement));
    out
}

/// Runs a plan with all paths and summarizes (#214: collected during the simulation, without monthly records).
pub fn evaluate(plan: &Plan, paths: &Paths, o: &Objective) -> Result<Metrics> {
    let sim = Simulator::new(plan)?;
    sim.retire_at()
        .ok_or_else(|| Error::Invalid(msg!(optimize_no_retirement)))?;
    let measurement = Measurement::allowing_empty(plan, &sim, evaluate_metrics(o))?;
    let v: Vec<f64> = measurement
        .run(&sim, paths)?
        .iter()
        .map(|m| m.value.unwrap_or(0.0))
        .collect();
    Ok(Metrics {
        runs: paths.len(),
        ruin: v[0],
        median: v[1],
        p10: v[2],
        volatility: v[3],
        draw_rate: v[4],
        emergency_share: v[5],
        planned: v[6],
        end_total: [v[7], v[8], v[9], v[10], v[11]],
        floor_share: sim.has_floor().then_some(v[12]),
    })
}
