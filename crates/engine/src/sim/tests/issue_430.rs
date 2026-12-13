//! #430: Income tax of a part year (start or end of the plan): the amounts of the plan months converted to 12 months
//! for the rate, the tax and the basis the share m/12. The plan is made up: flat income tax of 10 %.

use super::super::taxes::part_year_share;
use crate::sim::*;
use serde_json::json;

fn simulator() -> Simulator {
    let v = json!({
        "project": { "name": "T" },
        "household": { "persons": [ { "id": "A", "name": "A", "birth": "1980-01" } ] },
        "milestones": [
            { "id": "start", "kind": "date", "date": "2030-10" },
            { "id": "end", "kind": "date", "date": "2031-12" }
        ],
        "pension": { "pk": { "capital": 0, "at": "start", "lumpsum": 0, "conversion": 0 },
                     "ahv": { "monthly": 0, "at": "start" } },
        "flows": { "income": 0, "spending": 0 },
        "wealth": { "stocks": 0, "bonds": 0, "cash": 0, "stockShare": 0, "reserveMonths": 0 },
        "returns": { "source": "fixed", "fixed": { "stocks": 0, "bonds": 0, "inflation": 0 } },
        "taxes": { "multiplier": 1.0, "income": [[0, 0.1]], "wealth": [], "capital": [], "deductPillar3a": true },
        "limits": { "pillar3aMax": 7000 }
    });
    Simulator::new(&serde_json::from_value(v).unwrap()).unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} instead of {b}");
}

/// #430/AK2, AK6: share of the year: m/12 in a part year, 1 in a full year and without counted months.
#[test]
fn issue_430_ak2_part_year_share() {
    assert_eq!(part_year_share(0), 1.0);
    close(part_year_share(1), 1.0 / 12.0);
    assert_eq!(part_year_share(3), 0.25);
    assert_eq!(part_year_share(12), 1.0);
    assert_eq!(part_year_share(13), 1.0);
}

/// #430/AK2: deductions after the actual amounts of the 3 plan months count in full against their income: share of
/// the income 1'500, one-off 2'000, pillar 3a 6'000 (maximum 7'000 uncut), care home 3'000 minus 5 % of the net
/// 5'500 = 2'725; taxable 2'775 (the rate of 11'100), tax 277.50.
#[test]
fn issue_430_ak2_actual_amounts_count_in_full() {
    let s = simulator();
    let acc = YearDeductions {
        months: 3,
        own_rate: 1_500.0,
        one_off: 2_000.0,
        pillar3a: [6_000.0, 0.0],
        care: 3_000.0,
        ..Default::default()
    };
    let (t, b) = s.income_tax_of_year(YearMonth::new(2030, 12), 15_000.0, &[15_000.0], &acc, 1.0);
    close(b.income, 15_000.0);
    close(b.own, 1_500.0);
    close(b.one_off, 2_000.0);
    close(b.pillar3a, 6_000.0);
    close(b.care, 3_000.0);
    close(b.care_canton, 2_725.0);
    close(b.care_federal, 2_725.0);
    close(b.taxable_canton, 2_775.0);
    close(b.taxable_federal, 2_775.0);
    close(t, 277.5);
    // the pillar 3a maximum is not cut in the part year: 9'000 paid → 7'000
    let acc = YearDeductions {
        months: 3,
        pillar3a: [9_000.0, 0.0],
        ..Default::default()
    };
    let (t, b) = s.income_tax_of_year(YearMonth::new(2030, 12), 15_000.0, &[15_000.0], &acc, 1.0);
    close(b.pillar3a, 7_000.0);
    close(t, 800.0);
}

/// #430/AK8: a full year computes exactly as the income tax of a whole year.
#[test]
fn issue_430_ak8_full_year_identical() {
    let s = simulator();
    let acc = YearDeductions {
        months: 12,
        own_amount: 12.0 * 4_000.0,
        own_rate: 1_000.0,
        one_off: 2_000.0,
        pillar3a: [9_000.0, 0.0],
        care: 3_000.0,
        ..Default::default()
    };
    let m = YearMonth::new(2030, 12);
    assert_eq!(
        s.income_tax_of_year(m, 80_000.0, &[80_000.0], &acc, 1.1),
        s.income_tax(m, 80_000.0, &[80_000.0], &acc, 1.1)
    );
}
