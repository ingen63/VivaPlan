use super::*;

fn plan() -> Value {
    json!({
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-06" } ] },
        "milestones": [
            { "id": "start", "name": "Start", "kind": "date", "date": "2030-01" },
            { "id": "retire", "name": "Pensionierung", "kind": "age", "person": "A", "years": 60 },
            { "id": "end", "name": "Ende", "kind": "date", "date": "2070-12" }
        ],
        "pension": { "pk": { "at": "retire" }, "ahv": { "at": "never" } }
    })
}

fn ms<'a>(v: &'a Value, id: &str) -> &'a Value {
    v["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .unwrap()
}

// #51/AK5, AK6: missing AHV payout at 65 before the end, «Pensionierung» is called «Bezug Pensionskasse».
#[test]
fn issue_51_ak6_missing_milestones_and_names() {
    let mut v = plan();
    let notes = upgrade(&mut v);
    assert_eq!(ms(&v, "ahv")["years"], 65.0);
    assert_eq!(v["milestones"][2]["id"], "ahv", "vor dem Ende eingefügt");
    // #170: the fixed milestone keeps no name (the user interface takes it from the text table)
    assert!(ms(&v, "retire").get("name").is_none());
    assert!(ms(&v, "ahv").get("name").is_none());
    assert_eq!(ms(&v, "retire")["years"], 60, "Alter innerhalb der Grenzen bleibt");
    assert_eq!(v["pension"]["ahv"]["at"], "ahv");
    assert!(
        notes
            .iter()
            .any(|n| n == "The milestone “AHV pension start” was missing and is now set to 65 years."),
        "{notes:?}"
    );
    assert!(notes
        .iter()
        .any(|n| n == "The milestone “Pensionierung” is now called “Pension fund payout”."));
    assert!(notes
        .iter()
        .any(|n| n == "The AHV pension now starts at the milestone “AHV pension start” (previously “never”)."));
    // Second run: nothing left to do
    assert!(upgrade(&mut v).is_empty());
}

// #51/AK6: An age outside the limits is set to the nearest limit, with a note.
#[test]
fn issue_51_ak6_ages_outside_the_limits() {
    let mut v = plan();
    v["milestones"][1]["years"] = json!(55);
    v["milestones"].as_array_mut().unwrap().insert(
        2,
        json!({ "id": "ahv", "name": "AHV-Bezug", "kind": "date", "date": "2052-06" }),
    );
    let notes = upgrade(&mut v);
    assert_eq!(
        (ms(&v, "retire")["years"].as_f64(), ms(&v, "ahv")["years"].as_f64()),
        (Some(58.0), Some(70.0))
    );
    assert_eq!(ms(&v, "ahv")["kind"], "age");
    assert!(ms(&v, "ahv").get("date").is_none());
    assert!(
        notes
            .iter()
            .any(|n| n == "“Pension fund payout” was at 55 years, outside the limits of 58 to 65 years; now 58 years."),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|n| n == "“AHV pension start” was at 72 years, outside the limits of 63 to 70 years; now 70 years."),
        "{notes:?}"
    );
    // #25: Limits from the settings
    let mut v = plan();
    v["milestones"][1]["years"] = json!(55);
    v["limits"] = json!({ "pkMin": 50 });
    upgrade(&mut v);
    assert_eq!(ms(&v, "retire")["years"], 55);
}

// #170/AK8: opening an older file removes the German default names of the fixed milestones; a name of its own
// stays; the second run changes nothing. The engine uses the English default name by the id (#176).
#[test]
fn issue_170_ak8_default_names_of_fixed_milestones_are_removed() {
    let mut v = plan();
    v["household"]["persons"] =
        json!([{ "id": "A", "name": "A", "birth": "1980-06" }, { "id": "B", "name": "B", "birth": "1982-01" }]);
    v["partner"] = json!({ "pk": { "at": "retire2" }, "ahv": { "at": "ahv2" } });
    v["milestones"] = json!([
        { "id": "start", "name": "Simulationsstart", "kind": "date", "date": "2026-01", "fixed": true },
        { "id": "retire", "name": "Bezug Pensionskasse", "kind": "age", "person": "A", "years": 65 },
        { "id": "ahv", "name": "AHV-Bezug", "kind": "age", "person": "A", "years": 65 },
        { "id": "retire2", "name": "Bezug Pensionskasse Person 2", "kind": "age", "person": "B", "years": 65 },
        { "id": "ahv2", "name": "AHV-Bezug Person 2", "kind": "age", "person": "B", "years": 65 },
        { "id": "sale", "name": "Hausverkauf", "kind": "date", "date": "2040-01" },
        { "id": "end", "name": "Planende", "kind": "date", "date": "2060-12", "fixed": true }
    ]);
    let notes = upgrade(&mut v);
    assert!(notes.iter().all(|n| !n.contains("is now called")), "{notes:?}");
    for id in ["start", "retire", "ahv", "retire2", "ahv2"] {
        assert!(ms(&v, id).get("name").is_none(), "{id}");
    }
    assert_eq!(ms(&v, "end")["name"], "Planende", "eigener Name bleibt");
    assert_eq!(ms(&v, "sale")["name"], "Hausverkauf");
    let before = v.clone();
    assert!(upgrade(&mut v).is_empty());
    assert_eq!(v, before);
    // The engine reads the plan and names the fixed milestones in English (#176)
    let milestones: Vec<crate::model::Milestone> = serde_json::from_value(v["milestones"].clone()).unwrap();
    let labels: Vec<String> = milestones.iter().map(|m| m.label().into_owned()).collect();
    assert_eq!(
        labels,
        [
            "Simulation start",
            "Pension fund payout",
            "AHV pension start",
            "Pension fund payout person 2",
            "AHV pension start person 2",
            "Hausverkauf",
            "Planende"
        ]
    );
}

// #51/AK1: the second person gets milestones of their own; the payouts of person 2 point to them.
#[test]
fn issue_51_second_person() {
    let mut v = plan();
    v["household"]["persons"] = json!([{ "id": "A", "birth": "1980-06" }, { "id": "B", "birth": "1982-01" }]);
    v["partner"] = json!({ "pk": { "at": "retire" }, "ahv": { "at": "ahv" } });
    upgrade(&mut v);
    assert!(ms(&v, "retire2").get("name").is_none());
    assert_eq!(ms(&v, "ahv2")["person"], "B");
    assert_eq!(
        (v["partner"]["pk"]["at"].as_str(), v["partner"]["ahv"]["at"].as_str()),
        (Some("retire2"), Some("ahv2"))
    );
    // Milestone of the wrong person: moved to the own person at 65 years
    let mut v = plan();
    v["household"]["persons"] = json!([{ "id": "A", "birth": "1980-06" }, { "id": "B", "birth": "1982-01" }]);
    v["milestones"].as_array_mut().unwrap().insert(
        2,
        json!({ "id": "ahv2", "name": "AHV-Bezug Person 2", "kind": "age", "person": "A", "years": 64 }),
    );
    let notes = upgrade(&mut v);
    assert_eq!(
        (ms(&v, "ahv2")["person"].as_str(), ms(&v, "ahv2")["years"].as_f64()),
        (Some("B"), Some(65.0))
    );
    assert!(notes
        .iter()
        .any(|n| n.contains("now refers to the age of its own person")));
}

fn with_legacy(pa: Value, amort: &str) -> Value {
    let mut v = plan();
    v["realestate"] = json!({ "properties": [ { "name": "Haus", "mortgage": { "tranches": [ { "periods": [
            { "amort": 500, "amortMode": amort } ] } ], "pillar3a": pa } } ] });
    v
}

// #52/AK13: Pillar 3a on the mortgage becomes an account of the first person with a payout plan.
#[test]
fn issue_52_ak13_legacy_pillar3a() {
    // AHV payout 2045-06 (65); earliest payout 2040-06.
    let mut v = with_legacy(
        json!({ "balance": 40_000, "rate": 0.01, "payout": "retire", "use": "repay" }),
        "indirect",
    );
    let notes = upgrade(&mut v);
    assert!(v["realestate"]["properties"][0]["mortgage"].get("pillar3a").is_none());
    assert_eq!(
        v["pillar3a"],
        json!([{ "person": "A", "balance": 40_000.0, "rate": 0.01, "contribution": 0,
            "payouts": [{ "date": "2040-06", "use": "repay" }], "use": "repay" }])
    );
    assert!(
        notes
            .iter()
            .any(|n| n.contains("the whole balance is paid out in 06.2040")),
        "{notes:?}"
    );
    // Too early: limited to the earliest point in time
    let mut v = with_legacy(
        json!({ "balance": 1, "rate": 0, "payout": "2035-01", "use": "wealth" }),
        "indirect",
    );
    let notes = upgrade(&mut v);
    assert_eq!(v["pillar3a"][0]["payouts"][0]["date"], "2040-06");
    assert!(notes
        .iter()
        .any(|n| n.contains("was more than 5 years before the start of the AHV pension and is now in 06.2040")));
    // After the AHV payout or «nie»: no plan entry, remainder at the AHV payout
    for payout in ["2050-01", "never"] {
        let mut v = with_legacy(
            json!({ "balance": 1, "rate": 0, "payout": payout, "use": "wealth" }),
            "indirect",
        );
        upgrade(&mut v);
        assert_eq!(v["pillar3a"][0]["payouts"], json!([]), "{payout}");
    }
    // «Hypothek zurückzahlen» without indirect amortization: into free wealth, with a note
    let mut v = with_legacy(
        json!({ "balance": 5, "rate": 0, "payout": "retire", "use": "repay" }),
        "direct",
    );
    let notes = upgrade(&mut v);
    assert_eq!(v["pillar3a"][0]["use"], "wealth");
    assert!(notes
        .iter()
        .any(|n| n.contains("now requires a tranche with indirect amortization")));
    // An empty account without indirect amortization is dropped silently
    let mut v = with_legacy(
        json!({ "balance": 0, "rate": 0, "payout": "retire", "use": "repay" }),
        "direct",
    );
    assert!(upgrade(&mut v).iter().all(|n| !n.contains("3a")));
    assert!(v.get("pillar3a").is_none());
}

// #52/AK13: several properties with 3a are combined into one account.
#[test]
fn issue_52_ak13_two_legacy_accounts_are_merged() {
    let mut v = with_legacy(
        json!({ "balance": 10_000, "rate": 0.01, "payout": "retire", "use": "wealth" }),
        "indirect",
    );
    let second = v["realestate"]["properties"][0].clone();
    v["realestate"]["properties"].as_array_mut().unwrap().push(second);
    v["realestate"]["properties"][1]["mortgage"]["pillar3a"]["balance"] = json!(5000);
    let notes = upgrade(&mut v);
    assert_eq!(v["pillar3a"].as_array().unwrap().len(), 1);
    assert_eq!(v["pillar3a"][0]["balance"], 15_000.0);
    assert_eq!(v["pillar3a"][0]["payouts"].as_array().unwrap().len(), 2);
    assert!(notes.iter().any(|n| n.contains("combined into one account")));
}

// Unusable data does not lead to a crash.
#[test]
fn odd_input() {
    assert!(upgrade(&mut json!(null)).is_empty());
    let mut v = json!({ "household": { "persons": [] } });
    assert!(upgrade(&mut v).is_empty());
}

// #124/AK6: An age exactly at the limit stays (no note). A pillar 3a on the mortgage without a
// payout date (or with an unknown milestone) is paid out at the AHV payout; «Hypothek zurückzahlen» requires
// an indirect amortization above 0. A plan that does not compute parametrically gets no parameters.
#[test]
fn issue_124_ak6_limits_pillar3a_and_parametric() {
    let mut v = plan();
    v["milestones"][1]["years"] = json!(58);
    let notes = upgrade(&mut v);
    assert_eq!(ms(&v, "retire")["years"], 58);
    assert!(!notes.iter().any(|n| n.contains("outside the limits")), "{notes:?}");

    for payout in [None, Some("never"), Some("unbekannt")] {
        let mut v = plan();
        let mut pa = json!({ "balance": 10_000, "rate": 0, "use": "repay" });
        if let Some(p) = payout {
            pa["payout"] = json!(p);
        }
        v["realestate"] = json!({ "properties": [ { "name": "Haus", "mortgage": { "pillar3a": pa,
                "tranches": [ { "amount": 100_000, "periods": [ { "amort": 0, "amortMode": "indirect" } ] } ] } } ] });
        let notes = upgrade(&mut v);
        assert!(
                notes.iter().any(|n| n == "The pillar 3a of “Haus” is now a separate 3a account (section “Pillar 3a”); without a payout date, the balance is paid out in the month the AHV pension starts."),
                "{payout:?}: {notes:?}"
            );
        assert_eq!(v["pillar3a"][0]["use"], "wealth", "Amortisation 0: nicht indirekt");
        assert!(notes
            .iter()
            .any(|n| n.contains("now requires a tranche with indirect amortization")));
    }

    let mut v = plan();
    v["returns"] = json!({ "source": "fixed" });
    assert!(upgrade(&mut v).iter().all(|n| n != PARAMETRIC_NOTE));
    assert!(v["returns"].get("parametric").is_none());
}

// #154: An invalid series (`returns.series` not text) makes the plan readable only after the step `strategy`.
// The adjustment of the housing costs (#53/#54) still happens in the first run; the second changes nothing.
#[test]
fn issue_154_housing_runs_after_the_plan_became_readable() {
    let mut v = crate::api::example_plan();
    let o = v.as_object_mut().unwrap();
    o["returns"].as_object_mut().unwrap().remove("strategy");
    o["returns"]["series"] = json!([]);
    o["flows"].as_object_mut().unwrap().remove("spendingIncludesHousing");
    let notes = upgrade(&mut v);
    assert!(notes.iter().any(|n| n == CASH_NOTE), "{notes:?}");
    assert_eq!(v["flows"]["spendingIncludesHousing"], true);
    let once = v.clone();
    assert!(upgrade(&mut v).is_empty());
    assert_eq!(v, once);
}

// #250/AK4: an older plan with one person and `married` (explicit or by default) becomes single, with a note,
// once; with the marker or two persons nothing changes.
#[test]
fn issue_250_ak4_single_person_taken_over_as_unmarried() {
    for married in [Some(true), None] {
        let mut v = plan();
        if let Some(m) = married {
            v["household"]["married"] = json!(m);
        }
        let notes = upgrade(&mut v);
        assert_eq!(v["household"]["married"], false, "{married:?}");
        assert_eq!(v["household"]["marriedNoted"], true);
        assert!(notes.iter().any(|n| n == MARRIED_SINGLE_NOTE), "{notes:?}");
        assert!(upgrade(&mut v).is_empty(), "nur einmal");
    }
    // unmarried single person: marker only, no note
    let mut v = plan();
    v["household"]["married"] = json!(false);
    assert!(!upgrade(&mut v).iter().any(|n| n == MARRIED_SINGLE_NOTE));
    assert_eq!(v["household"]["marriedNoted"], true);
    // with the marker, `married` stays as it is (also for one person)
    let mut v = plan();
    v["household"]["married"] = json!(true);
    v["household"]["marriedNoted"] = json!(true);
    assert!(!upgrade(&mut v).iter().any(|n| n == MARRIED_SINGLE_NOTE));
    assert_eq!(v["household"]["married"], true);
    // two persons: `married` stays
    let mut v = plan();
    v["household"]["persons"] = json!([
        { "id": "A", "name": "A", "birth": "1980-06" },
        { "id": "B", "name": "B", "birth": "1982-06" }
    ]);
    v["household"]["married"] = json!(true);
    assert!(!upgrade(&mut v).iter().any(|n| n == MARRIED_SINGLE_NOTE));
    assert_eq!(v["household"]["married"], true);
    assert_eq!(v["household"]["marriedNoted"], true);
}

// #264/AK4: every form of a course follows `c · x + d`; a factor course keeps its form, with a base that becomes 0
// it is replaced by the scaled factors; the 0 before the first row stays.
#[test]
fn issue_264_ak4_map_series_forms() {
    let map = |mut s: Value| {
        map_series(&mut s, 1.0, -500.0);
        s
    };
    assert_eq!(map(json!(8000)), json!(7500.0));
    assert_eq!(
        map(json!({ "mode": "const", "value": 8000 })),
        json!({ "mode": "const", "value": 7500.0 })
    );
    assert_eq!(
        map(
            json!({ "mode": "linear", "start": { "at": "start", "value": 9000 }, "end": { "age": 70, "value": 7000 } })
        ),
        json!({ "mode": "linear", "start": { "at": "start", "value": 8500.0 }, "end": { "age": 70, "value": 6500.0 } })
    );
    assert_eq!(
        map(json!({ "mode": "table", "points": [ { "at": "start", "value": 8000 }, { "age": 70, "value": 6000 } ] })),
        json!({ "mode": "table", "points": [ { "at": "start", "value": 7500.0 }, { "age": 70, "value": 5500.0 } ] })
    );
    assert_eq!(
        map(json!({ "mode": "timed", "rows": [ { "from": "start", "value": 8000 } ] })),
        json!({ "mode": "timed", "rows": [ { "from": "start", "value": 7500.0 } ] })
    );
    // base 8'000 → 7'500; factor 0.8 → (6'400 − 500) / 7'500
    let f = map(
        json!({ "mode": "factor", "base": 8000, "factor": { "mode": "timed", "rows": [
            { "from": "start", "value": 1 }, { "from": "retire", "value": 0.8 } ] } }),
    );
    assert_eq!(f["base"], 7500.0);
    assert_eq!(f["factor"]["rows"][0]["value"], 1.0);
    assert!((f["factor"]["rows"][1]["value"].as_f64().unwrap() - 5900.0 / 7500.0).abs() < 1e-12);
    // base equal to the amount: the factors times the base minus the amount
    let zero = map(json!({ "mode": "factor", "base": 500, "factor": { "mode": "const", "value": 2 } }));
    assert_eq!(zero, json!({ "mode": "const", "value": 500.0 }));
    // nested factor courses and unknown content
    let nested = map(json!({ "mode": "factor", "base": 1000, "factor": { "mode": "factor", "base": 2, "factor": 1 } }));
    let inner = &nested["factor"];
    let value = nested["base"].as_f64().unwrap() * inner["base"].as_f64().unwrap() * inner["factor"].as_f64().unwrap();
    assert!((value - 1500.0).abs() < 1e-9, "{nested}");
    assert_eq!(
        map(json!({ "mode": "factor", "base": 1000 })),
        json!({ "mode": "factor", "base": 1000 })
    );
    assert_eq!(map(json!("x")), json!("x"));
}
