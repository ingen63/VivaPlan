use serde_json::json;

use super::*;

fn money(v: &Value) -> String {
    v.as_f64().map_or("?".into(), |x| format!("{x:.0}"))
}

/// #406/AK3: The verdict and the note of the summary name the shortfall of a negative end wealth.
#[test]
fn issue_406_ak3_summary_names_the_shortfall() {
    let d = json!({ "runs": 1, "endWealth": [
        { "percent": 50, "nominal": -200_000.0, "real": -190_000.0, "shortfallNominal": 200_000.0, "shortfallReal": 190_000.0 }
    ] });
    let v = verdict(&d, money, "CHF").unwrap();
    assert!(
        v.contains("uncovered shortfall is CHF 200000 nominal (CHF 190000"),
        "{v}"
    );
    assert!(summary_note(&d).unwrap().contains("uncovered shortfall"));
    let batch = json!({ "runs": 300, "endWealth": [
        { "percent": 5, "nominal": -1.0, "real": -1.0, "shortfallNominal": 1.0, "shortfallReal": 1.0 },
        { "percent": 50, "nominal": 5.0, "real": 4.0 }
    ] });
    assert_eq!(verdict(&batch, money, "CHF"), None, "median without shortfall");
    assert!(summary_note(&batch).unwrap().contains("stay ordered by the end wealth"));
    let ok = json!({ "runs": 1, "endWealth": [{ "percent": 50, "nominal": 5.0, "real": 4.0 }] });
    assert_eq!((verdict(&ok, money, "CHF"), summary_note(&ok)), (None, None));
    let median = json!({ "runs": 300, "endWealth": [
        { "percent": 50, "nominal": -5.0, "real": -4.0, "shortfallNominal": 5.0, "shortfallReal": 4.0 }
    ] });
    assert!(verdict(&median, money, "CHF")
        .unwrap()
        .starts_with("In the median run, at the end"));
}

/// #406/AK3: A single run is described as «At the end», a batch as «In the median run»; the note appears when either of
/// the two shortfall figures is present. Breaks with `runs >= 1` for the batch wording or `&&` for the note.
#[test]
fn issue_406_ak3_single_run_wording_and_either_figure_gives_the_note() {
    let single = json!({ "runs": 1, "endWealth": [
        { "percent": 50, "shortfallNominal": 7.0, "shortfallReal": 6.0 }
    ] });
    assert!(verdict(&single, money, "CHF")
        .unwrap()
        .starts_with("At the end of the plan"));
    for only in ["shortfallNominal", "shortfallReal"] {
        let d = json!({ "runs": 1, "endWealth": [{ "percent": 50, only: 1.0 }] });
        assert!(summary_note(&d).is_some(), "{only}");
    }
}

/// #406/AK3: The yearly values explain the column only when a year has a shortfall.
#[test]
fn issue_406_ak3_yearly_note_only_with_a_shortfall() {
    assert_eq!(yearly_note(&[json!({ "shortfall": 0.0 })]), None);
    assert!(yearly_note(&[json!({ "shortfall": 0.0 }), json!({ "shortfall": 5.0 })])
        .unwrap()
        .contains("uncovered shortfall"));
}

/// #406/AK3: `evaluate` names negative values of wealth metrics (named or `#n`) as shortfall, other metrics not.
#[test]
fn issue_406_ak3_evaluate_hint_for_negative_wealth_metrics() {
    let result = |value: f64, quantity: &str| {
        json!({
            "experiment": { "metrics": [
                { "name": "ruin", "quantity": "depleted" },
                { "quantity": quantity }
            ] },
            "ranking": [{ "search": { "figures": [
                { "name": "ruin", "value": -1.0 }, { "name": "#2", "value": value }
            ] } }]
        })
    };
    let hint = evaluate_hint(&result(-5.0, "total")).unwrap();
    assert!(hint.contains("(#2) are an uncovered shortfall"), "{hint}");
    assert_eq!(evaluate_hint(&result(5.0, "total")), None);
    assert_eq!(evaluate_hint(&result(0.0, "total")), None, "0 is no shortfall");
    assert_eq!(evaluate_hint(&result(-5.0, "income")), None);
    let listed = json!({ "experiment": { "metrics": [{ "name": "end", "quantity": "liquid" }] },
        "listed": [{ "search": { "figures": [] }, "confirm": { "figures": [{ "name": "end", "value": -1.0 }] } }] });
    assert!(evaluate_hint(&listed).unwrap().contains("(end)"));
}
