use super::*;
use crate::mcp::session::Session;
use crate::mcp::{compute, tool_result, tools};

/// The example plan, open as p1.
pub(crate) fn session() -> Session {
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/data");
    let mut s = Session::new(
        crate::AppData {
            library: Some(lib),
            settings: Map::new(),
        },
        false,
    );
    tools::call(&mut s, "plan_open", &json!({ "example": true }))
        .unwrap()
        .unwrap();
    s
}

/// Answer text of a tool as the server sends it; computing tools in this thread.
pub(crate) fn answer(s: &mut Session, name: &str, args: Value) -> String {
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

/// The JSON at the start of an answer text (the disclaimer follows it).
pub(crate) fn first_json(text: &str) -> Value {
    serde_json::Deserializer::from_str(text)
        .into_iter::<Value>()
        .next()
        .expect("JSON")
        .expect("valid JSON")
}

/// #449/AK1: column names once, values as lists in the same order, flows.* flat with a dot, a missing value null.
#[test]
fn issue_449_ak1_rows_in_columns() {
    let rows = [
        json!({ "total": 1_200_000, "year": 2030, "flows": { "ahv": 0 } }),
        json!({ "total": 1_190_000, "year": 2031, "flows": { "ahv": 29_400, "pk": 100 } }),
    ];
    let t = columns(&rows);
    assert_eq!(t["columns"], json!(["year", "flows.ahv", "total", "flows.pk"]));
    assert_eq!(
        t["rows"],
        json!([[2030, 0, 1_200_000, null], [2031, 29_400, 1_190_000, 100]])
    );
}

/// #449/AK1, #449/AK2: result_get yearly of the example plan in columns; every field and value of the rows as the
/// engine computes them (before the rounding of the answer) is in its column.
// slow: computes the example plan
#[test]
fn issue_449_ak1_ak2_yearly_columns_hold_every_value() {
    let mut s = session();
    let plan = s.with_settings(&s.plans[0].plan);
    let run = s.call("run_simulation", &json!({ "plan": plan }), None).unwrap();
    let id = s.add_result("p1", "simulation_run", run.clone());
    let y = tools::call(&mut s, "result_get", &json!({ "result": id, "view": "yearly" }))
        .unwrap()
        .unwrap()
        .data;
    let lib = s.data.library().unwrap().to_path_buf();
    let single = if run["single"].is_null() {
        run["batch"]["details"][3][1].clone()
    } else {
        run["single"].clone()
    };
    let app = engine::dispatch::call("yearly", &json!({ "run": single }), &lib, std::path::Path::new("/")).unwrap();
    let before = app["nominal"].as_array().unwrap();
    let names: Vec<&str> = y["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(names[0], "year");
    assert!(names.contains(&"flows.ahv"), "{names:?}");
    let rows = y["rows"].as_array().unwrap();
    assert_eq!(rows.len(), before.len());
    for (row, old) in rows.iter().zip(before) {
        let row = row.as_array().unwrap();
        assert_eq!(row.len(), names.len());
        let mut fields = Vec::new();
        flatten("", old, &mut fields);
        for (k, v) in fields {
            let at = names.iter().position(|n| *n == k).unwrap_or_else(|| panic!("{k}"));
            assert_eq!(row[at], v, "{k}");
        }
    }
}
