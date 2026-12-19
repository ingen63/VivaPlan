use super::*;
use serde_json::{json, Value};

/// #171/AK1: an issue carries the German text, the code and the parameters as an object.
#[test]
fn issue_171_ak1_issue_serializes_code_and_params() {
    let i = Issue {
        severity: Severity::Error,
        section: "general",
        message: msg!(person_name_missing, n = 2),
        field: Some("household.persons.1.name".into()),
    };
    assert_eq!(
        serde_json::to_value(&i).unwrap(),
        json!({ "severity": "error", "section": "general", "message": "Person 2: the name is missing (required).",
            "code": "person_name_missing", "params": { "n": 2 }, "field": "household.persons.1.name" })
    );
}

// Example plan: start 2026-11, birth 1966-11, retirement and AHV 2031-11, end 2061-11.
fn base() -> Value {
    serde_json::from_str(include_str!("../../assets/new.vplan")).unwrap()
}
fn messages(v: &Value) -> Vec<String> {
    let plan: Plan = serde_json::from_value(v.clone()).unwrap();
    validate(&plan).into_iter().map(|i| i.message.to_string()).collect()
}
/// Whether a message contains the text.
fn has(v: &Value, text: &str) -> bool {
    messages(v).iter().any(|m| m.contains(text))
}
fn with(f: impl FnOnce(&mut Value)) -> Value {
    let mut v = base();
    f(&mut v);
    v
}
fn set_end(v: &mut Value, date: &str) {
    v["milestones"][3] = json!({"id": "end", "kind": "date", "name": "Simulationsende", "date": date, "fixed": true});
}

// #40: Limit values of the checks (the limit value itself is allowed in each case).
#[test]
fn period_birth_and_milestones() {
    // #488: with an AHV pension entered the new plan has no message; with 0 only the hint about it
    let filled = with(|v| v["pension"]["ahv"]["monthly"] = json!(2_000));
    assert!(messages(&filled).is_empty(), "{:?}", messages(&filled));
    let empty = messages(&base());
    assert_eq!(empty.len(), 1, "{empty:?}");
    assert!(empty[0].starts_with("AHV pension per month: 0 although"), "{empty:?}");
    const LONG: &str = "longer than 100 years";
    assert!(!has(&with(|v| set_end(v, "2126-11")), LONG));
    assert!(has(&with(|v| set_end(v, "2126-12")), LONG));
    // Birth in the start month is possible
    assert!(!has(
        &with(|v| v["household"]["persons"][0]["birth"] = json!("2026-11")),
        "after the simulation start"
    ));
    assert!(has(
        &with(|v| v["household"]["persons"][0]["birth"] = json!("2026-12")),
        "after the simulation start"
    ));
    // exactly 120 years at the end
    const OLD: &str = "over 120 years old";
    assert!(!has(&with(|v| set_end(v, "2086-11")), OLD));
    assert!(has(&with(|v| set_end(v, "2086-12")), OLD));
    // Milestones before the start or after the end; the end itself is allowed
    let ms = |d: &str| with(|v| v["milestones"][2] = json!({"id": "ahv", "kind": "date", "name": "AHV", "date": d}));
    assert!(has(&ms("2026-10"), "is before the simulation start"));
    assert!(!has(&ms("2061-11"), "is after the simulation end"));
    assert!(has(&ms("2061-12"), "is after the simulation end"));
}

#[test]
fn pension_series_and_extras() {
    const HIGH: &str = "Conversion rate of 9.00 %";
    assert!(!has(
        &with(|v| v["pension"]["pk"]["conversion"] = json!(0.08)),
        "unusually high"
    ));
    assert!(has(&with(|v| v["pension"]["pk"]["conversion"] = json!(0.09)), HIGH));
    let partner = |c: f64| {
        with(|v| {
            v["household"]["persons"] =
                json!([{"id": "A", "name": "A", "birth": "1966-11"}, {"id": "B", "name": "B", "birth": "1968-01"}]);
            v["partner"] = json!({"income": 1000, "pk": {"capital": 0, "at": "retire", "lumpsum": 0, "conversion": c},
                                  "ahv": {"monthly": 0, "at": "ahv", "indexed": true}});
        })
    };
    assert!(!has(&partner(0.08), "unusually high"));
    assert!(has(&partner(0.09), "Person 2: conversion rate of 9.00 %"));
    // Series only after the start: warning; from the start: none
    const LATE: &str = "no value from the simulation start";
    let income =
        |from: &str| with(|v| v["flows"]["income"] = json!({"mode": "timed", "rows": [{"from": from, "value": 1}]}));
    assert!(has(&income("2027-01"), LATE));
    assert!(!has(&income("2026-11"), LATE));
    assert!(!has(&income("2020-01"), LATE));
    let extra = |d: &str| with(|v| v["flows"]["extras"] = json!([{"date": d, "amount": 1000, "label": "Erbe"}]));
    assert!(!has(&extra("2061-11"), "“Erbe” is after"));
    assert!(has(&extra("2061-12"), "“Erbe” is after"));
}

#[test]
fn return_sources() {
    let boot = |paths: u64, block: f64| {
        with(|v| {
            v["returns"]["source"] = json!("bootstrap");
            v["returns"]["series"] = json!("x.csv");
            v["returns"]["bootstrap"] = json!({"paths": paths, "block": block, "seed": 1});
            // #488: without the hint about an AHV pension of 0
            v["pension"]["ahv"]["monthly"] = json!(2_000);
        })
    };
    // The range 1 to 1'000'000 applies; that 1'000'000 paths need too much memory for this plan duration
    // is a separate message (#139).
    assert!(
        messages(&boot(1_000_000, 1.0))
            .iter()
            .all(|m| m.starts_with("Too many paths")),
        "{:?}",
        messages(&boot(1_000_000, 1.0))
    );
    assert!(has(&boot(1_000_001, 1.0), "number of paths"));
    assert!(has(&boot(10, 0.9), "block length"));
    let para = |sigma: f64, js: f64, jl: f64| {
        with(|v| {
            v["returns"]["source"] = json!("parametric");
            v["returns"]["parametric"] =
                json!({"paths": 10, "mu": 0.05, "sigma": sigma, "df": 0, "jumpSigma": js, "jumpLambda": jl});
        })
    };
    const NEG: &str = "must not be negative";
    assert!(!has(&para(0.0, 0.0, 0.0), NEG));
    assert!(has(&para(-0.1, 0.0, 0.0), NEG));
    assert!(has(&para(0.1, -0.1, 0.0), NEG));
    assert!(has(&para(0.1, 0.0, -0.1), NEG));
}

#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn withdrawal_strategies() {
    let w = |strategy: &str, f: &dyn Fn(&mut Value)| {
        with(|v| {
            v["withdrawal"]["strategy"] = json!(strategy);
            f(&mut v["withdrawal"]);
        })
    };
    const MANY: &str = "more than 15 years";
    assert!(!has(
        &w("three_buckets", &|x| x["buckets"] =
            json!({"cashYears": 10, "bondYears": 5})),
        MANY
    ));
    assert!(has(
        &w("three_buckets", &|x| x["buckets"] =
            json!({"cashYears": 10, "bondYears": 5.5})),
        MANY
    ));
    assert!(!has(
        &w("fixed_rate", &|x| x["fixedRate"] = json!({"rate": 0.07})),
        "is high"
    ));
    assert!(has(
        &w("fixed_rate", &|x| x["fixedRate"] = json!({"rate": 0.08})),
        "withdrawal rate of 8.0 % is high"
    ));
    const VPW: &str = "VPW:";
    assert!(!has(&w("vpw", &|_| {}), VPW));
    assert!(!has(&w("vpw", &|x| x["vpw"]["realReturn"] = json!(0.5)), VPW));
    assert!(has(&w("vpw", &|x| x["vpw"]["realReturn"] = json!(-1.0)), VPW));
    assert!(has(&w("vpw", &|x| x["vpw"]["horizonAge"] = json!(0)), VPW));
    const END: &str = "Endowment:";
    assert!(!has(&w("endowment", &|_| {}), END));
    assert!(has(&w("endowment", &|x| x["endowment"]["smoothing"] = json!(1.5)), END));
    assert!(has(&w("endowment", &|x| x["endowment"]["rate"] = json!(0)), END));
    const RAILS: &str = "guardrails must be";
    let g = |upper: f64, lower: f64| {
        w("guardrails", &move |x| {
            x["guardrails"]["upper"] = json!(upper);
            x["guardrails"]["lower"] = json!(lower);
        })
    };
    assert!(!has(&g(0.0, 0.0), RAILS));
    assert!(has(&g(-0.1, 0.2), RAILS));
    assert!(has(&g(0.2, -0.1), RAILS));
    assert!(has(&g(0.2, 1.0), RAILS));
    assert!(!has(&g(0.2, 0.99), RAILS));
    const ABOVE: &str = "spending floor is above";
    let fc = |floor: f64, ceiling: f64| {
        w("fixed_rate", &move |x| {
            x["floor"] = json!(floor);
            x["ceiling"] = json!(ceiling);
        })
    };
    assert!(has(&fc(5000.0, 4000.0), ABOVE));
    assert!(!has(&fc(4000.0, 4000.0), ABOVE));
    assert!(!has(&fc(5000.0, 0.0), ABOVE));
}

#[test]
fn scenarios_and_optimization() {
    const START: &str = "only has an effect with the source “Historical";
    let sweep = |source: &str| {
        with(|v| {
            v["returns"]["source"] = json!(source);
            v["returns"]["series"] = json!("x.csv");
            v["returns"]["startDate"] = json!("1990-01");
            v["scenarios"]["sweeps"] =
                json!([{"param": "returns.startDate", "from": "1990-01", "to": "1991-01", "step": 12}]);
        })
    };
    assert!(has(&sweep("rolling"), START));
    assert!(!has(&sweep("historical"), START));
    const PATHS: &str = "number of paths must be greater than 0";
    let opt = |paths: u64, check: u64| with(|v| v["optimization"] = json!({"paths": paths, "checkPaths": check}));
    assert!(!has(&opt(100, 100), PATHS));
    assert!(has(&opt(0, 100), PATHS));
    assert!(has(&opt(100, 0), PATHS));
}

fn house(status: &str, extra: Value) -> Value {
    let mut p =
        json!({"id": "h", "name": "Haus", "status": status, "price": 1_000_000, "fixCosts": 0, "inflation": false});
    for (k, x) in extra.as_object().unwrap() {
        p[k] = x.clone();
    }
    p
}
fn with_props(props: Vec<Value>) -> Value {
    with(|v| {
        v["realestate"]["properties"] = Value::Array(props);
        v["taxes"]["propertyGain"] = json!({"brackets": [[0, 0.2]]});
    })
}
fn tranche(amount: f64, start: Option<&str>, periods: Value) -> Value {
    let mut t = json!({"name": "T1", "amount": amount, "periods": periods});
    if let Some(s) = start {
        t["start"] = json!(s);
    }
    t
}

#[test]
fn property_gain_tax_rules() {
    let aargau = |rates: Value, model: &str| {
        with(|v| {
            v["realestate"]["properties"] = json!([house("owned", json!({"sell": "never", "worth": 1_000_000}))]);
            v["taxes"]["propertyGain"] = json!({"model": model, "durationRates": rates, "brackets": [[0, 0.2]]});
        })
    };
    assert!(has(
        &aargau(json!([[0, 1.5]]), "aargau"),
        "holding period and tax rate are invalid"
    ));
    assert!(has(
        &aargau(json!([[-1, 0.2]]), "aargau"),
        "holding period and tax rate are invalid"
    ));
    assert!(!has(&aargau(json!([[0, 0.2]]), "aargau"), "are invalid"));
    // Purchase date missing: warning only in the Aargau model with rates (or with surcharges/reductions)
    const BOUGHT: &str = "the purchase date is missing";
    assert!(has(&aargau(json!([[0, 0.2]]), "aargau"), BOUGHT));
    assert!(!has(&aargau(json!([[0, 0.2]]), "zurich"), BOUGHT));
}

#[test]
fn property_references_and_dates() {
    let own = |buy: &str| {
        with_props(vec![
            house("planned", json!({"buy": buy})),
            json!({"id": "m", "name": "Miete", "status": "rent", "price": 0, "fixCosts": 0, "inflation": false, "from": "start", "rent": 2000}),
        ])
    };
    assert!(has(&own("afterSale:h"), "a purchase after its own sale"));
    assert!(has(&own("afterSale:m"), "“Miete” is rented"));
    assert!(!has(&own("2030-01"), "rented and is never"));
    const EARLY_SELL: &str = "the sale date is before the simulation start";
    let sell = |d: &str| with_props(vec![house("owned", json!({"sell": d, "worth": 1}))]);
    assert!(has(&sell("2026-10"), EARLY_SELL));
    assert!(!has(&sell("2026-11"), EARLY_SELL));
    const EARLY_BUY: &str = "the purchase date is before the simulation start";
    let buy = |d: &str| with_props(vec![house("planned", json!({"buy": d}))]);
    assert!(has(&buy("2026-10"), EARLY_BUY));
    assert!(!has(&buy("2026-11"), EARLY_BUY));
    assert!(!has(&buy("2030-01"), "never bought"));
    const NO_BUY: &str = "no purchase date";
    assert!(has(&buy("never"), NO_BUY));
    assert!(has(&with_props(vec![house("planned", json!({}))]), NO_BUY));
    assert!(!has(&buy("afterSale"), NO_BUY));
}

#[test]
fn mortgage_amounts() {
    let fixed = json!([{"type": "fixed", "term": 10, "rate": 0.02}]);
    let planned = |amount: f64, mode: &str| {
        with_props(vec![house(
            "planned",
            json!({"buy": "2030-01",
            "mortgage": {"amountMode": mode, "tranches": [tranche(amount, None, fixed.clone())]}}),
        )])
    };
    const HIGHER: &str = "the mortgage is higher than the purchase price";
    const LTV: &str = "loan-to-value above 80 %";
    assert!(has(&planned(1_000_001.0, "fixed"), HIGHER));
    assert!(!has(&planned(1_000_000.0, "fixed"), HIGHER));
    assert!(has(&planned(800_001.0, "fixed"), LTV));
    assert!(!has(&planned(800_000.0, "fixed"), LTV));
    assert!(!has(&planned(0.9, "maxLoan"), LTV));
    assert!(!has(&planned(0.9, "maxLoan"), "only applies to planned purchases"));
    let owned = |mode: &str, tranches: Value| {
        with_props(vec![house(
            "owned",
            json!({"sell": "never", "worth": 1,
            "mortgage": {"amountMode": mode, "tranches": tranches}}),
        )])
    };
    assert!(has(
        &owned("maxLoan", json!([tranche(1.0, Some("2026-01"), fixed.clone())])),
        "only applies to planned purchases"
    ));
    // Price and loan-to-value are checked only for planned purchases.
    let high = owned("fixed", json!([tranche(1_200_000.0, Some("2026-01"), fixed.clone())]));
    assert!(!has(&high, LTV) && !has(&high, HIGHER));
    // Start of the period for owned property
    assert!(has(
        &owned("fixed", json!([tranche(1.0, None, fixed.clone())])),
        "Haus: start of the current period missing"
    ));
    assert!(has(
        &owned("fixed", json!([tranche(1.0, Some("2026-12"), fixed.clone())])),
        "the start is after the simulation start"
    ));
    assert!(!has(
        &owned("fixed", json!([tranche(1.0, Some("2026-11"), fixed.clone())])),
        "the start is after"
    ));
    // With several tranches the name of the tranche is in the message
    let mut t2 = tranche(1.0, None, fixed.clone());
    t2["name"] = json!("T2");
    assert!(has(
        &owned("fixed", json!([tranche(1.0, Some("2026-01"), fixed.clone()), t2])),
        "Haus, T2: start of the current period missing"
    ));
}

#[test]
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn mortgage_periods() {
    let owned = |periods: Value| {
        with_props(vec![house(
            "owned",
            json!({"sell": "never", "worth": 1,
            "mortgage": {"tranches": [tranche(100_000.0, Some("2026-01"), periods)]}}),
        )])
    };
    assert!(!has(
        &owned(json!([{"type": "fixed", "term": 100, "rate": 0.02}])),
        "over 100 years"
    ));
    assert!(has(
        &owned(json!([{"type": "fixed", "term": 101, "rate": 0.02}])),
        "period 1: term over 100 years"
    ));
    assert!(!has(
        &owned(json!([{"type": "fixed", "term": 5, "rate": 0.1}])),
        "unusually high"
    ));
    assert!(has(
        &owned(json!([{"type": "fixed", "term": 5, "rate": 0.11}])),
        "interest rate of 11.00 % is unusually high"
    ));
    assert!(!has(
        &owned(json!([{"type": "saron", "term": 5, "rate": 0.2, "margin": 0.03}])),
        "unusually high"
    ));
    assert!(has(
        &owned(json!([{"type": "saron", "term": 5, "margin": 0.031}])),
        "SARON margin of 3.10 %"
    ));
    assert!(!has(
        &owned(json!([{"type": "fixed", "term": 5, "rate": 0.2, "margin": 0.05}])),
        "SARON-Marge"
    ));

    // #50/#52: Indirect amortization counts towards the 3a maximum until before the AHV payout (2031-11).
    let ind = |term: f64, amort: f64, mode: &str| {
        owned(json!([{"type": "fixed", "term": term, "rate": 0.01, "amort": amort, "amortMode": mode}]))
    };
    const MAX: &str = "together exceed the maximum amount";
    // 3a maximum 7258 per year = 1814.5 per quarter
    assert!(!has(&ind(3.0, 1814.5, "indirect"), MAX));
    assert!(has(
        &ind(3.0, 1815.0, "indirect"),
        "indirect amortization (7'260) together exceed the maximum amount of 7'258"
    ));
    assert!(!has(&ind(3.0, 1815.0, "direct"), MAX));
    // Period ended before the start: does not count
    let ended = with_props(vec![house(
        "owned",
        json!({"sell": "never", "worth": 1,
        "mortgage": {"tranches": [tranche(1.0, Some("2010-01"), json!([{"type": "fixed", "term": 5, "rate": 0.01, "amort": 5000, "amortMode": "indirect"}]))]}}),
    )]);
    assert!(!has(&ended, MAX));
    // Limit: a period ending exactly in the start month 2026-11 no longer counts, one month later it does.
    let ends = |from: &str| {
        with_props(vec![house(
            "owned",
            json!({"sell": "never", "worth": 1,
        "mortgage": {"tranches": [tranche(1.0, Some(from), json!([{"type": "fixed", "term": 5, "rate": 0.01, "amort": 5000, "amortMode": "indirect"}]))]}}),
        )])
    };
    assert!(!has(&ends("2021-11"), MAX));
    assert!(has(&ends("2021-12"), MAX));
    // #50: A period from the AHV payout is direct and does not count; one month before it does.
    assert!(!has(&ends("2031-11"), MAX));
    assert!(has(&ends("2031-10"), MAX));
}

/// Plan with a 3a account of the person (example «Neu»: start 2026-11, birth 1966-11, AHV payout 2031-11).
fn with_3a(account: Value) -> Value {
    with(|v| v["pillar3a"] = json!([account]))
}

// #52/AK4, AK5: Payout plan at the earliest 5 years before the AHV payout, amount greater than 0.
#[test]
fn pillar3a_payout_plan() {
    let pay = |date: &str| {
        with_3a(json!({"person": "A", "balance": 10_000, "rate": 0.01, "payouts": [{"date": date, "amount": 5000}]}))
    };
    const EARLY: &str = "is more than 5 years before the reference age (11.2031); at the earliest in 11.2026";
    assert!(!has(&pay("2026-11"), EARLY), "genau 5 Jahre vorher ist gültig");
    assert!(has(&pay("2026-10"), EARLY));
    assert!(messages(&pay("2026-10"))
        .iter()
        .any(|m| m.contains("Pillar 3a: the payout in 10.2026")));
    assert!(has(&pay("2031-12"), "is after the end of the pillar 3a"));
    assert!(!has(&pay("2031-11"), "is after the end of the pillar 3a"));
    let zero = with_3a(json!({"person": "A", "balance": 1, "rate": 0, "payouts": [{"date": "2030-01", "amount": 0}]}));
    assert!(has(&zero, "must be greater than 0"));
    // #88: a negative amount is also invalid (condition `b.is_nan() || b <= 0.0`).
    let negative =
        with_3a(json!({"person": "A", "balance": 1, "rate": 0, "payouts": [{"date": "2030-01", "amount": -1}]}));
    assert!(has(&negative, "must be greater than 0"));
    let positive =
        with_3a(json!({"person": "A", "balance": 1, "rate": 0, "payouts": [{"date": "2030-01", "amount": 0.01}]}));
    assert!(!has(&positive, "must be greater than 0"));
    let whole = with_3a(json!({"person": "A", "balance": 1, "rate": 0, "payouts": [{"date": "2030-01"}]}));
    assert!(!has(&whole, "must be greater than 0"), "ohne Betrag: ganzes Guthaben");
}

// #52: Account, interest, usage, PK lump sum in the same year.
#[test]
fn pillar3a_account() {
    assert!(has(
        &with_3a(json!({"person": "X", "balance": 1, "rate": 0})),
        "the person “X” does not exist"
    ));
    assert!(has(
        &with(|v| v["pillar3a"] = json!([{"person": "A"}, {"person": "A"}])),
        "only one 3a account"
    ));
    assert!(has(
        &with_3a(json!({"person": "A", "balance": -1})),
        "balance must not be negative"
    ));
    assert!(has(
        &with_3a(json!({"person": "A", "rate": 1.5})),
        "interest rate must be between"
    ));
    assert!(has(
        &with_3a(json!({"person": "A", "use": "repay"})),
        "requires a tranche with indirect amortization"
    ));
    assert!(
        !has(&with_3a(json!({"person": "A"})), "requires a tranche"),
        "Vorgabe: ins freie Vermögen"
    );
    let indirect = |use_: &str| {
        let mut v = with_props(vec![house(
            "owned",
            json!({"sell": "never", "worth": 1,
            "mortgage": {"tranches": [tranche(100_000.0, Some("2026-01"),
                json!([{"type": "fixed", "term": 3, "rate": 0.01, "amort": 1000, "amortMode": "indirect"}]))]}}),
        )]);
        v["pillar3a"] = json!([{"person": "A", "use": use_, "payouts": [{"date": "2030-01", "use": use_}]}]);
        v
    };
    assert!(!has(&indirect("repay"), "requires a tranche"));
    let same = |date: &str, lumpsum: f64| {
        let mut v = with_3a(json!({"person": "A", "payouts": [{"date": date}]}));
        v["pension"]["pk"]["lumpsum"] = json!(lumpsum);
        v
    };
    const SAME: &str = "in the same year";
    assert!(has(&same("2031-03", 0.5), SAME));
    assert!(!has(&same("2031-03", 0.0), SAME));
    assert!(!has(&same("2030-12", 0.5), SAME));
}

// #52/AK7 and #52/AK10: Contribution between 0 and the maximum (settings), together with the indirect amortization (warning, no block).
#[test]
fn pillar3a_contribution() {
    let c = |x: f64| with_3a(json!({"person": "A", "contribution": x}));
    const RANGE: &str = "the contribution must be between 0 and the maximum amount of 7'258 per year";
    assert!(!has(&c(0.0), RANGE));
    assert!(!has(&c(7258.0), RANGE));
    assert!(has(&c(7258.5), RANGE));
    assert!(has(&c(-1.0), RANGE));
    // Maximum from the settings (#25)
    let mut higher = c(7500.0);
    higher["limits"] = json!({"pillar3aMax": 8000});
    assert!(!has(&higher, "the contribution must"));
    // Contribution and indirect amortization together: warning, no block
    let mut both = with_props(vec![house(
        "owned",
        json!({"sell": "never", "worth": 1,
        "mortgage": {"tranches": [tranche(100_000.0, Some("2026-01"),
            json!([{"type": "fixed", "term": 3, "rate": 0.01, "amort": 1000, "amortMode": "indirect"}]))]}}),
    )]);
    both["pillar3a"] = json!([{"person": "A", "contribution": 3258}]);
    assert!(!has(&both, "together exceed"));
    both["pillar3a"][0]["contribution"] = json!(3259);
    let w = Plan::from_json(&both.to_string()).unwrap();
    let hit = validate(&w)
        .into_iter()
        .find(|i| i.message.contains("together exceed"))
        .unwrap();
    assert_eq!(hit.severity, Severity::Warning);
    assert!(hit
        .message
        .contains("contribution (3'259) and indirect amortization (4'000)"));
}

// --- #124/AK7: Pillar 3a with two persons, hint «Hypothek zurückzahlen», amounts in francs ---

/// Second person B (birth 1970-11, AHV payout 2035-11).
fn couple(v: &mut Value) {
    v["household"]["persons"] = json!([
        { "id": "A", "name": "Anna", "birth": "1966-11" },
        { "id": "B", "name": "Ben", "birth": "1970-11" }
    ]);
    let ms = v["milestones"].as_array_mut().unwrap();
    ms.insert(
        3,
        json!({ "id": "retire2", "name": "Bezug Pensionskasse 2", "kind": "age", "person": "B", "years": 65 }),
    );
    ms.insert(
        4,
        json!({ "id": "ahv2", "name": "AHV-Bezug 2", "kind": "age", "person": "B", "years": 65 }),
    );
    v["partner"] = json!({ "pk": { "capital": 0, "at": "retire2", "lumpsum": 0, "conversion": 0 },
        "ahv": { "monthly": 0, "at": "ahv2" } });
}

/// House with one tranche, indirectly amortized with `amort` per quarter into the pillar 3a of `person`.
fn indirect_house(v: &mut Value, person: Option<&str>, amort: f64) {
    let mut t = json!({ "name": "T", "amount": 400_000, "start": "2026-11",
        "periods": [ { "type": "fixed", "term": 10, "rate": 0.01, "amort": amort, "amortMode": "indirect" } ] });
    if let Some(p) = person {
        t["pillar3a"] = json!(p);
    }
    v["realestate"]["properties"] = json!([ { "id": "h", "name": "Haus", "status": "owned", "price": 500_000,
        "worth": 800_000, "sell": "never", "fixCosts": 0, "mortgage": { "tranches": [t] } } ]);
}

const OVER: &str = "contribution (0) and indirect amortization (8'000) together exceed the maximum amount";

#[test]
fn issue_124_ak7_indirect_amortization_per_person() {
    // Tranche into the 3a of B (8'000 per year): the warning names B, not A.
    let v = with(|v| {
        couple(v);
        indirect_house(v, Some("B"), 2000.0);
    });
    assert!(has(&v, &format!("Pillar 3a Ben: {OVER}")), "{:?}", messages(&v));
    assert!(!has(&v, "Pillar 3a Anna"), "{:?}", messages(&v));
    // A has an account, B does not: for B the warning without an account still applies.
    let v = with(|v| {
        couple(v);
        indirect_house(v, Some("B"), 2000.0);
        v["pillar3a"] = json!([{ "person": "A", "balance": 0, "rate": 0 }]);
    });
    assert!(has(&v, &format!("Pillar 3a Ben: {OVER}")), "{:?}", messages(&v));
    // One person: without names.
    let v = with(|v| indirect_house(v, None, 2000.0));
    assert!(
        messages(&v)
            .iter()
            .any(|m| m.starts_with(&format!("Pillar 3a: {OVER}"))),
        "{:?}",
        messages(&v)
    );
}

#[test]
fn issue_124_ak7_repay_needs_an_indirect_tranche() {
    const REPAY: &str = "“Repay mortgage” (payout in 01.2032) requires a tranche with indirect amortization";
    let account = |usage: &str| {
        json!([{ "person": "B", "balance": 10_000, "rate": 0,
            "payouts": [{ "date": "2032-01", "amount": 5_000, "use": usage }] }])
    };
    let v = with(|v| {
        couple(v);
        v["pillar3a"] = account("repay");
    });
    assert!(has(&v, &format!("Pillar 3a Ben: {REPAY}")), "{:?}", messages(&v));
    let v = with(|v| {
        couple(v);
        v["pillar3a"] = account("wealth");
    });
    assert!(!has(&v, "Repay mortgage"), "{:?}", messages(&v));
}

#[test]
fn issue_124_ak7_chf_formats_with_thousands_separator() {
    assert_eq!(crate::message::group(0.0), "0");
    assert_eq!(crate::message::group(-0.4), "0");
    assert_eq!(crate::message::group(-1234.4), "-1'234");
    assert_eq!(crate::message::group(1_234_567.0), "1'234'567");
}

// Code review of validate.rs (29.11.2026): amounts that must not be negative.
#[test]
fn review_negative_amounts_are_errors() {
    const NEG: &str = "must not be negative";
    assert!(!has(&base(), NEG));
    for f in [
        |v: &mut Value| v["wealth"]["cash"] = json!(-1),
        |v: &mut Value| v["wealth"]["stocks"] = json!(-1),
        |v: &mut Value| v["wealth"]["bonds"] = json!(-1),
        |v: &mut Value| v["pension"]["pk"]["capital"] = json!(-1),
        |v: &mut Value| v["pension"]["pk"]["conversion"] = json!(-0.05),
        |v: &mut Value| v["pension"]["ahv"]["monthly"] = json!(-1),
        |v: &mut Value| v["flows"]["income"] = json!(-1),
    ] {
        let v = with(f);
        assert!(has(&v, NEG), "{:?}", messages(&v));
    }
    let mortgage = |amount: f64| {
        with_props(vec![house(
            "owned",
            json!({"sell": "never", "worth": 1_000_000,
                   "mortgage": {"tranches": [tranche(amount, Some("2020-01"), json!([{"type": "fixed", "term": 10, "rate": 0.01}]))]}}),
        )])
    };
    assert!(!has(&mortgage(0.0), NEG));
    assert!(has(&mortgage(-1.0), "Haus: the value must not be negative"));
}

// Code review of validate.rs: a VPW planning age at or below the age at retirement withdraws everything at once.
#[test]
fn review_vpw_planning_age_above_retirement_age() {
    let vpw = |h: f64| {
        with(|v| {
            v["withdrawal"]["strategy"] = json!("vpw");
            v["withdrawal"]["vpw"] = json!({"horizonAge": h, "realReturn": 0.02});
        })
    };
    const LOW: &str = "must be above the age at retirement";
    // retirement 2031-11 at 65.0
    assert!(has(&vpw(50.0), LOW));
    assert!(has(&vpw(65.0), LOW));
    assert!(!has(&vpw(65.5), LOW));
    assert!(!has(&vpw(100.0), LOW));
}

// Code review of validate.rs: a rent that starts only later after the last sale leaves a gap without housing.
#[test]
fn review_late_rent_after_sale_is_a_housing_gap() {
    let plan = |from: &str| {
        with_props(vec![
            house(
                "owned",
                json!({"sell": "2035-06", "worth": 1_000_000, "bought": "2000-01"}),
            ),
            json!({"id": "m", "name": "Miete", "status": "rent", "from": from, "rent": 2000}),
        ])
    };
    const GAP: &str = "neither a rent nor a care home follows";
    assert!(!has(&plan("2035-07"), GAP));
    assert!(!has(&plan("2030-01"), GAP));
    assert!(has(&plan("2045-01"), GAP), "{:?}", messages(&plan("2045-01")));
}

// Code review of validate.rs: messages name «Person 2» while the name is still empty.
#[test]
fn review_messages_name_person_without_name() {
    let v = with(|v| {
        v["household"]["persons"] =
            json!([{"id": "A", "name": "A", "birth": "1966-11"}, {"id": "B", "name": "", "birth": "1968-01"}]);
        v["partner"] = json!({"income": 1000, "pk": {"capital": 0, "at": "retire", "lumpsum": 0, "conversion": 0.05},
                              "ahv": {"monthly": 0, "at": "ahv", "indexed": true}});
        v["pillar3a"] = json!([{"person": "B", "balance": 0, "contribution": 7258, "rate": 0.0}]);
        v["realestate"]["properties"] = json!([{"id": "h", "name": "Haus", "status": "owned", "price": 500000, "fixCosts": 0,
            "inflation": false, "sell": "never", "worth": 500000, "mortgage": {"tranches": [{"name": "T", "amount": 100000,
            "start": "2020-01", "pillar3a": "B", "periods": [{"type": "fixed", "term": 20, "rate": 0.01, "amort": 2000,
            "amortMode": "indirect"}]}]}}]);
        v["taxes"]["propertyGain"] = json!({"brackets": [[0, 0.2]]});
    });
    let m = messages(&v);
    let over = m
        .iter()
        .find(|x| x.contains("above the maximum") || x.contains("maximum"))
        .cloned();
    assert!(over.as_deref().is_some_and(|x| x.contains("Person 2")), "{m:?}");
}

/// #422/AK3: cases of the mutation test of 6.12.2026 in the checks.
mod issue_422;
mod issue_431;
mod issue_488;
