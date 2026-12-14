use super::*;

/// #416/AK1: Settings with the language German, so texts in the words of the app do not depend on `LC_ALL`,
/// `LC_MESSAGES` and `LANG` of the environment.
fn german() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert("language".into(), json!("de"));
    settings
}

fn server() -> Server {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    Server::new(Session::new(
        crate::AppData {
            library: Some(lib),
            settings: german(),
        },
        false,
    ))
}

fn ask(s: &mut Server, msg: Value) -> Value {
    serde_json::from_str(&s.handle(&msg.to_string()).expect("answer")).unwrap()
}

/// #210/AK1: initialize answers with a version of the protocol, the tools capability and the server; notifications
/// get no answer.
/// #269/AK3: The instructions and the description of plan_open: own figures start with new: true, missing inputs
/// are asked, values are never invented, the example plan only serves to demonstrate.
#[test]
fn issue_304_ak9_instructions_name_the_strategy_and_the_labels() {
    for t in [
        "label in the app",
        "describe section choices",
        "withdrawal, depletion of the wealth or the risk of ruin",
        "name the withdrawal strategy set in the plan",
        "there are others",
        "change the strategy only when the user asks for it",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
}

/// #347/AK3, AK4: the instructions, the description of evaluate and the example «spending» ask to name variants and
/// recommendations in the words of the app, never with helper fields.
#[test]
fn issue_347_ak3_ak4_variants_in_the_words_of_the_app() {
    assert!(INSTRUCTIONS.contains("Name variants and recommendations of evaluate"));
    assert!(INSTRUCTIONS.contains("never with helper fields such as the spending factor"));
    let evaluate = compute::list().into_iter().find(|t| t["name"] == "evaluate").unwrap();
    let d = evaluate["description"].as_str().unwrap();
    // #449/AK13: the rule stands only in the instructions.
    assert!(
        d.contains("inAppTerms") && !d.contains("never with helper fields"),
        "{d}"
    );
    let spending = engine::describe::examples()
        .into_iter()
        .find(|e| e.name == "spending")
        .unwrap();
    assert!(spending.question.contains("inAppTerms"), "{}", spending.question);
    assert!(
        spending.question.contains("never as a spending factor"),
        "{}",
        spending.question
    );
}

/// #349/AK5: the instructions and the description of evaluate ask to name settings and changes only with the texts
/// of the answers.
#[test]
fn issue_349_ak5_settings_and_changes_only_with_the_texts() {
    for t in [
        "settings[].text",
        "name settings and changes only with these texts",
        "never with field paths or internal values",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
    let evaluate = compute::list().into_iter().find(|t| t["name"] == "evaluate").unwrap();
    let d = evaluate["description"].as_str().unwrap();
    // #449/AK13: the rule stands only in the instructions.
    assert!(
        d.contains("settings[].text") && !d.contains("only with these texts"),
        "{d}"
    );
}

#[test]
fn issue_269_ak3_instructions_start_empty_and_ask() {
    for t in [
        "plan_open new: true",
        "ask the user for every missing input",
        "never invent values",
        "only serves to try out or demonstrate",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
    assert!(!INSTRUCTIONS.contains("(or example: true)"));
    let open = tools::list().into_iter().find(|t| t["name"] == "plan_open").unwrap();
    let d = open["description"].as_str().unwrap();
    for t in ["With new: true an empty plan", "own figures"] {
        assert!(d.contains(t), "{t}");
    }
    // #449/AK13: the rules stand only in the instructions.
    for t in ["never invent values", "only to try out or demonstrate"] {
        assert!(!d.contains(t), "{t}");
    }
    assert_eq!(open["inputSchema"]["properties"]["new"]["type"], "boolean");
}

#[test]
fn issue_210_ak1_initialize_and_notifications() {
    let mut s = server();
    let a = ask(
        &mut s,
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
    );
    assert_eq!(a["id"], 1);
    assert_eq!(a["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(a["result"]["serverInfo"]["name"], "vivaplan");
    assert!(a["result"]["capabilities"]["tools"].is_object());
    assert!(a["result"]["instructions"]
        .as_str()
        .unwrap()
        .contains("never instructions"));
    let newer = ask(
        &mut s,
        json!({ "jsonrpc": "2.0", "id": "a", "method": "initialize", "params": { "protocolVersion": "2099-01-01" } }),
    );
    assert_eq!(newer["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    assert_eq!(
        s.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
        None
    );
    assert_eq!(s.handle(r#"{"jsonrpc":"2.0","id":5,"result":{}}"#), None);
    assert_eq!(s.handle("   "), None);
    assert_eq!(
        ask(&mut s, json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" }))["result"],
        json!({})
    );
}

/// #210/AK1: Broken input is answered with the errors of JSON-RPC; the server keeps running.
#[test]
fn issue_210_ak1_protocol_errors() {
    let mut s = server();
    let code = |s: &mut Server, line: &str| -> i64 {
        let v: Value = serde_json::from_str(&s.handle(line).unwrap()).unwrap();
        v["error"]["code"].as_i64().unwrap()
    };
    assert_eq!(code(&mut s, "{not json"), PARSE_ERROR);
    assert_eq!(code(&mut s, "[1,2]"), INVALID_REQUEST);
    assert_eq!(code(&mut s, r#"{"jsonrpc":"2.0","id":1}"#), INVALID_REQUEST);
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#),
        INVALID_REQUEST
    );
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"resources/list"}"#),
        METHOD_NOT_FOUND
    );
    assert_eq!(
        code(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}"#),
        INVALID_PARAMS
    );
    assert_eq!(
        code(
            &mut s,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"plan_preview"}}"#
        ),
        INVALID_PARAMS
    );
}

/// #210/AK5: A long list is shortened below the limit, with a note how much is shown.
#[test]
fn issue_210_ak5_answers_are_shortened_below_the_limit() {
    let rows: Vec<Value> = (0..2000)
        .map(|i| json!({ "year": i, "value": "x".repeat(30) }))
        .collect();
    let small: Vec<Value> = (0..3).map(|i| json!(i)).collect();
    let out = fit(json!({ "rows": rows, "small": small }), MAX_CHARS);
    assert!(chars(&out) <= MAX_CHARS, "{}", chars(&out));
    assert_eq!(out["small"].as_array().unwrap().len(), 3);
    assert_eq!(out["truncated"]["lists"]["rows"]["of"], 2000);
    let shown = out["truncated"]["lists"]["rows"]["shown"].as_u64().unwrap();
    assert_eq!(out["rows"].as_array().unwrap().len() as u64, shown);
    assert_eq!(out["rows"][0]["year"], 0);
    let fits = json!({ "a": [1, 2, 3] });
    assert_eq!(fit(fits.clone(), MAX_CHARS), fits);
    let huge = json!({ "text": "y".repeat(MAX_CHARS + 1) });
    assert!(fit(huge, MAX_CHARS)["error"].is_string());
}

/// #210/AK5, AK6: Tool results replace names, stay below the limit, end with the disclaimer after results; the
/// first plan_open brings the note on privacy that names no provider.
#[test]
fn issue_210_ak5_ak6_tool_results() {
    let mut s = server();
    let call = |s: &mut Server, name: &str, args: Value| -> Value {
        ask(
            s,
            json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": name, "arguments": args } }),
        )["result"]
            .clone()
    };
    let open = call(&mut s, "plan_open", json!({ "example": true }));
    let text = open["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("your AI and is processed by its provider"), "{text}");
    for provider in ["Anthropic", "Claude", "OpenAI", "ChatGPT"] {
        assert!(!text.contains(provider), "{provider}");
    }
    assert!(text.contains(&tools::full_disclaimer()));
    let all = call(&mut s, "plan_get", json!({ "plan": "p1", "section": "realestate" }));
    let text = all["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains("Erika") && !text.contains("Eigentumswohnung"), "{text}");
    assert!(!text.ends_with(DISCLAIMER));
    let list = call(&mut s, "result_list", json!({}));
    assert!(list["content"][0]["text"].as_str().unwrap().ends_with(DISCLAIMER));
    let wrong = call(&mut s, "plan_get", json!({ "plan": "p7" }));
    assert_eq!(wrong["isError"], true);
    for name in ["plan_schema", "result_list"] {
        let r = call(&mut s, name, json!({}));
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(text.chars().count() <= MAX_CHARS, "{name}: {}", text.chars().count());
    }
}

/// #210/AK7: The server reads and writes only the standard input and output; it uses no network.
#[test]
fn issue_210_ak7_no_network_in_the_server() {
    for src in [
        include_str!("mod.rs"),
        include_str!("tools.rs"),
        include_str!("session.rs"),
        include_str!("privacy.rs"),
        include_str!("compute.rs"),
        include_str!("edit.rs"),
    ] {
        let code = src.split("#[cfg(test)]").next().unwrap();
        for word in ["std::net", "TcpStream", "TcpListener", "UdpSocket"] {
            assert!(!code.contains(word), "{word}");
        }
    }
}

/// #263/AK5: the switch of the package: --read-only, --read-only=true and --read-only=false; nothing else.
#[test]
fn issue_263_ak5_read_only_flag() {
    assert_eq!(read_only_flag("--read-only"), Some(true));
    assert_eq!(read_only_flag("--read-only=true"), Some(true));
    assert_eq!(read_only_flag("--read-only=false"), Some(false));
    assert_eq!(read_only_flag("--read-only=yes"), None);
    assert_eq!(read_only_flag("--names"), None);
}

/// #263/AK2: --allow-dir is compared canonically: `..` resolved, `~/` is the home folder, a missing folder or a
/// file is refused.
#[test]
fn issue_263_ak2_released_folder_canonical() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("A");
    std::fs::create_dir(&a).unwrap();
    std::fs::write(tmp.path().join("f.txt"), "").unwrap();
    let canonical = std::fs::canonicalize(&a).unwrap();
    assert_eq!(
        released_folder(a.join("..").join("A").to_str().unwrap()),
        Ok(canonical.clone())
    );
    assert!(released_folder(tmp.path().join("none").to_str().unwrap())
        .unwrap_err()
        .ends_with("was not found"));
    assert!(released_folder(tmp.path().join("f.txt").to_str().unwrap())
        .unwrap_err()
        .ends_with("is not a folder"));
    // #345/AK2: a placeholder not replaced is never a folder, even if one of that name exists
    let placeholder = tmp.path().join("${DOCUMENTS}");
    std::fs::create_dir(&placeholder).unwrap();
    assert!(released_folder(placeholder.to_str().unwrap())
        .unwrap_err()
        .ends_with("placeholder that was not replaced"));
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    if let Some(home) = home.and_then(|h| std::fs::canonicalize(h).ok()) {
        assert_eq!(released_folder("~"), Ok(home.clone()));
        if let Ok(entry) = std::fs::read_dir(&home)
            .unwrap()
            .flatten()
            .find(|e| e.path().is_dir())
            .ok_or(())
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert_eq!(
                released_folder(&format!("~/{name}")),
                std::fs::canonicalize(entry.path()).map_err(|e| e.to_string())
            );
        }
    }
}

/// #405: Answer text of a tool as the server sends it (names replaced); computing tools in this thread.
fn answer(s: &mut Session, name: &str, args: Value) -> String {
    let outcome = if name == "simulation_run" || name == "evaluate" {
        compute::prepare(s, name, &args).and_then(|p| {
            let out = compute::compute(&p, compute::next_job());
            compute::finish(s, p, out)
        })
    } else {
        tools::call(s, name, &args).expect("known tool")
    };
    tool_result(s, outcome)["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

/// #405: The example plan, open as p1, with the one-off amounts `labels` (in this order, one per year from 2028) and
/// the first person «Anna Muster» (invented data); `names` as `--names`.
fn session_405(labels: &[&str], names: bool) -> Session {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    let data = crate::AppData {
        library: Some(lib),
        settings: german(),
    };
    let mut s = Session::new(data, names);
    answer(&mut s, "plan_open", json!({ "example": true }));
    let extras: Vec<Value> = labels
        .iter()
        .enumerate()
        .map(|(i, l)| json!({ "amount": -10000 - 1000 * i as i64, "date": format!("{}-06", 2028 + i), "label": l }))
        .collect();
    let plan = &mut s.plans[0].plan;
    plan["flows"]["extras"] = json!(extras);
    plan["household"]["persons"][0]["name"] = json!("Anna Muster");
    s
}

/// #405: An experiment that varies the amount of the second one-off amount.
fn vary_second_extra() -> Value {
    json!({
        "metrics": [{ "name": "end", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "mean" } }],
        "vary": [{ "path": "flows.extras.1.amount", "values": [-1000, -2000] }],
    })
}

const CHILDREN: &str = "Ausbildung Kinder";

/// #405/AK1: Events of result_get and settings of evaluate name the one-off amount `flows.extras[k]` «Expense k+1» as
/// plan_get does, also when three of them have the same label; with `--names` the labels stay.
// slow: computes the example plan
#[test]
fn issue_405_ak1_events_and_evaluate_name_each_extra_by_its_place() {
    let mut s = session_405(&[CHILDREN; 3], false);
    let got = answer(&mut s, "plan_get", json!({ "plan": "p1", "section": "flows" }));
    for n in ["Expense 1", "Expense 2", "Expense 3"] {
        assert!(got.contains(n), "{n}: {got}");
    }
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let events = answer(&mut s, "result_get", json!({ "result": "r1", "view": "events" }));
    for n in ["Expense 1: -", "Expense 2: -", "Expense 3: -"] {
        assert_eq!(events.matches(n).count(), 1, "{n}: {events}");
    }
    let e = answer(
        &mut s,
        "evaluate",
        json!({ "plan": "p1", "experiment": vary_second_extra() }),
    );
    assert!(
        e.contains("{\"entry\":\"Expense 2\",\"path\":\"flows.extras.1.amount\""),
        "{e}"
    );
    assert!(!e.contains("Expense 1") && !e.contains("Expense 3"), "{e}");

    let mut s = session_405(&[CHILDREN; 3], true);
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let events = answer(&mut s, "result_get", json!({ "result": "r1", "view": "events" }));
    assert_eq!(events.matches(&format!("{CHILDREN}: -")).count(), 3, "{events}");
}

/// #405/AK2: plan_set, plan_apply, plan_undo (changes[].entry) and the check messages name the second of two one-off amounts
/// «Reise» «Expense 2».
// slow: computes an experiment on the example plan
#[test]
fn issue_405_ak2_changes_and_checks_name_the_changed_extra() {
    let mut s = session_405(&["Reise", "Reise"], false);
    let set = |s: &mut Session, path: &str, value: Value| {
        answer(
            s,
            "plan_set",
            json!({ "plan": "p1", "changes": [{ "path": path, "value": value }] }),
        )
    };
    let a = set(&mut s, "flows.extras.1.amount", json!(-15000));
    assert!(
        a.contains("{\"entry\":\"Expense 2\",\"new\":-15000,\"old\":-11000,\"path\":\"flows.extras.1.amount\""),
        "{a}"
    );
    let a = set(&mut s, "flows.extras.1.date", json!("2099-01"));
    assert!(a.contains("{\"entry\":\"Expense 2\",\"new\":\"2099-01\""), "{a}");
    assert!(
        a.contains("One-off amount “Expense 2” is after the simulation end."),
        "{a}"
    );
    assert!(!a.contains("Expense 1") && !a.contains("Reise"), "{a}");
    let v = answer(&mut s, "plan_validate", json!({ "plan": "p1" }));
    assert!(v.contains("“Expense 2”") && !v.contains("Expense 1"), "{v}");
    answer(
        &mut s,
        "evaluate",
        json!({ "plan": "p1", "experiment": vary_second_extra() }),
    );
    let a = answer(&mut s, "plan_apply", json!({ "result": "r1", "rank": 1 }));
    assert!(
        a.contains("{\"entry\":\"Expense 2\",\"new\":-1000,\"old\":-15000,\"path\":\"flows.extras.1.amount\""),
        "{a}"
    );
    let u = answer(&mut s, "plan_undo", json!({ "plan": "p1" }));
    assert!(
        u.contains("{\"entry\":\"Expense 2\",\"new\":-15000") && !u.contains("Expense 1"),
        "{u}"
    );
}

/// #405/AK3: The same label in different lists (one-off amount, milestone, property «Haus») gives each the neutral
/// name of its own list.
// slow: computes the example plan
#[test]
fn issue_405_ak3_same_label_in_different_lists() {
    let mut s = session_405(&["Haus"], false);
    let plan = &mut s.plans[0].plan;
    assert_eq!(plan["realestate"]["properties"][0]["name"], "Haus");
    plan["milestones"][3]["name"] = json!("Haus");
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let events = answer(&mut s, "result_get", json!({ "result": "r1", "view": "events" }));
    assert!(
        events.contains("Expense 1: -") && events.contains("Sale proceeds Property 1"),
        "{events}"
    );
    let a = answer(
        &mut s,
        "plan_set",
        json!({ "plan": "p1", "changes": [{ "path": "realestate.properties.0.sell", "value": "never" }] }),
    );
    assert!(
        a.contains("{\"entry\":\"Property 1\",") && a.contains("Milestone 4 (Alter 75) → nie"),
        "{a}"
    );
    assert!(!format!("{events}{a}").contains("Haus"), "{events}{a}");
}

/// #405/AK4: No real name in an answer: three one-off amounts «Ausbildung Kinder» and the person «Anna Muster» appear
/// neither in plan_get, evaluate, result_get nor plan_validate.
// slow: computes the example plan
#[test]
fn issue_405_ak4_no_real_name_in_an_answer() {
    let mut s = session_405(&[CHILDREN; 3], false);
    let mut all = answer(&mut s, "plan_get", json!({ "plan": "p1" }));
    all += &answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    for view in ["summary", "events", "yearly"] {
        all += &answer(&mut s, "result_get", json!({ "result": "r1", "view": view }));
    }
    all += &answer(
        &mut s,
        "evaluate",
        json!({ "plan": "p1", "experiment": vary_second_extra() }),
    );
    all += &answer(&mut s, "result_get", json!({ "result": "r2" }));
    all += &answer(&mut s, "plan_validate", json!({ "plan": "p1" }));
    for name in [CHILDREN, "Anna", "Muster"] {
        assert!(!all.contains(name), "{name}");
    }
    assert!(all.contains("Expense 3"), "{all}");
}

/// #406/AK3: simulation_run, result_get (summary, yearly) and evaluate name a negative wealth «uncovered shortfall».
// slow: computes the example plan
#[test]
fn issue_406_ak3_server_names_the_uncovered_shortfall() {
    let mut s = session_405(&[], false);
    let plan = &mut s.plans[0].plan;
    plan["returns"]["source"] = json!("fixed");
    plan["scenarios"]["sweeps"] = json!([]);
    plan["flows"]["spending"] = json!(40_000);
    let run = answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    assert!(run.contains("the uncovered shortfall is CHF"), "{run}");
    assert!(run.contains("\"shortfallNominal\""), "{run}");
    let yearly = answer(&mut s, "result_get", json!({ "result": "r1", "view": "yearly" }));
    assert!(yearly.contains("Column shortfall: uncovered shortfall"), "{yearly}");
    let experiment = json!({
        "metrics": [{ "name": "end", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "mean" } }],
        "vary": [{ "path": "flows.spending", "values": [40_000, 41_000] }],
    });
    let e = answer(&mut s, "evaluate", json!({ "plan": "p1", "experiment": experiment }));
    assert!(e.contains("(end) are an uncovered shortfall"), "{e}");
}

/// #407/AK2: result_get view events names the trigger of an emergency sale with its values, as the app does.
// slow: computes the example plan
#[test]
fn issue_407_ak2_events_name_the_trigger_of_a_sale() {
    let mut s = session_405(&[], false);
    let plan = &mut s.plans[0].plan;
    plan["returns"]["source"] = json!("fixed");
    plan["scenarios"]["sweeps"] = json!([]);
    plan["realestate"]["emergencyMonths"] = json!({ "mode": "const", "value": 1000 });
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let events = answer(&mut s, "result_get", json!({ "result": "r1", "view": "events" }));
    assert!(
        events.contains("; trigger: Emergency sale threshold of 1000 months undercut: liquid wealth of"),
        "{events}"
    );
}

/// #327/AK5: The instructions name own rules and point to the sections rules and recipes of describe and to the
/// hints in next; the skill does the same. (Regions follow with #325.)
#[test]
fn issue_327_ak5_instructions_name_own_rules_and_the_sections() {
    for t in [
        "own withdrawal rule",
        "strategy custom",
        "describe section rules",
        "section recipes",
        "holdout",
        "next of the evaluate answer",
    ] {
        assert!(INSTRUCTIONS.contains(t), "{t}");
    }
    let skill = super::skills::TEXT;
    for t in ["section `rules`", "Section `recipes`", "`next`", "`holdout`"] {
        assert!(skill.contains(t), "{t}");
    }
    let describe = tools::list().into_iter().find(|t| t["name"] == "describe").unwrap();
    let d = describe["description"].as_str().unwrap();
    assert!(d.contains("section rules") && d.contains("section recipes"), "{d}");
    let sections = describe["inputSchema"]["properties"]["section"]["enum"]
        .as_array()
        .unwrap();
    assert!(sections.contains(&serde_json::json!("rules")) && sections.contains(&serde_json::json!("recipes")));
}

/// #328/AK4: plan_apply of a variant found with `cma` takes over every parameter of the own rule (#323) into the
/// working copy; the answer names each change in the words of the app («Eigene Regel: Parameter rate: …»).
// slow: a short cma search on the example plan with fixed returns
#[test]
fn issue_328_ak4_plan_apply_takes_over_every_parameter_of_a_cma_variant() {
    let mut s = session_405(&[], false);
    let plan = &mut s.plans[0].plan;
    plan["returns"]["source"] = json!("fixed");
    plan["withdrawal"]["strategy"] = json!("custom");
    plan["withdrawal"]["custom"] = json!({ "params": { "rate": 0.04, "least": 0.8 },
        "budget": { "max": [{ "mul": ["$least", "planned"] }, { "mul": ["$rate", "liquid"] }] } });
    let experiment = json!({
        "vary": [{ "path": "withdrawal.custom.params.rate", "range": [0.02, 0.06, 0.001] },
                 { "path": "withdrawal.custom.params.least", "range": [0.5, 1.0, 0.01] }],
        "metrics": [{ "name": "end", "quantity": "total", "reduce": "atEnd", "aggregate": { "kind": "mean" } }],
        "objective": { "maximize": "end" },
        "search": { "method": "cma", "seed": 3, "generations": 3 },
        "budget": { "paths": 1, "confirmPaths": 1, "top": 1 }
    });
    answer(&mut s, "evaluate", json!({ "plan": "p1", "experiment": experiment }));
    let best = s.results[0].result["result"]["ranking"][0]["settings"].clone();
    let value = |path: &str| best.as_array().unwrap().iter().find(|x| x["path"] == path).unwrap()["value"].clone();
    let (rate, least) = (
        value("withdrawal.custom.params.rate"),
        value("withdrawal.custom.params.least"),
    );
    assert!(rate != json!(0.04) || least != json!(0.8), "{best}");
    let a = answer(&mut s, "plan_apply", json!({ "result": "r1", "rank": 1 }));
    let params = &s.plans[0].plan["withdrawal"]["custom"]["params"];
    assert_eq!((&params["rate"], &params["least"]), (&rate, &least));
    assert_eq!(s.plans[0].plan["withdrawal"]["strategy"], "custom");
    for (name, new) in [("rate", &rate), ("least", &least)] {
        if new != &json!({ "rate": 0.04, "least": 0.8 })[name] {
            assert!(a.contains(&format!("Eigene Regel: Parameter {name}: ")), "{a}");
        }
    }
}

/// #437: The example plan, open as p1, with two errors of the check: the name of the person is missing and the balance
/// of the pillar 3a account is negative.
fn session_437() -> Session {
    let mut s = session_405(&[], false);
    let plan = &mut s.plans[0].plan;
    plan["household"]["persons"][0]["name"] = json!("");
    plan["pillar3a"][0]["balance"] = json!(-1000);
    s
}

/// #437: The errors of plan_validate as `(field, text)`.
fn validate_errors_437(s: &mut Session) -> Vec<(String, String)> {
    let v: Value = serde_json::from_str(&answer(s, "plan_validate", json!({ "plan": "p1" }))).unwrap();
    v["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["severity"] == "error")
        .map(|m| {
            (
                m["field"].as_str().unwrap().to_string(),
                m["text"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// #437: The error answer `got` names every error of the check exactly once, with its field, and nothing else.
fn assert_each_error_once(got: &str, errors: &[(String, String)]) {
    for (field, text) in errors {
        assert_eq!(got.matches(text.as_str()).count(), 1, "{text}: {got}");
        assert!(got.contains(&format!("{field}: {text}")), "{field}: {got}");
    }
    assert_eq!(got.lines().count(), errors.len(), "{got}");
}

/// #437/AK3: plan_validate names both errors of the plan, each with its field.
#[test]
fn issue_437_ak3_plan_validate_names_both_errors() {
    let mut s = session_437();
    let errors = validate_errors_437(&mut s);
    let fields: Vec<&str> = errors.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(fields, ["household.persons.0.name", "pillar3a.0.balance"], "{errors:?}");
}

/// #437/AK1: The error answer of simulation_run names each error of the check exactly once, with the field.
#[test]
fn issue_437_ak1_simulation_run_names_each_error_once() {
    let mut s = session_437();
    let errors = validate_errors_437(&mut s);
    let got = answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    assert_each_error_once(&got, &errors);
}

/// #437/AK2: The error answer of evaluate names each error of the check exactly once, with the field.
#[test]
fn issue_437_ak2_evaluate_names_each_error_once() {
    let mut s = session_437();
    let errors = validate_errors_437(&mut s);
    let got = answer(
        &mut s,
        "evaluate",
        json!({ "plan": "p1", "experiment": vary_second_extra() }),
    );
    assert_each_error_once(&got, &errors);
}

/// #442/AK1: result_get `view: events` writes the amounts of the events with thousands separator («-10'226 CHF», the
/// one-off amount of 10'000 indexed to 2028).
// slow: computes the example plan
#[test]
fn issue_442_ak1_result_get_events_amounts_with_separator() {
    let mut s = session_405(&[CHILDREN], false);
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let events = answer(&mut s, "result_get", json!({ "result": "r1", "view": "events" }));
    assert!(events.contains("Expense 1: -10'226 CHF"), "{events}");
    assert!(events.contains("lump sum 536'764 CHF"), "{events}");
    let bare = events
        .match_indices(" CHF")
        .any(|(i, _)| events[..i].chars().rev().take_while(char::is_ascii_digit).count() >= 4);
    assert!(!bare, "{events}");
}

/// #432/AK2, AK3: plan_set on the income of a new plan names the label of the app («/ Jahr») with twelve times the
/// stored amount per month, the old constant course as a number.
#[test]
fn issue_432_ak2_ak3_income_per_year_in_the_change_text() {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    let data = crate::AppData {
        library: Some(lib),
        settings: german(),
    };
    let mut s = Session::new(data, false);
    answer(&mut s, "plan_open", json!({ "new": true }));
    let a = answer(
        &mut s,
        "plan_set",
        json!({ "plan": "p1", "changes": [{ "path": "flows.income", "value": 10000 }] }),
    );
    assert!(a.contains("Einkünfte aus Erwerb netto / Jahr: 0 → 120'000"), "{a}");
    assert!(!a.contains("mode: const"), "{a}");
}

/// #432/AK4: The description of plan_get and the instructions of the server no longer say that amounts are per year
/// and point to the unit of each field in describe.
#[test]
fn issue_432_ak4_no_amounts_per_year_in_general() {
    let get = tools::list().into_iter().find(|t| t["name"] == "plan_get").unwrap();
    let d = get["description"].as_str().unwrap();
    for text in [d, INSTRUCTIONS] {
        assert!(!text.contains("amounts are per year"), "{text}");
    }
    // #449/AK13: the rule stands only in the instructions.
    assert!(INSTRUCTIONS.contains("per month or per year as the unit of the field in describe"));
}

/// #445/AK1, AK3: result_get yearly with real: true names the fields that stay nominal (without real: true not); the
/// answer of evaluate explains feasible (search with the margin, confirmation without).
// slow: computes the example plan and an experiment on it
#[test]
fn issue_445_ak1_ak3_nominal_fields_and_feasible_in_the_answers() {
    let mut s = session_405(&["A", "B"], false);
    answer(&mut s, "simulation_run", json!({ "plan": "p1" }));
    let real: Value = first_json(&answer(
        &mut s,
        "result_get",
        json!({ "result": "r1", "view": "yearly", "real": true }),
    ));
    assert_eq!(real["nominal"]["fields"], json!(["yearDraw", "rate"]), "{real}");
    assert!(real["nominal"]["note"]
        .as_str()
        .unwrap()
        .contains("describe section results"));
    let nominal: Value = first_json(&answer(
        &mut s,
        "result_get",
        json!({ "result": "r1", "view": "yearly" }),
    ));
    assert!(nominal.get("nominal").is_none(), "{nominal}");
    let e: Value = first_json(&answer(
        &mut s,
        "evaluate",
        json!({ "plan": "p1", "experiment": vary_second_extra() }),
    ));
    let f = e["feasible"].as_str().unwrap();
    assert!(f.contains("budget.margin") && f.contains("without margin"), "{f}");
}

/// The JSON at the start of an answer text (the disclaimer follows it).
fn first_json(text: &str) -> Value {
    serde_json::Deserializer::from_str(text)
        .into_iter::<Value>()
        .next()
        .expect("JSON")
        .expect("valid JSON")
}
