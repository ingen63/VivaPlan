use super::*;
use serde_json::json;

fn ym(y: i32, m: u32) -> YearMonth {
    YearMonth::new(y, m)
}
fn imp(cfg: Value) -> LegacyImport {
    import(&cfg.to_string(), 2030, Path::new("."), "Test").unwrap()
}
fn js<T: serde::Serialize>(x: &T) -> Value {
    serde_json::to_value(x).unwrap()
}

// #40: Conversion of a made-up configuration of the previous program, field by field.
// Start January 2030 at age 60 ⇒ age a corresponds to 2030-01 + (a − 60) × 12 months.
#[test]
fn full_config() {
    let r = imp(full_config_json());
    full_config_milestones_and_pension(&r);
    full_config_flows_and_wealth(&r);
    full_config_returns(&r);
    full_config_taxes(&r);
    full_config_properties(&r);
    full_config_house(&r);
}

/// The made-up configuration of [`full_config`].
fn full_config_json() -> Value {
    json!({
        "CalculationMode": "MonteCarlo",
        "General": {"StartAge": 60, "StartMonth": 1, "EndAge": 70},
        "Pension": {
            "EarlyRetirement": 62.5, "LegalRetirement": 65,
            "Legal": 2000,
            "Private": {"Capital": 500000, "LumpsumRatio": {"62": 0.25, "63": 0.25}, "ConversionRate": 0.05,
                        "Contribution": {"60": 1000, "{Pension.EarlyRetirement}": 0}, "Interest": 0.01}
        },
        "MoneyFlows": {"Income": {"60": 8000, "62.5": 0}, "Spendings": 6000, "Savings": 500,
                       "Extra": {"61": 10000, "64": 0, "55": -5000}},
        "WealthManagement": {
            "Stocks": 300000, "Bonds": 100000, "Cash": true,
            "PortfolioBalance": {"65": 0.4}, "CashThresholdMonths": 6,
            "YearlyPerformance": false, "StockPerformance": 0.01, "BondPerformance": {"60": 0.002},
            "Inflation": 0.015, "HistoricalYear": "----",
            "Extrapolation": "Average", "AverageRange": 20
        },
        "MonteCarlo": {"Iterations": 500, "AnnualPerformance": 0.08, "AnnualVolatility": 0.2,
                       "StudentFatTails": 5, "JumpIntensity": 0.1, "JumpSize": -0.2, "JumpVolatility": 0.25},
        "Taxes": {"TaxRate": 1.5, "Income": {"100000": 0.1, "0": 0}, "Capital": {"0": 0.001},
                  "PensionCapital": {"0": 0.02}, "Sales": {"0": 0.3, "50000": 0.2}, "SalesTaxReduction": 0.1},
        "RealEstate": {
            "ThresholdMonths": 3,
            "Properties": [
                {"Name": "Haus", "Status": "Owned", "Price": 1200000, "Worth": 1500000, "SellAge": 70,
                 "InflationCorrection": "True",
                 "Mortage": {"Value": 600000, "Interest": 0.02, "Term": 5, "Amortization": 4000, "StartAge": 58}},
                {"Name": "Wohnung", "Status": "Planned", "Price": 600000, "BuyAge": 71},
                {"Name": "Miete", "Status": "PlannedForRent", "RentalIncome": -2500, "BuyAge": 66},
                {"Name": "Zelt", "Status": "Camping"}
            ]
        }
    })
}

/// [`full_config`]: milestones, birth and pension fund.
fn full_config_milestones_and_pension(r: &LegacyImport) {
    let p = &r.plan;
    let date = |id: &str| match &p.milestones.iter().find(|m| m.id == id).unwrap().kind {
        MilestoneKind::Date { date } => *date,
        k => panic!("{k:?}"),
    };
    assert_eq!(date("start"), ym(2030, 1));
    assert_eq!(date("retire"), ym(2032, 7));
    assert_eq!(date("ahv"), ym(2035, 1));
    assert_eq!(date("end"), ym(2040, 1));
    assert_eq!(p.household.persons[0].birth, ym(1970, 1));

    // Pension fund: two lump sums ⇒ one payout of 50 % with a note
    assert_eq!(p.pension.pk.lumpsum, 0.5);
    assert!(r.notes.iter().any(|n| n.contains("Multiple lump-sum withdrawals")));
    assert_eq!(
        js(&p.pension.pk.contribution),
        json!({"mode": "timed", "rows": [{"from": "2030-01", "value": 1000.0}, {"from": "2032-07", "value": 0.0}]})
    );
    assert_eq!(js(&p.pension.pk.interest), json!(0.01));
}

/// [`full_config`]: cash flows and wealth.
fn full_config_flows_and_wealth(r: &LegacyImport) {
    let p = &r.plan;
    // Cash flows: amounts of 0 are dropped, dates before the start apply from the start
    assert_eq!(
        js(&p.flows.income),
        json!({"mode": "timed", "rows": [{"from": "2030-01", "value": 8000.0}, {"from": "2032-07", "value": 0.0}]})
    );
    assert_eq!(js(&p.flows.spending), json!(6000.0));
    assert_eq!(js(&p.flows.savings), json!(500.0));
    let extras: Vec<_> = p.flows.extras.iter().map(|e| (e.date, e.amount)).collect();
    assert_eq!(extras, vec![(ym(2030, 1), -5000.0), (ym(2031, 1), 10000.0)]);

    // Wealth: stock share before the first entry = today's ratio 300/(300+100)
    assert_eq!(p.wealth.cash, 1.0);
    assert_eq!(
        js(&p.wealth.stock_share),
        json!({"mode": "timed", "rows": [{"from": "2030-01", "value": 0.75}, {"from": "2035-01", "value": 0.4}]})
    );
    assert_eq!(js(&p.wealth.reserve_months), json!(6.0));
}

/// [`full_config`]: returns.
fn full_config_returns(r: &LegacyImport) {
    let p = &r.plan;
    // Returns: monthly values converted to annual values, inflation unchanged
    let stocks = js(&p.returns.fixed.stocks).as_f64().unwrap();
    assert!((stocks - (1.01f64.powi(12) - 1.0)).abs() < 1e-12);
    let bonds = js(&p.returns.fixed.bonds)["rows"][0]["value"].as_f64().unwrap();
    assert!((bonds - (1.002f64.powi(12) - 1.0)).abs() < 1e-12);
    assert_eq!(js(&p.returns.fixed.inflation), json!(0.015));
    assert_eq!(p.returns.source, ReturnSource::Parametric);
    assert!(p.returns.series.is_none());
    assert_eq!(p.returns.extrapolation.method, ExtrapolationMethod::Average);
    assert_eq!(p.returns.extrapolation.range, 20);
    let q = p.returns.parametric.as_ref().unwrap();
    assert_eq!(
        (q.paths, q.mu, q.sigma, q.df, q.jump_lambda, q.jump_mu, q.jump_sigma),
        (500, 0.08, 0.2, 5.0, 0.1, -0.2, 0.25)
    );
    assert!(r.notes.iter().any(|n| n.contains("Monte Carlo imported")));
}

/// [`full_config`]: taxes.
fn full_config_taxes(r: &LegacyImport) {
    let p = &r.plan;
    // Taxes: tables sorted, property gain tax with reduction
    assert_eq!(p.taxes.multiplier, 1.5);
    assert_eq!(p.taxes.income, vec![(0.0, 0.0), (100000.0, 0.1)]);
    assert_eq!(p.taxes.wealth, vec![(0.0, 0.001)]);
    assert_eq!(p.taxes.capital, vec![(0.0, 0.02)]);
    let g = p.taxes.property_gain.as_ref().unwrap();
    assert_eq!(g.brackets, vec![(0.0, 0.3), (50000.0, 0.2)]);
    assert_eq!(g.reduction, 0.1);
}

/// [`full_config`]: properties.
fn full_config_properties(r: &LegacyImport) {
    let p = &r.plan;
    // Properties: unknown status ignored with a note
    assert_eq!(p.realestate.properties.len(), 3);
    assert!(r.notes.iter().any(|n| n.contains("“Zelt”")));
    assert!(r.notes.iter().any(|n| n.contains("approximately")));
    assert_eq!(js(&p.realestate.emergency_months), json!(3.0));
    // Purchase at 71 is after the end: never
    let flat = &p.realestate.properties[1];
    assert_eq!(flat.buy, Some(TimeRef::never()));
    assert!(!flat.inflation);
    assert_eq!(flat.mortgage.as_ref().map(|m| m.tranches.len()), None);
    let rental = &p.realestate.properties[2];
    assert_eq!(rental.status, PropertyStatus::Rent);
    assert_eq!(rental.rent, Some(2500.0));
    assert_eq!(rental.from, Some(TimeRef::date(ym(2036, 1))));
}

/// [`full_config`]: the owned house with its mortgage.
fn full_config_house(r: &LegacyImport) {
    let p = &r.plan;
    let house = &p.realestate.properties[0];
    assert_eq!(house.status, PropertyStatus::Owned);
    assert_eq!(house.worth, Some(1_500_000.0));
    assert!(house.inflation);
    assert_eq!(house.fix_costs, 1_200_000.0 * 0.01 / 12.0);
    // Sale at 70 = end of simulation: still a date
    assert_eq!(house.sell, Some(TimeRef::date(ym(2040, 1))));
    let t = &house.mortgage.as_ref().unwrap().tranches[0];
    assert_eq!((t.amount, t.start), (600000.0, Some(ym(2028, 1))));
    assert_eq!(
        (t.periods[0].rate, t.periods[0].term, t.periods[0].amort),
        (0.02, 5.0, 3000.0)
    );
}

// Age keys: a reference only with both curly braces.
#[test]
fn age_keys_need_both_braces() {
    let root = json!({"Pension": {"EarlyRetirement": 63}});
    let c = Ctx {
        root: &root,
        start: ym(2030, 1),
        start_age: 50.0,
        end: ym(2060, 1),
        notes: vec![],
    };
    assert_eq!(c.key_age(" {Pension.EarlyRetirement} ").unwrap(), 63.0);
    assert_eq!(c.key_age("64.5").unwrap(), 64.5);
    // Only one brace: not a reference but an invalid age.
    for k in ["{Pension.EarlyRetirement", "Pension.EarlyRetirement}"] {
        assert!(c.key_age(k).unwrap_err().to_string().contains("is not an age"), "{k}");
    }
    assert!(c.key_age("{Fehlt}").unwrap_err().to_string().contains("not defined"));
}

// Defaults and other variants of the same data.
#[test]
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn defaults_and_variants() {
    let r = imp(json!({
        "CalculationMode": "Iteration",
        "General": {"StartAge": 50},
        "Pension": {"Private": {"LumpsumRatio": {"65": 0.3}}},
        "MoneyFlows": {"Extra": 7000},
        "WealthManagement": {"PortfolioBalance": {"50": 0.6}, "StockPerformance": 0.05,
                             "YearlyPerformance": "false", "HistoricalYear": 1990,
                             "HistoricalData": "x.csv", "Extrapolation": "Weighted Average"},
        "RealEstate": {"BuyAfterSell": false, "Properties": [{"Name": "Später", "Price": 400000}]}
    }));
    let p = &r.plan;
    // Without an end age: 30 years
    assert!(p
        .milestones
        .iter()
        .any(|m| m.id == "end" && matches!(m.kind, MilestoneKind::Date { date } if date == ym(2060, 1))));
    assert_eq!(p.pension.pk.lumpsum, 0.3);
    assert!(!r.notes.iter().any(|n| n.contains("Multiple lump-sum withdrawals")));
    assert!(r.notes.iter().any(|n| n.contains("“Iteration”")));
    assert_eq!(p.returns.source, ReturnSource::Historical);
    assert_eq!(p.returns.start_date, Some(ym(1990, 1)));
    assert_eq!(p.returns.extrapolation.method, ExtrapolationMethod::Geometric);
    // «false» as text counts as a monthly value
    let stocks = js(&p.returns.fixed.stocks).as_f64().unwrap();
    assert!((stocks - (1.05f64.powi(12) - 1.0)).abs() < 1e-12);
    let extras: Vec<_> = p.flows.extras.iter().map(|e| (e.date, e.amount)).collect();
    assert_eq!(extras, vec![(ym(2030, 1), 7000.0)]);
    // First entry from the start: no additional entry; without wealth share 0.5 as the default
    assert_eq!(
        js(&p.wealth.stock_share),
        json!({"mode": "timed", "rows": [{"from": "2030-01", "value": 0.6}]})
    );
    assert!(p.taxes.property_gain.is_none());
    let später = &p.realestate.properties[0];
    assert_eq!(später.status, PropertyStatus::Planned);
    assert_eq!(später.buy, Some(TimeRef::never()));

    let r = imp(
        json!({"CalculationMode": "single", "General": {}, "MoneyFlows": {"Extra": 0},
                           "WealthManagement": {"PortfolioBalance": 0.3}}),
    );
    assert!(r.notes.is_empty(), "{:?}", r.notes);
    assert!(r.plan.flows.extras.is_empty());
    assert_eq!(js(&r.plan.wealth.stock_share), json!(0.3));
    assert_eq!(r.plan.returns.source, ReturnSource::Fixed);
    assert!(r.plan.returns.parametric.is_none());

    let r = imp(json!({"General": {}, "WealthManagement": {"Stocks": 0, "Bonds": 0},
                           "RealEstate": {"Properties": [{"Name": "Nachher", "Price": 1}]}}));
    assert_eq!(js(&r.plan.wealth.stock_share), json!(0.5));
    let share = |stocks: f64, bonds: f64| {
        js(
            &imp(json!({"General": {}, "WealthManagement": {"Stocks": stocks, "Bonds": bonds}}))
                .plan
                .wealth
                .stock_share,
        )
    };
    assert_eq!(share(100.0, 300.0), json!(0.25));
    assert_eq!(share(0.0, 100.0), json!(0.0));
    // Monte Carlo without data: defaults of the previous program
    let q = imp(json!({"General": {}, "MonteCarlo": {}}))
        .plan
        .returns
        .parametric
        .unwrap();
    assert_eq!(
        (q.paths, q.mu, q.sigma, q.df, q.jump_lambda, q.jump_mu, q.jump_sigma),
        (10_000, 0.105, 0.148, 6.0, 0.05, -0.3, 0.15)
    );
    assert_eq!(r.plan.realestate.properties[0].buy, Some(TimeRef::after_sale()));
}

/// #451/AK1: The affordability values of the previous program are taken over, each from its own key; the maximum
/// loan-to-value keeps the default.
#[test]
fn issue_451_ak1_affordability_taken_over() {
    let mut cfg = full_config_json();
    cfg["RealEstate"]["Affordability"] = json!({ "Sustainability": 0.25, "MortageInterest": 0.045,
        "FixCosts": 0.007, "CapitalContribution": 0.02 });
    let a = &imp(cfg).plan.realestate.affordability;
    assert_eq!(
        [
            a.sustainability,
            a.imputed_rate,
            a.fix_costs,
            a.wealth_contribution,
            a.max_loan_to_value
        ],
        [0.25, 0.045, 0.007, 0.02, Affordability::default().max_loan_to_value]
    );
}
