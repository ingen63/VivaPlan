//! Golden master tests: ten fixed plans whose results are in `tests/golden/*.json`.
//! Every deviation makes the test fail. Take over intended changes with
//! `GOLDEN_UPDATE=1 cargo nextest run -p vivaplan-engine -E 'test(/^golden::/)'` and check the diff of the JSON files.
//! Stored are the monthly values of every January and July, the last month and, per numeric field, the sum over all
//! months (`recordSums`, #82).

use std::path::{Path, PathBuf};

use engine::api;
use serde_json::{json, Value};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// 10 years from January 2030, retirement at the start, no returns, inflation and taxes.
fn base() -> Value {
    crate::any_age(json!({
        "project": { "name": "Golden", "currency": "CHF" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1965-01" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01" },
            { "id": "retire", "name": "Pensionierung", "kind": "date", "date": "2030-01" },
            { "id": "ahv", "name": "AHV", "kind": "age", "person": "A", "years": 65 },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2039-12" }
        ],
        "pension": {
            "pk": { "capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0 },
            "ahv": { "monthly": 0, "at": "never" }
        },
        "flows": { "income": 0, "spending": 5000 },
        "wealth": { "stocks": 300_000, "bonds": 200_000, "cash": 100_000, "stockShare": 0.6, "reserveMonths": 12 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0.05, "bonds": 0.015, "inflation": 0.01, "saron": 0.01 } },
        "taxes": { "income": [[0, 0.0], [100_000, 0.1]], "wealth": [[0, 0.0], [2_000_000, 0.004]],
            "capital": [[0, 0.0], [1_000_000, 0.07]],
            "propertyGain": { "brackets": [], "reduction": 0.0 } }
    }))
}

fn long_horizon(mut v: Value, end: &str) -> Value {
    v["milestones"][3]["date"] = json!(end);
    v
}

fn house() -> Value {
    json!({ "id": "h", "name": "Haus", "status": "owned", "price": 800_000, "worth": 1_000_000, "sell": "never",
        "fixCosts": 800, "inflation": true,
        "mortgage": { "tranches": [
            { "name": "Fest", "amount": 300_000, "start": "2025-01", "after": "renew",
              "periods": [ { "type": "fixed", "term": 5, "rate": 0.015, "amort": 1500, "amortMode": "direct" },
                           { "type": "saron", "term": 5, "margin": 0.007 } ] },
            { "name": "Saron", "amount": 200_000, "start": "2026-01", "after": "repay",
              "periods": [ { "type": "saron", "term": 10, "margin": 0.006 } ] } ],
            "pillar3a": { "balance": 40_000, "rate": 0.01, "payout": "2034-06", "use": "repay" } } })
}

fn mc(source: &str, paths: usize) -> Value {
    let mut v = long_horizon(base(), "2059-12");
    v["returns"]["series"] = json!("library:Shiller CHF.csv");
    v["returns"]["source"] = json!(source);
    v["returns"][source] = if source == "bootstrap" {
        json!({ "paths": paths, "block": 12, "seed": 2026 })
    } else {
        json!({ "paths": paths, "mu": 0.06, "sigma": 0.16, "df": 5, "jumpLambda": 0.3, "jumpMu": -0.2, "jumpSigma": 0.1, "seed": 2026 })
    };
    v
}

pub(crate) fn cases() -> Vec<(&'static str, Value)> {
    let mut simple = base();
    simple["flows"]["income"] = json!({ "mode": "timed", "rows": [
        { "from": "start", "value": 6000 }, { "from": "retire", "value": 0 } ] });
    simple["milestones"][1]["date"] = json!("2033-01");

    let mut couple = long_horizon(base(), "2044-12");
    couple["household"]["persons"] = json!([
        { "id": "A", "name": "A", "birth": "1965-01" }, { "id": "B", "name": "B", "birth": "1967-06" } ]);
    couple["partner"] = json!({ "income": 2500,
        "pk": { "capital": 350_000, "at": "retire", "lumpsum": 0.3, "conversion": 0.05 },
        "ahv": { "monthly": 1800, "at": "ahv2", "indexed": true } }); // #191: own milestone (65 = 2032-06)
    couple["pension"]["ahv"] = json!({ "monthly": 2400, "at": "ahv", "indexed": true });
    couple["taxes"]["married"] = json!({ "income": [[0, 0.0], [150_000, 0.09]] });

    let mut pk_annuity = long_horizon(base(), "2054-12");
    pk_annuity["pension"]["pk"] = json!({ "capital": 900_000, "at": "retire", "lumpsum": 0, "conversion": 0.058,
        "interest": 0.0125 });
    pk_annuity["pension"]["ahv"] = json!({ "monthly": 2300, "at": "ahv", "indexed": true });

    let mut pk_lump = long_horizon(base(), "2054-12");
    pk_lump["pension"]["pk"] = json!({ "capital": 900_000, "at": "retire", "lumpsum": 1, "conversion": 0.058 });
    pk_lump["pension"]["ahv"] = json!({ "monthly": 2300, "at": "ahv", "indexed": true });

    let mut estate = long_horizon(base(), "2054-12");
    estate["realestate"] = json!({ "emergencyMonths": 6, "properties": [ house() ] });
    estate["flows"]["income"] = json!(12_000); // enough income so that the mortgage stays affordable at every renewal

    let mut historical = long_horizon(base(), "2054-12");
    historical["returns"]["source"] = json!("historical");
    historical["returns"]["series"] = json!("library:Shiller CHF.csv");
    historical["returns"]["startDate"] = json!("1973-01");

    let mut scenarios = mc("bootstrap", 100);
    scenarios["pension"]["pk"] = json!({ "capital": 400_000, "at": "retire", "lumpsum": 0.5, "conversion": 0.05 });
    scenarios["scenarios"] = json!({ "sweeps": [
        { "param": "wealth.stockShare", "from": 0.2, "to": 0.8, "step": 0.3 },
        { "param": "flows.spendingFactor", "from": 0.9, "to": 1.1, "step": 0.1 } ] });

    // Emergency sale: hardly any cash, high spending, house with a mortgage
    let mut emergency = base();
    emergency["wealth"] = json!({ "stocks": 0, "bonds": 0, "cash": 25_000, "stockShare": 0.5, "reserveMonths": 0 });
    emergency["flows"]["spending"] = json!(4500);
    emergency["realestate"] = json!({ "emergencyMonths": 3, "properties": [ house() ] });

    vec![
        ("01-einzelperson", simple),
        ("02-ehepaar", couple),
        ("03-pk-rente", pk_annuity),
        ("04-pk-kapitalbezug", pk_lump),
        ("05-immobilie-hypothek", estate),
        ("06-historisch-1973", historical),
        ("07-bootstrap", mc("bootstrap", 200)),
        ("08-parametrisch", mc("parametric", 200)),
        ("09-szenarien", scenarios),
        ("10-notverkauf", emergency),
    ]
}

/// Result without running time; monthly values condensed to every January, every July and the last month.
/// Next to every condensed list is `recordSums`: per numeric field the sum over all months (#82), so that
/// a change in a month not stored also shows.
fn snapshot(plan: &Value) -> Value {
    let out = api::run(plan, &library(), Some(&library()));
    assert!(out.error.is_none(), "{:?}", out.error);
    condensed(serde_json::to_value(&out).unwrap())
}

/// An answer of the simulation in the form of the golden files (see [`snapshot`]).
pub(crate) fn condensed(mut v: Value) -> Value {
    v.as_object_mut().unwrap().remove("elapsedMs");
    without_codes(&mut v);
    thin(&mut v);
    v
}

/// #171/AK4: The comparison ignores the message codes: `code` and `params` are removed, and a message standing alone
/// (`{code, params, text}`, for example a reason or a label) becomes its text as in the golden files (English since #176).
fn without_codes(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if m.contains_key("code") && m.contains_key("params") {
                m.remove("code");
                m.remove("params");
                if m.len() == 1 {
                    if let Some(t) = m.get("text").cloned() {
                        *v = t;
                        return;
                    }
                }
            }
            m.values_mut().for_each(without_codes);
        }
        Value::Array(a) => a.iter_mut().for_each(without_codes),
        _ => {}
    }
}

/// Sum per numeric field over all months.
fn record_sums(records: &[Value]) -> Value {
    let mut sums = serde_json::Map::new();
    for r in records {
        for (k, x) in r.as_object().into_iter().flatten() {
            if let Some(x) = x.as_f64() {
                let s = sums.entry(k.clone()).or_insert(json!(0.0));
                *s = json!(s.as_f64().unwrap() + x);
            }
        }
    }
    Value::Object(sums)
}

fn thin(v: &mut Value) {
    match v {
        Value::Object(m) => {
            let mut sums = None;
            for (k, x) in m.iter_mut() {
                if k == "records" {
                    if let Value::Array(a) = x {
                        sums = Some(record_sums(a));
                        let n = a.len();
                        let keep: Vec<Value> = a
                            .iter()
                            .enumerate()
                            .filter(|(i, r)| {
                                *i + 1 == n
                                    || r["month"]
                                        .as_str()
                                        .is_some_and(|m| m.ends_with("-01") || m.ends_with("-07"))
                            })
                            .map(|(_, r)| r.clone())
                            .collect();
                        *a = keep;
                    }
                } else {
                    thin(x);
                }
            }
            if let Some(s) = sums {
                m.insert("recordSums".into(), s);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(thin),
        _ => {}
    }
}

/// Numbers with 1e-9 relative tolerance (and 1e-6 absolute), everything else exactly.
pub(crate) fn diff(path: &str, a: &Value, b: &Value, out: &mut Vec<String>) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            if (x - y).abs() > 1e-6_f64.max(1e-9 * x.abs().max(y.abs())) {
                out.push(format!("{path}: {x} statt {y}"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => diff(&format!("{path}.{k}"), v, w, out),
                    None => out.push(format!("{path}.{k}: fehlt im Golden Master")),
                }
            }
            for k in y.keys().filter(|k| !x.contains_key(*k)) {
                out.push(format!("{path}.{k}: fehlt im Ergebnis"));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push(format!("{path}: {} Einträge statt {}", x.len(), y.len()));
            }
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                diff(&format!("{path}[{i}]"), v, w, out);
            }
        }
        _ if a == b => {}
        _ => out.push(format!("{path}: {a} statt {b}")),
    }
}

/// The checked-in golden master of a case.
pub(crate) fn stored(name: &str) -> Value {
    let text = std::fs::read_to_string(dir().join(format!("{name}.json")))
        .unwrap_or_else(|_| panic!("{name}: Golden Master fehlt, mit GOLDEN_UPDATE=1 anlegen"));
    serde_json::from_str(&text).unwrap()
}

// slow: runs every golden plan
#[test]
fn golden_masters() {
    let update = std::env::var("GOLDEN_UPDATE").is_ok();
    std::fs::create_dir_all(dir()).unwrap();
    let mut failures = vec![];
    for (name, plan) in cases() {
        let now = snapshot(&plan);
        let file = dir().join(format!("{name}.json"));
        if update {
            std::fs::write(&file, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
            continue;
        }
        let mut d = vec![];
        diff("", &now, &stored(name), &mut d);
        if !d.is_empty() {
            failures.push(format!(
                "{name}: {} Abweichungen, z. B. {}",
                d.len(),
                d[..d.len().min(5)].join("; ")
            ));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// The golden masters are plausible themselves: they must cover all cases and show their respective purpose.
#[test]
fn golden_cases_exercise_their_feature() {
    // #82/AK2: check the freshly computed result, not the checked-in files
    // (otherwise the test would also pass if GOLDEN_UPDATE=1 had taken over a wrong result).
    let all = cases();
    let get = |n: &str| -> Value { snapshot(&all.iter().find(|(name, _)| *name == n).unwrap().1) };
    let has_event = |v: &Value, kind: &str| {
        v["single"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == kind)
    };
    assert!(has_event(&get("03-pk-rente"), "retirement"));
    assert!(
        get("03-pk-rente")["single"]["summary"]["pensionFundMonthly"]
            .as_f64()
            .unwrap()
            > 4000.0
    );
    assert!(
        get("04-pk-kapitalbezug")["single"]["summary"]["lumpsumNet"]
            .as_f64()
            .unwrap()
            > 800_000.0
    );
    assert!(has_event(&get("05-immobilie-hypothek"), "pillar3aPayout"));
    assert!(has_event(&get("10-notverkauf"), "emergencySale"));
    assert_eq!(
        get("02-ehepaar")["single"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "retirement")
            .count(),
        2
    );
    assert_eq!(get("07-bootstrap")["batch"]["summary"]["runs"], 200);
    assert_eq!(get("08-parametrisch")["batch"]["summary"]["runs"], 200);
    assert_eq!(get("09-szenarien")["scenarios"]["results"].as_array().unwrap().len(), 9);
}

/// #82/AK3: A change in a month that is not stored as a monthly value (March) shows via the
/// sums.
#[test]
fn golden_detects_change_in_any_month() {
    let (_, plan) = cases().swap_remove(0);
    let out = api::run(&plan, &library(), Some(&library()));
    let mut full = serde_json::to_value(&out).unwrap();
    full.as_object_mut().unwrap().remove("elapsedMs");
    let mut changed = full.clone();
    let march = &mut changed["single"]["records"][2];
    assert_eq!(march["month"], "2030-03");
    march["cash"] = json!(march["cash"].as_f64().unwrap() + 1.0);
    thin(&mut full);
    thin(&mut changed);
    let mut d = vec![];
    diff("", &changed, &full, &mut d);
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].starts_with(".single.recordSums.cash:"), "{d:?}");
}

/// #133/AK2: In all ten golden plans (single and detail runs) total wealth changes every month by exactly
/// the ledger (cash flows and valuation changes).
#[test]
fn issue_133_ak2_golden_plans_keep_the_ledger() {
    for (name, plan) in cases() {
        let out = api::run(&plan, &dir(), Some(&library()));
        assert!(out.error.is_none(), "{name}: {:?}", out.error);
        let mut runs: Vec<&engine::sim::SimResult> = out.single.iter().collect();
        if let Some(b) = &out.batch {
            runs.extend(b.details.iter().map(|(_, d)| d));
        }
        assert!(!runs.is_empty(), "{name}");
        for res in runs {
            let mut prev = res.summary.start_total;
            for r in &res.records {
                let (delta, flows) = (r.total - prev, r.ledger.sum());
                assert!(
                    (delta - flows).abs() <= 0.01 + 1e-9 * r.total.abs(),
                    "{name} {}: Total ändert sich um {delta:.4}, Hauptbuch {flows:.4} ({:?})",
                    r.month,
                    r.ledger
                );
                prev = r.total;
            }
        }
    }
}
