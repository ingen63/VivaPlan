//! #445: Section `results`: what the answers of the results mean where a client without the specification would read
//! them wrongly: the fields of a year row (unit and basis), real values and the simplifications of the model.

use serde::Serialize;

use super::answer::{as_map, item, Item};

/// Fields of a year row that stay nominal with `real: true` (`result_get`, view `yearly`).
pub const NOMINAL_IN_REAL: &[&str] = &["yearDraw", "rate"];

/// #445: The meaning of the results: year rows, real values, simplifications.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultNotes {
    /// Fields of a year row (`result_get` view `yearly`, command `yearly`): unit and basis.
    #[serde(serialize_with = "as_map")]
    pub yearly: Vec<Item>,
    /// Fields of a year row that stay nominal with `real: true`.
    pub nominal_in_real: &'static [&'static str],
    /// Real values (`real: true`).
    pub real: Vec<&'static str>,
    /// Triggers that count spending without taxes.
    pub triggers: Vec<&'static str>,
    /// Documented simplifications of the model that shape the results visibly.
    pub simplifications: Vec<&'static str>,
    /// #446: Fields of the summary (`simulation_run`, `result_get` view `summary`) beyond the key figures.
    pub summary: Vec<&'static str>,
    /// #449: The compact form of the answers of the AI server (`vivaplan mcp`).
    pub ai_server: Vec<&'static str>,
}

/// Fields of a year row: name → unit and basis.
const YEARLY: &[(&str, &str)] = &[
    ("year", "calendar year"),
    (
        "months",
        "months of the year in the plan (fewer in the first and last year)",
    ),
    ("age", "age of the first person at the end of the year"),
    (
        "liquid, property, pension, total",
        "CHF, balance at the end of the year",
    ),
    (
        "cash, bonds, stocks",
        "CHF, buckets of liquid at the end of the year, in the app Cash, Obligationen, Aktien; a shortfall is \
         negative cash",
    ),
    (
        "shortfall",
        "CHF, uncovered shortfall at the end of the year (cumulated, positive)",
    ),
    (
        "spending",
        "CHF/month, monthly average of the year: living costs, housing, care home, pillar 3a contributions; without \
         taxes",
    ),
    ("care", "CHF/month, monthly average of the care home costs"),
    (
        "draw",
        "CHF/month, monthly average of the withdrawal from wealth: spending minus income, before taxes",
    ),
    ("receipts", "CHF/month, monthly average: income plus draw"),
    ("deviation", "CHF/month, receipts minus spending"),
    (
        "yearDraw",
        "CHF/year, withdrawal of the year (draw × 12, a partial year extrapolated); nominal also with real: true",
    ),
    (
        "rate",
        "share/year, yearDraw over the total wealth at the start of the year (liquid, property, pension); nominal \
         also with real: true; null without withdrawal or wealth",
    ),
    (
        "inflation",
        "share, price index at the end of the year over the end of the year before",
    ),
    ("taxYield", "CHF/year, taxable yield of the wealth in the tax year"),
    (
        "taxableIncome",
        "CHF/year, taxable income of the tax year (canton), assessed in December",
    ),
    (
        "taxIncome, taxWealth",
        "CHF/year, income and wealth tax assessed for this tax year (in December); paid in May of the next year, so \
         in flows.taxes of the next year",
    ),
    (
        "taxCapital, taxGain",
        "CHF/year, tax on capital payouts and on property gains, in the year they are due",
    ),
    (
        "taxTotal",
        "CHF/year, taxIncome + taxWealth + taxCapital + taxGain (assessed, not paid)",
    ),
    (
        "basis",
        "assessment of the tax year: income, deductions, taxable income (CHF/year)",
    ),
    (
        "flows.*",
        "CHF/year, sums of the year (bar charts): earned, pk, ahv, living, housing, care, p3a, taxes (paid in the \
         year), income, spending (with the taxes paid), draw (spending minus income, after taxes)",
    ),
    (
        "flows.liquidStart",
        "CHF, liquid wealth before the first month of the year",
    ),
    (
        "flows.rate",
        "share/year, flows.draw (at least 0) over flows.liquidStart, per 12 months: the rate on the liquid wealth \
         after taxes, unlike rate (total wealth, before taxes)",
    ),
];

/// #445: The section `results`.
pub fn result_notes() -> ResultNotes {
    ResultNotes {
        yearly: YEARLY.iter().map(|&(n, m)| item(n, m)).collect(),
        nominal_in_real: NOMINAL_IN_REAL,
        real: vec![
            "real: true divides each amount by the price index of its month (prices of the start month); balances at \
             the end of the year by the index of December.",
            "yearDraw and rate stay nominal with real: true.",
            "taxableIncome and basis are converted with the price index of the month of the assessment (December), \
             flows.income month by month; in real values the two therefore differ slightly.",
        ],
        triggers: vec![
            "The uncovered spending of the emergency sale (realestate.emergencyMonths) and of the cash reserve \
             (wealth.reserveMonths) is spending minus earned income and pensions, without taxes.",
        ],
        simplifications: vec![
            // #430: part years at the start and at the end of the plan
            "Taxes of a partial year (start during the year, end before December: m months): the taxable income of \
             the m months is converted to 12 months for the rate, the tax is m/12 of the tax on it; deductions per \
             year count m/12, lump sums with their own tax are not converted; the wealth tax is m/12 of the tax on \
             the wealth at the end of the partial year. A last partial year is assessed and paid in the last month.",
            "Unmarried couples are assessed together on the household income with the rates and deductions for \
             single persons.",
        ],
        summary: vec![
            "digest.depleted with several runs: the earliest month without funds in any run, not the run at \
             percentile 0 (ordered by end wealth).",
            "digest.emergencies (single run): emergency sales of a property and forced mortgage repayments (lump sum \
             at a renewal for affordability) with their month; the verdict names them as MM.YYYY.",
            "rolling (simulation_run with returns.source rolling): number of runs and the common period of the \
             series; below 50 runs the runs overlap strongly (note overlap).",
        ],
        ai_server: vec![
            "result_get yearly: columns names the fields once (year first, flows.* flat with a dot), rows has one list \
             per year in this order; a missing value is null.",
            "Computed numbers are rounded: amounts to whole units, shares, rates and standard errors to 4 significant \
             digits, |x| < 1e-9 to 0, times to whole ms; values of the plan stay unrounded.",
            "digest.emergencies is the number; their months are in the verdict.",
        ],
    }
}
