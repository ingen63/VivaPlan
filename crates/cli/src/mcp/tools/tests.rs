use super::*;
use std::collections::BTreeMap;

fn session() -> Session {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    Session::new(
        crate::AppData {
            library: Some(lib),
            settings: Map::new(),
        },
        false,
    )
}

fn ok(o: Option<Outcome>) -> Value {
    match o.expect("known tool") {
        Ok(a) => a.data,
        Err(e) => panic!("{e}"),
    }
}

fn err(o: Option<Outcome>) -> String {
    match o.expect("known tool") {
        Ok(a) => panic!("expected an error, got {}", a.data),
        Err(e) => e,
    }
}

/// #210/AK2: The tool list holds exactly the reading tools of #210, each marked as read-only.
#[test]
fn issue_210_ak2_tool_list_reading_only() {
    let names: Vec<String> = list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(
        names,
        [
            "describe",
            "plan_open",
            "plan_get",
            "plan_schema",
            "plan_validate",
            "result_list",
            "result_get",
            "library_list",
            // #211: the computing tools change no file either.
            "simulation_run",
            "evaluate",
            // #212: changing the working copy and saving.
            "plan_set",
            "plan_changes",
            "plan_undo",
            "plan_apply",
            "plan_save"
        ]
    );
    for t in list() {
        // #346/AK4: plan_set, plan_changes, plan_undo and plan_apply change only the working copy in memory, no
        // file and nothing outside the server, so they count as reading only; plan_save is the only exception.
        let writes = t["name"] == "plan_save";
        assert_eq!(t["annotations"]["readOnlyHint"], !writes, "{}", t["name"]);
        assert_eq!(t["annotations"]["openWorldHint"], false, "{}", t["name"]);
        // #212: only plan_save writes on the disk (concept, section 5).
        assert_eq!(
            t["annotations"]["destructiveHint"],
            t["name"] == "plan_save",
            "{}",
            t["name"]
        );
        assert_eq!(t["inputSchema"]["type"], "object");
    }
}

/// #212/AK3: --read-only removes plan_save from the tool list; a call of it is an unknown tool.
#[test]
fn issue_212_ak3_read_only_without_plan_save() {
    let mut s = session();
    let names = |s: &Session| -> Vec<String> {
        listed(s)
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(names(&s).contains(&"plan_save".to_string()));
    s.read_only = true;
    let left = names(&s);
    assert_eq!(left.len(), list().len() - 1);
    assert!(!left.contains(&"plan_save".to_string()));
    assert!(left.contains(&"plan_set".to_string()) && left.contains(&"plan_apply".to_string()));
    assert!(call(&mut s, "plan_save", &json!({ "plan": "p1" })).is_none());
}

/// #346/AK1, AK2: the tools that change the working copy count as reading only; plan_save writes and destroys.
#[test]
fn issue_346_ak1_ak2_only_plan_save_is_not_read_only() {
    let hints = |name: &str| list().into_iter().find(|t| t["name"] == name).unwrap()["annotations"].clone();
    for name in ["plan_set", "plan_undo", "plan_apply", "plan_changes"] {
        let h = hints(name);
        assert_eq!(h["readOnlyHint"], true, "{name}");
        assert_eq!(h["destructiveHint"], false, "{name}");
        assert_eq!(h["openWorldHint"], false, "{name}");
    }
    let save = hints("plan_save");
    assert_eq!(save["readOnlyHint"], false);
    assert_eq!(save["destructiveHint"], true);
    let not_read_only: Vec<Value> = list()
        .into_iter()
        .filter(|t| t["annotations"]["readOnlyHint"] != true)
        .map(|t| t["name"].clone())
        .collect();
    assert_eq!(not_read_only, [json!("plan_save")]);
}

/// #346/AK3: with --read-only every offered tool is marked as reading only, so the AI app asks for nothing.
#[test]
fn issue_346_ak3_read_only_offers_only_read_only_tools() {
    let mut s = session();
    s.read_only = true;
    let offered = listed(&s);
    assert!(!offered.is_empty());
    for t in offered {
        assert_eq!(t["annotations"]["readOnlyHint"], true, "{}", t["name"]);
        assert_eq!(t["annotations"]["destructiveHint"], false, "{}", t["name"]);
    }
}

/// #210/AK2: plan_open, plan_get, plan_validate on the example plan; the first opening brings the notes.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_210_ak2_open_get_validate_the_example() {
    let mut s = session();
    let o = ok(call(&mut s, "plan_open", &json!({ "example": true })));
    assert_eq!(o["plan"], "p1");
    assert_eq!(o["persons"], 1);
    assert_eq!(o["properties"], 3);
    assert_eq!(o["period"]["start"], "2026-03");
    assert_eq!(o["name"], "Plan");
    assert!(o["privacy"].as_str().unwrap().contains("your AI"));
    let again = ok(call(&mut s, "plan_open", &json!({ "example": true })));
    assert_eq!(again["plan"], "p2");
    assert!(again.get("privacy").is_none());

    let get = ok(call(
        &mut s,
        "plan_get",
        &json!({ "plan": "p1", "section": "household" }),
    ));
    assert_eq!(get["value"]["persons"][0]["name"], "Person 1");
    let field = ok(call(
        &mut s,
        "plan_get",
        &json!({ "plan": "p1", "path": "household.persons.0.birth" }),
    ));
    assert_eq!(field["value"], "1970-06");
    let sections = ok(call(&mut s, "plan_get", &json!({ "plan": "p1" })));
    assert!(sections["sections"].as_array().unwrap().len() > 5);
    assert!(err(call(
        &mut s,
        "plan_get",
        &json!({ "plan": "p1", "path": "household.nobody" })
    ))
    .contains("does not exist"));
    assert!(err(call(&mut s, "plan_get", &json!({ "plan": "p9" }))).contains("open plans: p1, p2"));

    let v = ok(call(&mut s, "plan_validate", &json!({ "plan": "p1" })));
    assert_eq!(v["errors"], 0);
    assert!(v["messages"].is_array());
}

/// #302/AK2: The hint next of plan_open new: true says that a file name alone is enough for plan_save and that the
/// file lands in the first released plan folder.
#[test]
fn issue_302_ak2_next_of_a_new_plan_names_a_file_name() {
    let mut s = session();
    let o = ok(call(&mut s, "plan_open", &json!({ "new": true })));
    let next = o["next"].as_str().unwrap();
    assert!(
        next.contains("save with plan_save and a file name such as `My plan.vplan`"),
        "{next}"
    );
    assert!(next.contains("first released plan folder"), "{next}");
}

/// #269/AK2: new: true opens the empty plan of the engine without a file and lists the missing inputs; new together
/// with path or example is an error.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_269_ak2_new_opens_an_empty_plan_with_the_missing_inputs() {
    let mut s = session();
    let o = ok(call(&mut s, "plan_open", &json!({ "new": true })));
    assert_eq!(o["plan"], "p1");
    assert_eq!(o["file"], "(new plan)");
    assert_eq!((o["persons"].clone(), o["partner"].clone()), (json!(1), json!(false)));
    assert_eq!(
        (o["properties"].clone(), o["pillar3aAccounts"].clone()),
        (json!(0), json!(0))
    );
    let now = engine::api::current_month();
    assert_eq!(o["period"]["start"], now.iso());
    let paths = |k: &str| -> Vec<String> {
        o[k].as_array()
            .unwrap()
            .iter()
            .map(|m| m["path"].as_str().unwrap().to_string())
            .collect()
    };
    let needed: Vec<String> = NEEDED.iter().map(|(p, _)| p.to_string()).collect();
    assert_eq!(paths("missing"), needed);
    assert!(paths("assumed").contains(&"household.persons.0.birth".to_string()));
    // #272/AK4: the municipality is missing in the plan itself
    for (path, _) in NEEDED
        .iter()
        .chain(ASSUMED)
        .filter(|(p, _)| *p != "taxes.location.municipality")
    {
        assert!(at_path(&s.plan("p1").unwrap().plan, path).is_some(), "{path}");
    }
    assert!(o["missing"][1]["ask"].as_str().unwrap().contains("income"));
    assert!(o["alsoAsk"].as_str().unwrap().contains("Partner"));
    assert!(o["next"].as_str().unwrap().contains("never invent"));
    assert_eq!(o["checks"]["errors"], 2); // only the name of the person and the municipality (#272)
                                          // the working copy is the plan of the engine (brought up to date like every plan)
    let plan = &s.plan("p1").unwrap().plan;
    assert_eq!(plan["household"]["persons"][0]["birth"], now.plus(-720).iso());
    assert_eq!(plan["wealth"]["stocks"], 0);
    // a filled-in value is no longer missing; the example plan and files have no such list
    let mut filled = plan.clone();
    filled["flows"]["income"] = json!({ "mode": "const", "value": 90000 });
    filled["household"]["persons"][0]["name"] = json!("Person 1");
    let m = missing_inputs(&filled);
    assert_eq!(m["missing"].as_array().unwrap().len(), NEEDED.len() - 2);
    let ex = ok(call(&mut s, "plan_open", &json!({ "example": true, "new": false })));
    assert!(ex.get("missing").is_none() && ex["file"] == "(example plan)");
    for bad in [
        json!({ "new": true, "example": true }),
        json!({ "new": true, "path": "x.vplan" }),
    ] {
        assert!(
            err(call(&mut s, "plan_open", &bad)).contains("without path and example"),
            "{bad}"
        );
    }
    assert!(err(call(&mut s, "plan_open", &json!({}))).contains("new: true"));
}

/// #269/AK2: empty inputs are 0, an empty text, a constant course with 0 or no value at all.
#[test]
fn issue_269_ak2_empty_input() {
    for v in [
        json!(0),
        json!(0.0),
        json!(" "),
        json!({ "mode": "const", "value": 0 }),
        Value::Null,
    ] {
        assert!(empty_input(Some(&v)), "{v}");
    }
    assert!(empty_input(None));
    for v in [
        json!(1),
        json!(-5),
        json!("A"),
        json!({ "mode": "const", "value": 2 }),
        json!({ "mode": "timed" }),
        json!(true),
    ] {
        assert!(!empty_input(Some(&v)), "{v}");
    }
}

/// #210/AK2: Wrong calls come back as tool errors with a hint, not as protocol errors.
#[test]
fn issue_210_ak2_wrong_arguments_are_tool_errors() {
    let mut s = session();
    assert!(call(&mut s, "plan_preview", &json!({})).is_none());
    assert!(err(call(&mut s, "plan_open", &json!({}))).contains("example: true"));
    assert!(err(call(&mut s, "plan_open", &json!({ "path": "/etc/passwd" }))).contains(".vplan"));
    assert!(err(call(&mut s, "plan_open", &json!({ "pfad": "x" }))).contains("Unknown argument pfad"));
    assert!(err(call(&mut s, "plan_get", &json!({}))).contains("Argument plan missing"));
    assert!(err(call(&mut s, "plan_get", &json!({ "plan": 1 }))).contains("type string"));
    assert!(err(call(&mut s, "result_get", &json!({ "result": "r1", "view": "all" }))).contains("not one of"));
    assert!(err(call(&mut s, "result_get", &json!({ "result": "r1" }))).contains("no results yet"));
    let missing = err(call(&mut s, "plan_open", &json!({ "path": "/nowhere/x.vplan" })));
    assert!(missing.contains("x.vplan"), "{missing}");
}

/// #210/AK2: plan_schema gives the sections, a section with its definitions, a single definition.
// slow: reads the whole schema once per section of the plan
#[test]
fn issue_210_ak2_schema_parts() {
    let all = ok(call(&mut session(), "plan_schema", &json!({})));
    assert!(all["sections"]["household"].is_string() || all["sections"]["household"].is_null());
    assert!(all["sections"].as_object().unwrap().contains_key("realestate"));
    let h = ok(call(&mut session(), "plan_schema", &json!({ "section": "household" })));
    assert!(h["definitions"]["Person"].is_object(), "{h}");
    let p = ok(call(&mut session(), "plan_schema", &json!({ "definition": "Person" })));
    assert!(p["schema"]["properties"]["birth"].is_object());
    assert!(err(call(&mut session(), "plan_schema", &json!({ "section": "x" }))).contains("Unknown section"));
    assert!(err(call(&mut session(), "plan_schema", &json!({ "definition": "x" }))).contains("Unknown definition"));
    for sec in schema()["properties"].as_object().unwrap().keys() {
        let a = ok(call(&mut session(), "plan_schema", &json!({ "section": sec })));
        assert!(a.to_string().chars().count() < super::super::MAX_CHARS, "{sec}");
    }
}

/// #210/AK2, AK4: library_list shows the files of the data library with references; describe answers per section.
#[test]
fn issue_210_ak2_library_and_describe() {
    let mut s = session();
    let l = ok(call(&mut s, "library_list", &json!({})));
    let entries = l["entries"].as_array().unwrap();
    assert!(!entries.is_empty());
    assert!(entries[0]["reference"].as_str().unwrap().starts_with("library:"));
    let mut none = Session::new(
        crate::AppData {
            library: None,
            settings: Map::new(),
        },
        false,
    );
    assert_eq!(ok(call(&mut none, "library_list", &json!({})))["entries"], json!([]));
    let d = ok(call(&mut s, "describe", &json!({ "section": "metrics" })));
    assert!(d["metrics"].is_object(), "{d}");
    assert!(d.get("fields").is_none_or(Value::is_null));
}

/// #304/AK3, AK2: simulation_run points to the section choices for the source; describe answers it with the labels
/// in the language of the app's settings (fr) and stays under the limit of a tool result.
#[test]
fn issue_304_ak3_simulation_run_points_to_choices() {
    let all = list();
    let run = all.iter().find(|t| t["name"] == "simulation_run").unwrap();
    let d = run["description"].as_str().unwrap();
    assert!(d.contains("describe with section choices"), "{d}");
    assert!(d.contains("«Monte Carlo · historisch» is bootstrap"), "{d}");
    let desc = all.iter().find(|t| t["name"] == "describe").unwrap();
    assert!(desc["inputSchema"]["properties"]["section"]["enum"]
        .as_array()
        .unwrap()
        .contains(&json!("choices")));
    let mut settings = Map::new();
    settings.insert("language".into(), json!("fr"));
    let mut s = Session::new(
        crate::AppData {
            library: None,
            settings,
        },
        false,
    );
    let c = ok(call(&mut s, "describe", &json!({ "section": "choices" })));
    assert_eq!(c["choices"]["language"], "fr", "{c}");
    let fr: Value = serde_json::from_str(include_str!("../../../../app/ui/i18n/fr.json")).unwrap();
    let label = fr["source.bootstrap"].as_str().unwrap();
    let text = c["choices"]["fields"]["returns.source"]["bootstrap"].as_str().unwrap();
    assert!(text.starts_with(&format!("«{label}»")), "{text}");
    assert!(c.to_string().chars().count() < super::super::MAX_CHARS);
}

/// #271/AK8: plan_set sets the care home of a person (also as a whole object), describe names its fields.
#[test]
fn issue_271_ak8_care_home_over_plan_set_and_describe() {
    let mut s = session();
    ok(call(&mut s, "plan_open", &json!({ "example": true })));
    let care = json!({ "age": 85, "monthly": 9000, "sell": true });
    let set = ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "household.persons.0.careHome", "value": care }] }),
    ));
    assert_eq!(set["changes"][0]["new"], care, "{set}");
    ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "household.persons.0.careHome.monthly", "value": 8000 }] }),
    ));
    assert_eq!(
        s.plans[0].plan["household"]["persons"][0]["careHome"]["monthly"],
        json!(8000)
    );
    let d = ok(call(&mut s, "describe", &json!({ "section": "fields" }))).to_string();
    for field in ["careHome", "monthly", "sell"] {
        assert!(d.contains(field), "{field}");
    }
}

/// #149: a new plan has the taxable yield of the wealth (2 % / 1 %), plan_set changes it (also on the example
/// without the field), the validation rejects a rate above 100 % and describe names the fields.
#[test]
fn issue_149_investment_yield_over_plan_set_and_describe() {
    let mut s = session();
    ok(call(&mut s, "plan_open", &json!({ "new": true })));
    assert_eq!(
        s.plans[0].plan["taxes"]["investmentYield"],
        json!({ "stocks": 0.02, "bonds": 0.01 })
    );
    let mut s = session();
    ok(call(&mut s, "plan_open", &json!({ "example": true })));
    assert!(s.plans[0].plan["taxes"].get("investmentYield").is_none());
    let rates = json!({ "stocks": 0.025, "bonds": 0.01 });
    let set = ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "taxes.investmentYield", "value": rates }] }),
    ));
    assert_eq!(set["changes"][0]["new"], rates, "{set}");
    ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "taxes.investmentYield.bonds", "value": 0.015 }] }),
    ));
    assert_eq!(s.plans[0].plan["taxes"]["investmentYield"]["bonds"], json!(0.015));
    let v = ok(call(&mut s, "plan_validate", &json!({ "plan": "p1" }))).to_string();
    assert!(!v.contains("investmentYield"), "{v}");
    ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "taxes.investmentYield.stocks", "value": 1.5 }] }),
    ));
    let v = ok(call(&mut s, "plan_validate", &json!({ "plan": "p1" }))).to_string();
    assert!(v.contains("taxes.investmentYield.stocks"), "{v}");
    let d = ok(call(&mut s, "describe", &json!({ "section": "fields" }))).to_string();
    for field in ["taxes.investmentYield", "Taxable dividends", "Taxable coupons"] {
        assert!(d.contains(field), "{field}");
    }
}

/// #273: a new plan uses the default tax value of the properties, the example does not; plan_set switches it on
/// and describe names the field.
#[test]
fn issue_273_default_tax_value_over_plan_set_and_describe() {
    let mut s = session();
    ok(call(&mut s, "plan_open", &json!({ "new": true })));
    assert_eq!(s.plans[0].plan["realestate"]["defaultTaxValue"], json!(true));
    let mut s = session();
    ok(call(&mut s, "plan_open", &json!({ "example": true })));
    assert!(s.plans[0].plan["realestate"].get("defaultTaxValue").is_none());
    ok(call(
        &mut s,
        "plan_set",
        &json!({ "plan": "p1", "changes": [{ "path": "realestate.defaultTaxValue", "value": true }] }),
    ));
    assert_eq!(s.plans[0].plan["realestate"]["defaultTaxValue"], json!(true));
    let v = ok(call(&mut s, "plan_validate", &json!({ "plan": "p1" }))).to_string();
    assert!(!v.contains("defaultTaxValue"), "{v}");
    let d = ok(call(&mut s, "describe", &json!({ "section": "fields" }))).to_string();
    for field in ["defaultTaxValue: boolean", "default of 50 %"] {
        assert!(d.contains(field), "{field}");
    }
}

/// The example plan computed as the app does (dispatch `run_simulation`), kept as a result of the session.
/// #449/AK1: The year rows of an answer in columns as objects with the column names as keys.
fn objects(y: &Value) -> Vec<Value> {
    let names = y["columns"].as_array().unwrap();
    y["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let o: Map<String, Value> = names
                .iter()
                .zip(r.as_array().unwrap())
                .map(|(n, v)| (n.as_str().unwrap().to_string(), v.clone()))
                .collect();
            Value::Object(o)
        })
        .collect()
}

fn computed(s: &mut Session) -> (String, Value) {
    ok(call(s, "plan_open", &json!({ "example": true })));
    let plan = s.with_settings(&s.plans[0].plan);
    let run = s.call("run_simulation", &json!({ "plan": plan }), None).unwrap();
    (s.add_result("p1", "simulation_run", run.clone()), run)
}

/// #210/AK3: The key figures of result_get are those of the app: digest and yearly values come from the same
/// command of the dispatcher that the desktop app answers (contract test #142), unchanged.
// slow: computes the example plan as the app does
#[test]
fn issue_210_ak3_key_figures_as_in_the_app() {
    let mut s = session();
    let (id, run) = computed(&mut s);
    let lib = s.data.library().unwrap().to_path_buf();
    let app = |cmd: &str, args: Value| engine::dispatch::call(cmd, &args, &lib, Path::new("/")).unwrap();
    let sum = ok(call(&mut s, "result_get", &json!({ "result": id })));
    // #449/AK10: the digest counts the emergencies, the verdict names their months
    let mut digest = app("digest", json!({ "result": run }));
    if let Some(n) = digest["emergencies"].as_array().map(Vec::len) {
        digest["emergencies"] = json!(n);
    }
    assert_eq!(sum["digest"], digest);
    assert!(sum["verdict"].as_str().unwrap().starts_with("The wealth"));
    let run_value = if run["single"].is_null() {
        run["batch"]["details"][3][1].clone()
    } else {
        run["single"].clone()
    };
    let y = ok(call(
        &mut s,
        "result_get",
        &json!({ "result": id, "view": "yearly", "real": true }),
    ));
    // #449/AK1: the rows in columns
    let rows = app("yearly", json!({ "run": run_value }))["real"].clone();
    assert_eq!(
        y["rows"],
        crate::mcp::compact::columns(rows.as_array().unwrap())["rows"]
    );
    let part = ok(call(
        &mut s,
        "result_get",
        &json!({ "result": id, "view": "yearly", "from": 2030, "to": 2031 }),
    ));
    let years: Vec<i64> = objects(&part).iter().map(|r| r["year"].as_i64().unwrap()).collect();
    assert_eq!(years, [2030, 2031]);
    let ev = ok(call(&mut s, "result_get", &json!({ "result": id, "view": "events" })));
    assert!(!ev["events"].as_array().unwrap().is_empty());
    let list = ok(call(&mut s, "result_list", &json!({})));
    assert_eq!(list["results"][0]["result"], id);
}

/// #281/AK5: the yearly values of result_get carry the taxable income of the tax year (canton), nominal and real.
// slow: computes the example plan as the app does
#[test]
fn issue_281_ak5_yearly_values_with_taxable_income() {
    let mut s = session();
    let (id, _) = computed(&mut s);
    for real in [false, true] {
        let y = ok(call(
            &mut s,
            "result_get",
            &json!({ "result": id, "view": "yearly", "real": real }),
        ));
        let rows = objects(&y);
        assert!(rows.iter().all(|r| r["taxableIncome"].is_number()), "real {real}");
        assert!(
            rows.iter().any(|r| r["taxableIncome"].as_f64().unwrap() > 0.0),
            "real {real}"
        );
    }
}

/// #429/AK1, #429/AK4: The year rows of result_get carry cash, bonds and stocks of the last month of the row of the
/// chosen percentile's run, the month records the chart of the liquid wealth by asset class draws; their sum is liquid.
// slow: computes the example plan as the app does
#[test]
fn issue_429_ak1_ak4_yearly_buckets_of_the_chosen_run() {
    let mut s = session();
    let (id, run) = computed(&mut s);
    for pct in [5, 50] {
        let y = ok(call(
            &mut s,
            "result_get",
            &json!({ "result": id, "view": "yearly", "percentile": pct }),
        ));
        let (picked, _) = pick_run(&run, Some(pct), false).unwrap();
        let records = picked["records"].as_array().unwrap();
        let rows = objects(&y);
        assert!(!rows.is_empty());
        for row in &rows {
            let year = row["year"].to_string();
            let last = records
                .iter()
                .rev()
                .find(|r| r["month"].as_str().unwrap().starts_with(&year))
                .unwrap();
            let v = |r: &Value, k: &str| r[k].as_f64().unwrap_or_else(|| panic!("{k} {r}"));
            for key in ["cash", "bonds", "stocks"] {
                assert_eq!(v(row, key), v(last, key), "{key} {year} p{pct}");
            }
            assert!((v(row, "cash") + v(row, "bonds") + v(row, "stocks") - v(row, "liquid")).abs() < 0.01);
        }
    }
}

/// #265/AK6: With real, yearly values and events take the run of the percentile in the real order (results before
/// #265: the nominal order); the summary says which order the end wealth per percentile follows.
#[test]
fn issue_265_ak6_real_order_for_runs_and_summary() {
    let result = json!({ "batch": {
            "details": [[50, { "label": "nominal" }]],
            "detailsReal": [[50, { "label": "real" }]] } });
    assert_eq!(pick_run(&result, None, false).unwrap().0["label"], "nominal");
    assert_eq!(pick_run(&result, Some(50), true).unwrap().0["label"], "real");
    let old = json!({ "batch": { "details": [[50, { "label": "nominal" }]] } });
    assert_eq!(pick_run(&old, None, true).unwrap().0["label"], "nominal");
    assert!(pick_run(&result, Some(5), true)
        .unwrap_err()
        .contains("percentiles: 50"));
    assert!(percentile_order(&json!({ "realOrder": true }))
        .unwrap()
        .contains("ordered by end wealth in today's"));
    assert!(percentile_order(&json!({ "realOrder": false }))
        .unwrap()
        .contains("need not ascend"));
    assert_eq!(percentile_order(&json!({ "verdict": "lasts" })), None);
}

/// #210/AK3: Only reading the file, the schema and the catalog bypass the dispatcher; every computation goes through it.
#[test]
fn issue_210_ak3_computations_only_through_dispatch() {
    let mut uses = BTreeMap::new();
    for src in [
        include_str!("../tools.rs"),
        include_str!("../session.rs"),
        include_str!("../mod.rs"),
        include_str!("../compute.rs"),
        include_str!("../edit.rs"),
    ] {
        let code: String = src
            .split("#[cfg(test)]")
            .next()
            .unwrap()
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for (i, _) in code.match_indices("engine::") {
            let call = code[i..].split(['(', ' ', ';', ')']).next().unwrap();
            *uses.entry(call.to_string()).or_insert(0) += 1;
        }
    }
    let allowed = [
        "engine::api::describe",
        "engine::api::read_plan",
        "engine::appdata::apply",
        "engine::describe::Section::ALL.iter",
        "engine::describe::Section::parse",
        "engine::dispatch::call",
        // #211: the experiment with the id of the computation (as api::evaluate), the estimate as in the app.
        "engine::experiment::evaluate_as",
        "engine::experiment::CONFIRM_SECONDS",
        "engine::scenarios::parse",
        "engine::scenarios::count_combinations",
        // #212: changing by field path (#207) and writing the file, no computations.
        "engine::api::set_fields",
        "engine::api::diff_plans",
        "engine::api::write_plan",
        "engine::model::Plan>",
        "engine::resolve::Resolver::new",
        "engine::schema_json",
        // #383: data folder of the app and messages, no computations.
        "engine::appdata::default_dir",
        "engine::message::Message|",
        "engine::msg!",
        // #333: hidden fields, their translation and the labels of the app, no computations.
        "engine::hidden::find",
        "engine::hidden::translate_spending_factor",
        "engine::labels::change_text",
        // #349: the settings of a variant in the words of the app, no computations.
        "engine::labels::variant_setting_text",
        // #445: the meaning of feasible from describe on the answer of evaluate, no computation.
        "engine::describe::FEASIBLE",
        // #449/AK5: the overview of describe from the names and purposes of the sections, no computation.
        "engine::describe::FORMAT",
        // #449/AK12: the form of a part of the experiment from the examples of describe, no computation.
        "engine::describe::examples",
    ];
    for u in uses.keys() {
        assert!(allowed.contains(&u.as_str()), "{u} bypasses engine::dispatch::call");
    }
}

/// #209/#210: The result in words for the five verdicts, with the numbers of the digest in Swiss format.
#[test]
fn issue_210_ak3_verdict_in_words() {
    let lasts = json!({ "verdict": "lasts", "next": "scenarios", "endWealth": [{ "percent": 50, "nominal": 1234567.4, "real": 800000.0 }] });
    assert_eq!(
            verdict_text(&lasts, "CHF"),
            "The wealth lasts until the end of the plan and then amounts to CHF 1'234'567 nominal (CHF 800'000 in today's \
             purchasing power). Next step: variations show how strongly the result depends on spending, stock share or lump sum."
        );
    let dep = json!({ "verdict": "depleted", "depleted": "2041-06", "next": "optimize" });
    assert!(verdict_text(&dep, "CHF").starts_with("The wealth is depleted in 06.2041. Next step: the optimization"));
    let low = json!({ "verdict": "low", "successRate": 0.7234, "depleted": "2039-01", "next": "optimize" });
    assert!(verdict_text(&low, "CHF").starts_with(
            "In 72.3 % of the runs (low) the wealth lasts until the end of the plan. Earliest depletion in any run: the money is \
             depleted in 01.2039."
        ));
    let high = json!({ "verdict": "high", "successRate": 0.99, "depleted": null });
    assert_eq!(
        verdict_text(&high, "CHF"),
        "In 99.0 % of the runs (high) the wealth lasts until the end of the plan."
    );
}

/// #446/AK1: The verdict names the earliest depletion over all runs as such, not as the worst run: in the MCP server
/// and in the app, whose texts in de, en, fr and it begin with their term for «Früheste Erschöpfung».
#[test]
fn issue_446_ak1_verdict_names_earliest_depletion_in_any_run() {
    let low = json!({ "verdict": "medium", "successRate": 0.9, "depleted": "2039-01", "next": "optimize" });
    let text = verdict_text(&low, "CHF");
    assert!(!text.contains("In the worst run"), "{text}");
    assert!(
        text.contains("Earliest depletion in any run: the money is depleted in 01.2039."),
        "{text}"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/ui/i18n");
    let key = |lang: &str, k: &str| -> String {
        let t: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{lang}.json"))).unwrap()).unwrap();
        t[k].as_str().unwrap().to_string()
    };
    assert!(!key("en", "verdict.worstDepleted").contains("worst run"));
    assert!(key("en", "verdict.worstDepleted").starts_with("Earliest depletion in any run:"));
    for lang in ["de", "en", "fr", "it"] {
        let (verdict, term) = (key(lang, "verdict.worstDepleted"), key(lang, "scen.earliestDepletion"));
        assert!(verdict.starts_with(&term), "{lang}: {verdict}");
        assert!(verdict.contains("{ageStr}"), "{lang}: {verdict}");
    }
}

/// #432/AK1, AK5: every input `plan_open new` asks for names the unit of its field as `describe` lists it: per month
/// for `CHF/month`, per year for `CHF/year`, neither for any other unit or a field without a unit.
#[test]
fn issue_432_ak1_ak5_missing_inputs_name_the_unit_of_describe() {
    let unit = |path: &str| {
        let parts: Vec<&str> = path.split('.').collect();
        engine::describe::UNITS.iter().find_map(|(p, u, _)| {
            let pp: Vec<&str> = p.split('.').collect();
            (pp.len() == parts.len()
                && pp
                    .iter()
                    .zip(&parts)
                    .all(|(a, b)| a == b || (*a == "*" && b.parse::<usize>().is_ok())))
            .then_some(*u)
        })
    };
    let mut monthly = 0;
    for (path, ask) in NEEDED {
        let (month, year) = (ask.contains("per month"), ask.contains("per year"));
        match unit(path) {
            Some("CHF/month") => {
                monthly += 1;
                assert!(month && !year, "{path}: {ask}");
            }
            Some("CHF/year") => assert!(year && !month, "{path}: {ask}"),
            _ => assert!(!month && !year, "{path}: {ask}"),
        }
    }
    // income, living costs, savings credits of the pension fund and the AHV pension
    assert_eq!(monthly, 4);
}

/// #438/AK2, AK3: The variations of the example plan (one run per combination) come as a short form below 20'000
/// characters, each with one end wealth; with variation one combination in full; an unknown one names the valid ones.
// slow: computes the example plan as the app does
#[test]
fn issue_438_ak2_ak3_variations_of_the_example() {
    let mut s = session();
    let (id, run) = computed(&mut s);
    let n = run["scenarios"]["results"].as_array().unwrap().len();
    assert!(n > 1, "the example plan has variations");
    let all = ok(call(
        &mut s,
        "result_get",
        &json!({ "result": id, "view": "variations" }),
    ));
    let size = crate::mcp::fit::chars(&all);
    assert!(size < 20_000, "{size} characters");
    let list = all["variations"].as_array().unwrap();
    assert_eq!(list.len(), n);
    assert!(list
        .iter()
        .all(|v| v["runs"] == 1 && v["endWealth"].is_number() && v.get("p5").is_none()));
    let one = ok(call(
        &mut s,
        "result_get",
        &json!({ "result": id, "view": "variations", "variation": list[1]["name"] }),
    ));
    assert_eq!(one["variation"]["variation"], 2);
    assert!(one["variation"]["run"].is_object() && one["variation"].get("percentiles").is_none());
    let e = err(call(
        &mut s,
        "result_get",
        &json!({ "result": id, "view": "variations", "variation": n + 1 }),
    ));
    assert!(e.contains(list[0]["name"].as_str().unwrap()), "{e}");
}

/// #438/AK4: The description of result_get, its argument and describe name the argument variation.
#[test]
fn issue_438_ak4_description_and_describe_name_variation() {
    let get = result_tools().into_iter().find(|t| t["name"] == "result_get").unwrap();
    assert!(get["description"]
        .as_str()
        .unwrap()
        .contains("variation picks one combination"));
    assert!(get["inputSchema"]["properties"]["variation"]["description"]
        .as_str()
        .unwrap()
        .contains("number (from 1) or name"));
    let mut s = session();
    let d = ok(call(&mut s, "describe", &json!({ "section": "limits" })));
    let limits = d["limits"].as_array().unwrap();
    assert!(limits
        .iter()
        .any(|n| n.as_str().unwrap().contains("variation (number or name): one in full")));
}
