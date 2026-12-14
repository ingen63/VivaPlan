//! #210: Reading tools for the results of the session and the data library.

use super::*;

pub(crate) fn result_tools() -> Vec<Value> {
    vec![
    tool(
        "result_list",
        "Results of the session",
        "Lists the results computed in this session: id (r1, …), plan, tool, number of runs, main key figure. \
         Results stay only in the memory of the server; the results of the desktop app are separate.",
        json!({}),
        &[],
    ),
    tool(
        "result_get",
        "Details of a result",
        "Details of a result of the session. view: summary (key figures and the result in words, default), yearly \
         (one row per calendar year, nominal or real), events (events of the run), bands (wealth per year at the \
         percentiles over all runs), variations (short form per combination of the variations: name and key figures; \
         variation picks one combination in full). With several runs \
         percentile picks the run for yearly and events (0 worst, 1, 5, 50, 95, 99; default 50); the runs of the \
         percentiles are ordered by the nominal end wealth, with real by the end wealth in today's purchasing power \
         (the run of a percentile may differ). from and to limit the calendar years. describe with section results \
         explains every field of a year row (monthly averages, sums of the year, nominal fields).",
        json!({
            "result": { "type": "string", "description": "Id of the result (r1, …)." },
            "view": { "type": "string", "enum": VIEWS },
            "percentile": { "type": "integer", "enum": [0, 1, 5, 50, 95, 99] },
            "real": { "type": "boolean", "description": "Values in today's purchasing power instead of nominal (yearly, bands); yearly and events take the run of the percentile in the real order." },
            "from": { "type": "integer", "description": "First calendar year." },
            "to": { "type": "integer", "description": "Last calendar year." },
            "variation": { "type": ["integer", "string"], "description": "View variations: the combination with this number (from 1) or name (wealth.stockShare=0.5) in full." },
        }),
        &["result"],
    ),
    tool(
        "library_list",
        "Data library",
        "Time series of the data library of the app (folder «Zeitreihen» of its data folder): file, currency, period, \
         monthly or yearly, average returns of stocks and bonds and inflation. Plans refer to them as library:<file>.",
        json!({}),
        &[],
    ),
    ]
}

pub(crate) fn library_list(s: &mut Session) -> Outcome {
    if s.data.library().is_none() {
        return Ok(Answer::data(json!({
            "entries": [],
            "note": "No data library found (data folder of the app missing); the engine uses its built-in series.",
        })));
    }
    let out = s.call("library_list", &json!({}), None)?;
    let entries: Vec<Value> = out["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| match (&e["info"], &e["error"]) {
            (Value::Object(i), _) => json!({
                "file": e["file"],
                "reference": format!("library:{}", e["file"].as_str().unwrap_or_default()),
                "currency": i.get("currency"),
                "monthly": i.get("monthly"),
                "first": i.get("first"),
                "last": i.get("last"),
                "saron": i.get("hasSaron"),
                "avgStocks": i.get("avgStocks"),
                "avgBonds": i.get("avgBonds"),
                "avgInflation": i.get("avgInflation"),
            }),
            (_, err) => json!({ "file": e["file"], "error": err.get("text").unwrap_or(err) }),
        })
        .collect();
    Ok(Answer::data(json!({
        "entries": entries,
        "note": "Average returns per year as fractions (0.05 = 5 %).",
    })))
}

/// Swiss format of an amount: 1'234'567.
pub(crate) fn money(v: &Value) -> String {
    v.as_f64().map_or_else(|| "?".into(), crate::chf)
}

/// `2041-06` → `06.2041`.
pub(crate) fn month(v: &Value) -> String {
    match v.as_str().and_then(|s| s.split_once('-')) {
        Some((y, m)) => format!("{m}.{y}"),
        None => "?".into(),
    }
}

/// #209/#210: The result in words (English, without HTML) from the digest of the engine; the numbers come from it.
pub(crate) fn verdict_text(d: &Value, currency: &str) -> String {
    let end = d["endWealth"]
        .as_array()
        .and_then(|a| a.iter().find(|e| e["percent"] == 50));
    let mut out = match d["verdict"].as_str() {
        Some("lasts") => format!(
            "The wealth lasts until the end of the plan and then amounts to {currency} {} nominal ({currency} {} in today's purchasing power).",
            money(&end.map_or(Value::Null, |e| e["nominal"].clone())),
            money(&end.map_or(Value::Null, |e| e["real"].clone()))
        ),
        Some("depleted") => format!("The wealth is depleted in {}.", month(&d["depleted"])),
        Some(class) => {
            let rate = d["successRate"].as_f64().unwrap_or(0.0) * 100.0;
            let mut t = format!("In {rate:.1} % of the runs ({class}) the wealth lasts until the end of the plan.");
            if !d["depleted"].is_null() {
                // #446/AK1: the earliest month over all runs, not the run at percentile 0
                t.push_str(&format!(
                    " Earliest depletion in any run: the money is depleted in {}.",
                    month(&d["depleted"])
                ));
            }
            t
        }
        None => String::new(),
    };
    if let Some(e) = emergencies_text(d) {
        out.push(' ');
        out.push_str(&e);
    }
    if let Some(gap) = crate::mcp::shortfall::verdict(d, money, currency) {
        out.push(' ');
        out.push_str(&gap);
    }
    match d["next"].as_str() {
        Some("scenarios") => out.push_str(
            " Next step: variations show how strongly the result depends on spending, stock share or lump sum.",
        ),
        Some("optimize") => {
            out.push_str(" Next step: the optimization looks for a withdrawal strategy that fits the goals better.")
        }
        _ => {}
    }
    out
}

/// #446/AK2: Emergency sales and forced mortgage repayments of a single run with their month (MM.YYYY); `None` without.
fn emergencies_text(d: &Value) -> Option<String> {
    let list: Vec<String> = d["emergencies"]
        .as_array()?
        .iter()
        .map(|e| {
            let what = match e["kind"].as_str() {
                Some("emergencySale") => "emergency sale of a property",
                _ => "forced mortgage repayment (lump sum at a renewal)",
            };
            format!("{what} in {}", month(&e["month"]))
        })
        .collect();
    (!list.is_empty()).then(|| format!("Not planned: {}.", list.join(", ")))
}

/// #265: Which order of the runs the end wealth per percentile follows (several runs only).
pub(crate) fn percentile_order(d: &Value) -> Option<&'static str> {
    match d["realOrder"].as_bool()? {
        true => Some(
            "endWealth per percentile: nominal from the runs ordered by nominal end wealth, real from the runs ordered \
             by end wealth in today's purchasing power; the run of a percentile may differ between the two.",
        ),
        false => Some(
            "endWealth per percentile: runs ordered by nominal end wealth; real is the value of the same run in \
             today's purchasing power (result saved without the real order), so it need not ascend.",
        ),
    }
}

pub(crate) fn result_list(s: &Session) -> Answer {
    let list: Vec<Value> = s
        .results
        .iter()
        .map(|r| {
            if r.kind == "evaluate" {
                let best = &r.result["result"]["ranking"][0];
                return json!({
                    "result": r.id,
                    "plan": r.plan,
                    "tool": r.kind,
                    "variants": r.result["result"]["variants"],
                    "best": if best.is_null() { Value::Null } else { json!({ "settings": best["settings"], "objective": best["confirm"]["objective"] }) },
                    "secondsAgo": r.at.elapsed().as_secs(),
                });
            }
            let d = s
                .call("digest", &json!({ "result": r.result }), None)
                .unwrap_or(Value::Null);
            json!({
                "result": r.id,
                "plan": r.plan,
                "tool": r.kind,
                "runs": d["runs"],
                "successRate": d.get("successRate"),
                "verdict": d["verdict"],
                "secondsAgo": r.at.elapsed().as_secs(),
            })
        })
        .collect();
    Answer::results(json!({ "results": list }))
}

/// Run of a result for yearly values and events: the single run or a percentile of the batch. #265: with `real` the
/// run of the percentile in the order by real end wealth (results before #265: the nominal order).
pub(crate) fn pick_run(result: &Value, percentile: Option<i64>, real: bool) -> Result<(&Value, Option<i64>), String> {
    if !result["single"].is_null() {
        return Ok((&result["single"], None));
    }
    let real_details = result["batch"]["detailsReal"].as_array().filter(|_| real);
    let details = real_details
        .or_else(|| result["batch"]["details"].as_array())
        .ok_or("The result has no run")?;
    let want = percentile.unwrap_or(50);
    details
        .iter()
        .find(|d| d[0].as_i64() == Some(want))
        .map(|d| (&d[1], Some(want)))
        .ok_or_else(|| {
            let have: Vec<String> = details.iter().map(|d| d[0].to_string()).collect();
            format!("No run at percentile {want}; percentiles: {}", have.join(", "))
        })
}

pub(crate) fn year_of(v: &Value) -> Option<i64> {
    v.as_str()?.split('-').next()?.parse().ok()
}

pub(crate) fn result_get(s: &mut Session, args: &Value) -> Outcome {
    let r = s.result(arg(args, "result").unwrap_or_default())?;
    if r.kind == "evaluate" {
        // #211: An experiment keeps the metrics of its variants, no single runs.
        if arg(args, "view").is_some_and(|v| v != "summary") {
            return Err(format!(
                "The result {} is an experiment (evaluate) and has only the view summary; for yearly values, events \
                 and bands compute the plan with simulation_run",
                r.id
            ));
        }
        return Ok(
            Answer::results(json!({ "result": r.id, "plan": r.plan, "experiment": r.result }))
                .of_experiment(&r.result["result"]["experiment"]),
        );
    }
    let plan = s.plans.iter().find(|p| p.id == r.plan);
    let currency = plan
        .and_then(|p| p.plan["project"]["currency"].as_str())
        .unwrap_or("CHF")
        .to_string();
    let file = plan.and_then(|p| p.file.clone());
    let v = ViewArgs::of(args);
    if let Some(e) = r.result["error"].get("text") {
        return Err(format!(
            "The result {} has no run: {}",
            r.id,
            e.as_str().unwrap_or_default()
        ));
    }
    let head = json!({ "result": r.id, "plan": r.plan, "currency": currency });
    let mut out = head.as_object().expect("object").clone();
    let result = &r.result;
    match arg(args, "view").unwrap_or("summary") {
        "summary" => summary_view(s, result, &currency, file.as_deref(), &mut out)?,
        "yearly" => yearly_view(s, result, file.as_deref(), &v, &mut out)?,
        "events" => events_view(result, &v, &mut out)?,
        "bands" => bands_view(result, &v, &mut out)?,
        "variations" => crate::mcp::variations::view(&result["scenarios"], args.get("variation"), &mut out)?,
        _ => unreachable!("checked against the enum"),
    }
    Ok(Answer::results(Value::Object(out)))
}

/// Arguments of `result_get` for the views with years and runs.
pub(crate) struct ViewArgs {
    pub(crate) from: i64,
    pub(crate) to: i64,
    pub(crate) real: bool,
    pub(crate) percentile: Option<i64>,
}

impl ViewArgs {
    pub(crate) fn of(args: &Value) -> Self {
        ViewArgs {
            from: args.get("from").and_then(Value::as_i64).unwrap_or(i64::MIN),
            to: args.get("to").and_then(Value::as_i64).unwrap_or(i64::MAX),
            real: args.get("real").and_then(Value::as_bool).unwrap_or(false),
            percentile: args.get("percentile").and_then(Value::as_i64),
        }
    }

    /// The calendar year is within `from` and `to`.
    pub(crate) fn contains(&self, year: i64) -> bool {
        (self.from..=self.to).contains(&year)
    }

    pub(crate) fn basis(&self) -> &'static str {
        if self.real {
            "real (today's purchasing power)"
        } else {
            "nominal"
        }
    }
}

/// View `summary`: key figures and the result in words.
pub(crate) fn summary_view(
    s: &Session,
    result: &Value,
    currency: &str,
    file: Option<&Path>,
    out: &mut Map<String, Value>,
) -> Result<(), String> {
    let d = s.call("digest", &json!({ "result": result }), file)?;
    out.insert("verdict".into(), json!(verdict_text(&d, currency)));
    if let Some(order) = percentile_order(&d) {
        out.insert("percentileOrder".into(), json!(order));
    }
    if let Some(note) = crate::mcp::shortfall::summary_note(&d) {
        out.insert("shortfall".into(), json!(note));
    }
    // #449/AK10: the emergencies with their month only in the verdict, the digest names their number
    let mut d = d;
    if let Some(n) = d["emergencies"].as_array().map(Vec::len) {
        d["emergencies"] = json!(n);
    }
    out.insert("digest".into(), d);
    out.insert("checks".into(), json!(result["issues"].as_array().map_or(0, Vec::len)));
    out.insert(
        "variations".into(),
        json!(result["scenarios"]["results"].as_array().map_or(0, Vec::len)),
    );
    out.insert("elapsedMs".into(), result["elapsedMs"].clone());
    Ok(())
}

/// View `yearly`: one row per calendar year of the run of the percentile.
pub(crate) fn yearly_view(
    s: &Session,
    result: &Value,
    file: Option<&Path>,
    v: &ViewArgs,
    out: &mut Map<String, Value>,
) -> Result<(), String> {
    let (run, pct) = pick_run(result, v.percentile, v.real)?;
    let y = s.call("yearly", &json!({ "run": run }), file)?;
    let rows: Vec<Value> = y[if v.real { "real" } else { "nominal" }]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["year"].as_i64().is_some_and(|y| v.contains(y)))
        .cloned()
        .collect();
    out.insert("percentile".into(), json!(pct));
    out.insert("basis".into(), json!(v.basis()));
    if v.real {
        // #445/AK1: the fields that stay nominal with real: true
        out.insert(
            "nominal".into(),
            json!({ "fields": engine::describe::NOMINAL_IN_REAL, "note": "Stay nominal with real: true; describe section results explains every field." }),
        );
    }
    if let Some(note) = crate::mcp::shortfall::yearly_note(&rows) {
        out.insert("shortfall".into(), json!(note));
    }
    // #449/AK1: column names once, values as lists
    let table = crate::mcp::compact::columns(&rows);
    out.insert("columns".into(), table["columns"].clone());
    out.insert("rows".into(), table["rows"].clone());
    Ok(())
}

/// View `events`: events of the run of the percentile.
pub(crate) fn events_view(result: &Value, v: &ViewArgs, out: &mut Map<String, Value>) -> Result<(), String> {
    let (run, pct) = pick_run(result, v.percentile, v.real)?;
    let events: Vec<Value> = run["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| year_of(&e["month"]).is_some_and(|y| v.contains(y)))
        .map(|e| json!({ "month": e["month"], "kind": e["kind"], "text": e["text"] }))
        .collect();
    out.insert("percentile".into(), json!(pct));
    out.insert("events".into(), Value::Array(events));
    Ok(())
}

/// View `bands`: wealth per calendar year at the percentiles over all runs.
pub(crate) fn bands_view(result: &Value, v: &ViewArgs, out: &mut Map<String, Value>) -> Result<(), String> {
    let b = &result["batch"]["bands"];
    if b.is_null() {
        return Err("The result is a single run without bands; use view yearly".into());
    }
    let b = if v.real { &b["real"] } else { b };
    let keys = ["min", "p1", "p5", "p25", "p50", "p75", "p95", "p99"];
    let months = b["months"].as_array().cloned().unwrap_or_default();
    // One row per calendar year: the last month of the year in the plan.
    let rows: Vec<Value> = (0..months.len())
        .filter(|&i| i + 1 == months.len() || year_of(&months[i]) != year_of(&months[i + 1]))
        .filter(|&i| year_of(&months[i]).is_some_and(|y| v.contains(y)))
        .map(|i| {
            let mut row = Map::new();
            row.insert("month".into(), months[i].clone());
            for k in keys {
                row.insert(k.into(), b[k][i].clone());
            }
            Value::Object(row)
        })
        .collect();
    out.insert("basis".into(), json!(v.basis()));
    out.insert(
        "meaning".into(),
        json!("Total wealth at the end of each year at the percentiles over all runs; min is the worst value of the month."),
    );
    out.insert("rows".into(), Value::Array(rows));
    Ok(())
}
