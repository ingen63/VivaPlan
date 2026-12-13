use super::*;

/// Percentiles as the engine writes them: ten entries, for a single run all with the same values.
fn percentiles(end: f64, real: bool) -> Value {
    let list: Vec<Value> = [0, 1, 5, 10, 25, 50, 75, 90, 95, 99]
        .iter()
        .map(|p| {
            let mut e = json!({ "percent": p, "endTotal": end, "label": { "key": "x" }, "index": 0,
                "depleted": null, "lumpSums": 0, "affordabilitySales": 0, "emergencySales": 1 });
            if real {
                e["endTotalReal"] = json!(end / 2.0);
            }
            e
        })
        .collect();
    Value::Array(list)
}

fn scenario(share: f64, runs: u64) -> Value {
    json!({ "values": [share, "2030-01"], "runs": runs, "successRate": 1.0, "p5": 100.0, "p50": 200.0, "p95": 300.0,
        "p50Real": 150.0, "atRetirement": 500.0, "earliestDepletion": null,
        "percentiles": percentiles(200.0, false), "percentilesReal": percentiles(200.0, true), "error": null })
}

fn scenarios(runs: u64) -> Value {
    json!({ "params": ["wealth.stockShare", "milestone.retire"],
        "results": [scenario(0.3, runs), scenario(0.4, runs)] })
}

fn view_of(sc: &Value, pick: Option<Value>) -> Result<Map<String, Value>, String> {
    let mut out = Map::new();
    view(sc, pick.as_ref(), &mut out).map(|()| out)
}

/// #438/AK1: With variation (number from 1, also as text, or name) the chosen combination comes in full.
#[test]
fn issue_438_ak1_variation_picks_one_combination_in_full() {
    let sc = scenarios(500);
    for pick in [
        json!(2),
        json!("2"),
        json!("wealth.stockShare=0.4, milestone.retire=2030-01"),
    ] {
        let out = view_of(&sc, Some(pick.clone())).unwrap();
        let v = &out["variation"];
        assert_eq!(v["variation"], 2, "{pick}");
        assert_eq!(v["name"], "wealth.stockShare=0.4, milestone.retire=2030-01");
        assert_eq!(v["values"], json!([0.4, "2030-01"]));
        assert_eq!(v["percentiles"].as_array().unwrap().len(), 10);
        assert_eq!(v["percentilesReal"].as_array().unwrap().len(), 10);
        assert_eq!(v["p5"], 100.0);
        assert!(out.get("variations").is_none());
    }
}

/// #438/AK2: Without variation every combination comes as a short form: number, name and key figures, without the
/// lists of the percentiles, and the answer names the argument.
#[test]
fn issue_438_ak2_short_form_per_combination() {
    let out = view_of(&scenarios(500), None).unwrap();
    let list = out["variations"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["variation"], 1);
    assert_eq!(list[0]["name"], "wealth.stockShare=0.3, milestone.retire=2030-01");
    assert_eq!(list[0]["p50"], 200.0);
    assert_eq!(list[0]["successRate"], 1.0);
    assert!(list[0].get("percentiles").is_none());
    assert!(list[0].get("error").is_none());
    assert!(out["select"]
        .as_str()
        .unwrap()
        .contains("variation (number from 1 or name)"));
    assert_eq!(out["params"], json!(["wealth.stockShare", "milestone.retire"]));
}

/// #438/AK3: A single run gives one end wealth, nominal and real, instead of identical percentiles.
#[test]
fn issue_438_ak3_single_run_has_one_value() {
    let sc = scenarios(1);
    let full = view_of(&sc, Some(json!(1))).unwrap()["variation"].clone();
    let short = view_of(&sc, None).unwrap()["variations"][0].clone();
    for v in [&full, &short] {
        assert_eq!(v["endWealth"], 200.0);
        assert_eq!(v["endWealthReal"], 150.0);
        for k in ["p5", "p50", "p95", "p50Real", "percentiles", "percentilesReal"] {
            assert!(v.get(k).is_none(), "{k} in {v}");
        }
    }
    assert_eq!(
        full["run"],
        json!({ "depleted": null, "lumpSums": 0, "affordabilitySales": 0, "emergencySales": 1 })
    );
}

/// #438/AK5: An unknown variation is an error that names the valid numbers and names.
#[test]
fn issue_438_ak5_unknown_variation_names_the_valid_ones() {
    let sc = scenarios(500);
    for pick in [json!(0), json!(3), json!("wealth.stockShare=0.9")] {
        let e = view_of(&sc, Some(pick.clone())).unwrap_err();
        assert!(e.contains("from 1 to 2"), "{e}");
        assert!(
            e.contains("1 wealth.stockShare=0.3, milestone.retire=2030-01; 2 wealth.stockShare=0.4"),
            "{e}"
        );
    }
    let many = json!({ "params": ["wealth.stockShare"],
        "results": (0..40).map(|i| json!({ "values": [i] })).collect::<Vec<_>>() });
    let e = view_of(&many, Some(json!("x"))).unwrap_err();
    assert!(e.contains("30 wealth.stockShare=29; … (40 in all)"), "{e}");
    assert_eq!(view_of(&Value::Null, None).unwrap_err(), "The result has no variations");
}
