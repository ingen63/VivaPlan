//! Adjusting the plan (JSON) to the parameters of a strategy (#400: module of `optimize`).

use super::*;

pub(super) fn last_value(series: &Value) -> Option<f64> {
    match series {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) => match o.get("rows") {
            Some(Value::Array(rows)) => rows.last().and_then(|r| r["value"].as_f64()),
            _ => o.get("value").and_then(Value::as_f64),
        },
        _ => None,
    }
}

/// Sets the value from retirement; earlier entries remain. A characteristic curve (#218) cannot be cut at a point in
/// time; the value then applies from the start (#248). `month_of` resolves the point in time of an entry (date or
/// milestone, #363); entries from retirement on are dropped. An entry it cannot resolve remains unless it is
/// «retire» or a date from retirement on.
pub(super) fn set_from_retirement(
    series: &mut Value,
    retire: &str,
    v: f64,
    month_of: &dyn Fn(&str) -> Option<YearMonth>,
) {
    let cut: Option<YearMonth> = retire.parse().ok();
    let mut rows: Vec<Value> = match &*series {
        Value::Object(o) => match o.get("rows") {
            Some(Value::Array(rows)) => rows
                .iter()
                .filter(|r| {
                    let Some(f) = r["from"].as_str() else { return true };
                    match (month_of(f), cut) {
                        (Some(m), Some(c)) => m < c,
                        _ if f.len() == 7 && f.as_bytes()[4] == b'-' => f < retire,
                        _ => f != "retire",
                    }
                })
                .cloned()
                .collect(),
            _ => vec![json!({"from": "start", "value": last_value(series).unwrap_or(v)})],
        },
        Value::Number(n) => vec![json!({"from": "start", "value": n})],
        _ => vec![],
    };
    rows.push(json!({"from": retire, "value": v}));
    *series = json!({"mode": "timed", "rows": rows});
}

/// #248: A straight line, a table or a factor (#217) in `wealth.<key>` as steps until retirement, month by month as
/// the simulation reads them, so that the optimized value can follow from retirement on. `None` for the other forms
/// or a plan whose points in time cannot be resolved.
fn course_as_steps(plan: &Value, key: &str, retire: &str) -> Option<Value> {
    let series = &plan["wealth"][key];
    if !matches!(series["mode"].as_str(), Some("linear" | "table" | "factor")) {
        return None;
    }
    let parsed: Plan = serde_json::from_value(plan.clone()).ok()?;
    let course: crate::model::Series = serde_json::from_value(series.clone()).ok()?;
    let r = crate::resolve::Resolver::new(&parsed).ok()?;
    let curve = crate::resolve::Curve::compile(&course, &r).ok()?;
    let start = r.milestone("start").ok()?;
    let end: YearMonth = retire.parse().ok()?;
    let mut last = curve.at(start);
    let mut rows = vec![json!({"from": "start", "value": last})];
    let mut m = start.plus(1);
    while m < end {
        let x = curve.at(m);
        if x != last {
            rows.push(json!({"from": m.iso(), "value": x}));
            last = x;
        }
        m = m.plus(1);
    }
    Some(json!({"mode": "timed", "rows": rows}))
}

pub(super) fn current(plan: &Value, key: &str) -> Option<f64> {
    match key {
        "stockShare" => last_value(&plan["wealth"]["stockShare"]),
        "reserveMonths" => last_value(&plan["wealth"]["reserveMonths"]),
        "rate" => plan["withdrawal"]["fixedRate"]["rate"].as_f64(),
        "floor" | "ceiling" => plan["withdrawal"][key].as_f64(),
        "initialRate" | "upper" | "lower" | "adjust" => plan["withdrawal"]["guardrails"][key].as_f64(),
        "cashYears" | "bondYears" | "refillThreshold" => plan["withdrawal"]["buckets"][key].as_f64(),
        "horizonAge" | "realReturn" => plan["withdrawal"]["vpw"][key].as_f64(),
        "eRate" => plan["withdrawal"]["endowment"]["rate"].as_f64(),
        "smoothing" => plan["withdrawal"]["endowment"]["smoothing"].as_f64(),
        _ => None,
    }
}

/// Default value of a parameter if the plan does not set anything for the strategy.
pub(super) fn model_default(key: &str) -> Option<f64> {
    use crate::model::{Buckets, Endowment, FixedRate, Guardrails, Vpw};
    let (b, g, v, e) = (
        Buckets::default(),
        Guardrails::default(),
        Vpw::default(),
        Endowment::default(),
    );
    Some(match key {
        "cashYears" => b.cash_years,
        "bondYears" => b.bond_years,
        "refillThreshold" => b.refill_threshold,
        "initialRate" => g.initial_rate,
        "upper" => g.upper,
        "lower" => g.lower,
        "adjust" => g.adjust,
        "horizonAge" => v.horizon_age,
        "realReturn" => v.real_return,
        "eRate" => e.rate,
        "smoothing" => e.smoothing,
        "rate" => FixedRate::default().rate,
        _ => return None,
    })
}

pub(super) fn set(plan: &mut Value, key: &str, v: f64, retire: &str) {
    match key {
        "stockShare" | "reserveMonths" => {
            if let Some(steps) = course_as_steps(plan, key, retire) {
                plan["wealth"][key] = steps;
            }
            // #363: Milestone entries are cut by their month like dates.
            let parsed: Option<Plan> = serde_json::from_value(plan.clone()).ok();
            let resolver = parsed.as_ref().and_then(|p| crate::resolve::Resolver::new(p).ok());
            let month_of = |f: &str| {
                let r = resolver.as_ref()?;
                r.resolve(&crate::time::TimeRef(f.to_string())).ok().flatten()
            };
            set_from_retirement(&mut plan["wealth"][key], retire, v, &month_of);
        }
        "rate" => plan["withdrawal"]["fixedRate"] = json!({ "rate": v }),
        "floor" | "ceiling" => plan["withdrawal"][key] = json!(v),
        "initialRate" | "upper" | "lower" | "adjust" => {
            if !plan["withdrawal"]["guardrails"].is_object() {
                plan["withdrawal"]["guardrails"] =
                    json!({"initialRate": 0.05, "upper": 0.2, "lower": 0.2, "adjust": 0.1});
            }
            plan["withdrawal"]["guardrails"][key] = json!(v);
        }
        "cashYears" | "bondYears" | "refillThreshold" => {
            if !plan["withdrawal"]["buckets"].is_object() {
                plan["withdrawal"]["buckets"] = json!({"cashYears": 2.0, "bondYears": 6.0, "refillThreshold": 0.0});
            }
            plan["withdrawal"]["buckets"][key] = json!(v);
        }
        "horizonAge" | "realReturn" => {
            if !plan["withdrawal"]["vpw"].is_object() {
                plan["withdrawal"]["vpw"] = json!({"horizonAge": 100.0, "realReturn": 0.02});
            }
            plan["withdrawal"]["vpw"][key] = json!(v);
        }
        "eRate" | "smoothing" => {
            if !plan["withdrawal"]["endowment"].is_object() {
                plan["withdrawal"]["endowment"] = json!({"rate": 0.04, "smoothing": 0.3});
            }
            let k = if key == "eRate" { "rate" } else { key };
            plan["withdrawal"]["endowment"][k] = json!(v);
        }
        _ => {}
    }
}

/// Plan with strategy and parameters.
pub fn with_params(base: &Value, strategy: OptStrategy, defs: &[ParamDef], x: &[f64], retire: YearMonth) -> Value {
    let mut v = base.clone();
    let combined = strategy == OptStrategy::ThreeBucketsGuardrails;
    v["withdrawal"]["strategy"] = json!(if combined {
        "three_buckets"
    } else {
        strategy_key(strategy)
    });
    // #6: The buckets' spending rule follows the strategy, not the plan.
    if v["withdrawal"]["buckets"].is_object() || combined {
        if !v["withdrawal"]["buckets"].is_object() {
            v["withdrawal"]["buckets"] = json!({"cashYears": 2.0, "bondYears": 6.0, "refillThreshold": 0.0});
        }
        v["withdrawal"]["buckets"]["spending"] = json!(if combined { "guardrails" } else { "planned" });
    }
    v["scenarios"]["sweeps"] = json!([]);
    let r = retire.iso();
    for (d, x) in defs.iter().zip(x) {
        set(&mut v, d.key, *x, &r);
    }
    v
}
