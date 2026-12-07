use super::*;
use serde_json::json;

fn plan(props: serde_json::Value, extra: serde_json::Value) -> Plan {
    let mut v = json!({
        "project": { "name": "W" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" }, { "id": "B", "name": "B", "birth": "1982-01" } ] },
        "milestones": [ { "id": "start", "name": "S", "kind": "date", "date": "2040-01" },
                        { "id": "end", "name": "E", "kind": "date", "date": "2050-12" },
                        { "id": "ahv", "name": "AHV", "kind": "date", "date": "2045-01" },
                        { "id": "ahv2", "name": "AHV2", "kind": "date", "date": "2047-01" } ],
        "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 }, "ahv": { "monthly": 0, "at": "ahv" } },
        "flows": { "spending": 8000 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0, "saron": 0.01 } },
        "taxes": { "income": [], "wealth": [], "capital": [] },
        "realestate": { "properties": props }
    });
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        for (k, x) in e {
            if k == "realestate" {
                o["realestate"]
                    .as_object_mut()
                    .unwrap()
                    .extend(x.as_object().unwrap().clone());
            } else {
                o.insert(k.clone(), x.clone());
            }
        }
    }
    serde_json::from_value(v).unwrap()
}

fn ym(s: &str) -> YearMonth {
    s.parse().unwrap()
}

fn views(props: serde_json::Value) -> Vec<MortgageView> {
    mortgage_views(&plan(props, json!({})), &[])
}

// #396/AK1: quarter ends (March, June, September, December) in the months a to b − 1.
#[test]
fn issue_396_ak1_quarter_ends() {
    assert_eq!(quarter_ends(ym("2040-01"), ym("2040-03")), 0);
    assert_eq!(quarter_ends(ym("2040-01"), ym("2040-04")), 1);
    assert_eq!(quarter_ends(ym("2040-03"), ym("2041-03")), 4);
    assert_eq!(quarter_ends(ym("2040-04"), ym("2040-06")), 0);
    assert_eq!(quarter_ends(ym("2041-01"), ym("2040-01")), 0);
}

// #396/AK1: owned property, direct amortization: a period already ended before the start, the running one from the
// start of the plan with the amortization of its quarter ends, renewals of the last period up to the end.
#[test]
fn issue_396_ak1_owned_direct() {
    let v = views(json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
        "mortgage": { "tranches": [ { "amount": 500_000, "start": "2034-01",
            "periods": [ { "term": 5, "rate": 0.02 }, { "term": 3, "rate": 0.015, "amort": 1000 } ] } ] } }]));
    let t = &v[0].tranches[0];
    assert!(t[0].past && t[0].before.is_none() && t[0].after.is_none());
    assert_eq!(
        (t[1].start, t[1].end, t[1].from),
        (ym("2039-01"), ym("2042-01"), ym("2040-01"))
    );
    // 2040-01 … 2041-12: 8 quarter ends
    assert_eq!((t[1].before, t[1].after), (Some(500_000.0), Some(492_000.0)));
    assert!(t[1].direct && !t[1].past && !t[1].renewal);
    // renewals of 3 years up to the end 2050-12 (limit 2051-01): 2042, 2045, 2048, 2051 is the limit
    assert_eq!(t.len(), 5);
    assert!(t[2].renewal && t[4].renewal && t[4].index == 4);
    assert_eq!(t[2].before, Some(492_000.0));
    assert_eq!(t[2].after, Some(480_000.0));
    // interest per month of the running period: 500'000 × 1.5 % / 12
    assert!((v[0].interest_monthly - 625.0).abs() < 1e-9);
    assert_eq!((v[0].direct_quarterly, v[0].indirect_quarterly), (1000.0, 0.0));
}

// #396/AK1: indirect amortization until the end of the pillar 3a (here the AHV payout without preview), afterwards
// direct; a period from the end of the pillar 3a on only allows direct amortization (#50). Second person: «ahv2».
#[test]
fn issue_396_ak1_indirect_until_pillar3a_end() {
    let tranche = |p3a: &str| {
        json!({ "amount": 300_000, "start": "2040-01", "after": "repay", "pillar3a": p3a,
        "periods": [ { "term": 6, "rate": 0.02, "amort": 2000, "amortMode": "indirect" },
                     { "term": 4, "rate": 0.02, "amort": 2000, "amortMode": "indirect" } ] })
    };
    let v = views(json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
        "mortgage": { "tranches": [ tranche("A"), tranche("B") ] } }]));
    let a = &v[0].tranches[0];
    // AHV 2045-01: direct from there, 2045-03 … 2045-12 = 4 quarter ends
    assert!(!a[0].direct && a[0].to_pillar3a_end && !a[0].after_pillar3a_end);
    assert_eq!(a[0].after, Some(292_000.0));
    assert!(a[1].direct && a[1].after_pillar3a_end && !a[1].to_pillar3a_end);
    assert_eq!(a.len(), 2, "repay after the last period");
    let b = &v[0].tranches[1];
    // AHV2 2047-01 lies after the first period (until 2046-01): indirect throughout
    assert!(!b[0].direct && !b[0].to_pillar3a_end && b[0].after == Some(300_000.0));
    assert!(!b[1].direct && b[1].to_pillar3a_end && !b[1].after_pillar3a_end);
    assert_eq!((v[0].direct_quarterly, v[0].indirect_quarterly), (0.0, 4000.0));
    // End of the pillar 3a from the preview takes precedence
    let p = plan(
        json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
        "mortgage": { "tranches": [ tranche("") ] } }]),
        json!({}),
    );
    let v = mortgage_views(&p, &[("A".into(), Some(ym("2049-01")))]);
    assert!(!v[0].tranches[0][1].direct && v[0].tranches[0][1].to_pillar3a_end);
    // without an end from the preview: the AHV payout
    let v = mortgage_views(&p, &[("A".into(), None)]);
    assert!(v[0].tranches[0][1].direct, "AHV milestone as fallback");
}

// #396/AK1: planned purchase: periods from the purchase; without a fixed purchase, rent and without start no periods.
// SARON periods: SARON of the start + margin, at least 0.
#[test]
fn issue_396_ak1_planned_rent_saron() {
    let v = views(json!([
        { "name": "P", "status": "planned", "price": 1, "fixCosts": 0, "buy": "2042-07",
          "mortgage": { "tranches": [ { "amount": 400_000, "periods": [ { "type": "saron", "term": 2, "margin": 0.005 } ] },
                                      { "amount": 100_000, "periods": [ { "type": "saron", "term": 2, "margin": -0.05 } ] } ] } },
        { "name": "N", "status": "planned", "price": 1, "fixCosts": 0, "buy": "never",
          "mortgage": { "tranches": [ { "amount": 1, "periods": [ { "term": 2 } ] } ] } },
        { "name": "O", "status": "owned", "price": 1, "fixCosts": 0,
          "mortgage": { "tranches": [ { "amount": 1, "periods": [ { "term": 2 } ] } ] } },
        { "name": "M", "status": "rent", "from": "start", "rent": 2000 }]));
    let p = &v[0].tranches[0];
    assert_eq!((p[0].start, p[0].from), (ym("2042-07"), ym("2042-07")));
    assert!(p[0].saron && (p[0].rate - 0.015).abs() < 1e-12);
    assert_eq!(v[0].tranches[1][0].rate, 0.0);
    assert!((v[0].interest_monthly - 400_000.0 * 0.015 / 12.0).abs() < 1e-9);
    assert_eq!(v[1].tranches, vec![Vec::<PeriodView>::new()]);
    assert_eq!(v[2].tranches, vec![Vec::<PeriodView>::new()], "owned without start");
    assert_eq!(v[3], MortgageView::default());
}

// #396/AK1: the sale ends the periods (as in the simulation), with «Immobilien nie verkaufen» they run to the end;
// without a valid span of the plan there are no periods.
#[test]
fn issue_396_ak1_sale_and_span() {
    let house = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0, "sell": "2043-01",
        "mortgage": { "tranches": [ { "amount": 100_000, "start": "2040-01", "periods": [ { "term": 1, "rate": 0.01 } ] } ] } }]);
    assert_eq!(views(house.clone())[0].tranches[0].len(), 3);
    let never = mortgage_views(
        &plan(house.clone(), json!({ "realestate": { "neverSell": true } })),
        &[],
    );
    assert_eq!(never[0].tranches[0].len(), 11);
    let reversed = json!([ { "id": "start", "name": "S", "kind": "date", "date": "2050-01" },
                           { "id": "end", "name": "E", "kind": "date", "date": "2040-12" } ]);
    let v = mortgage_views(&plan(house, json!({ "milestones": reversed })), &[]);
    assert!(v[0].tranches[0].is_empty());
}

// #422/AK1: a pillar 3a that ends exactly with the period does not end within it; a plan whose end is its start
// (rejected by the validation, end_before_start) has empty tranches.
#[test]
fn issue_422_ak1_pillar3a_end_at_the_period_end_and_plan_of_no_length() {
    let props = json!([{ "name": "H", "status": "owned", "price": 1, "fixCosts": 0,
        "mortgage": { "tranches": [ { "amount": 300_000, "start": "2040-01", "after": "repay", "pillar3a": "A",
            "periods": [ { "term": 6, "rate": 0.02, "amort": 2000, "amortMode": "indirect" } ] } ] } }]);
    let p = plan(props.clone(), json!({}));
    let v = mortgage_views(&p, &[("A".into(), Some(ym("2046-01")))]);
    let t = &v[0].tranches[0][0];
    assert_eq!(t.end, ym("2046-01"));
    assert!(!t.direct && !t.to_pillar3a_end);
    let v = mortgage_views(&p, &[("A".into(), Some(ym("2045-12")))]);
    assert!(v[0].tranches[0][0].to_pillar3a_end);
    let short = plan(
        props,
        json!({ "milestones": [ { "id": "start", "name": "S", "kind": "date", "date": "2040-01" },
                                { "id": "end", "name": "E", "kind": "date", "date": "2040-01" } ] }),
    );
    let v = mortgage_views(&short, &[]);
    assert_eq!(v[0].tranches, vec![Vec::<PeriodView>::new()]);
}
