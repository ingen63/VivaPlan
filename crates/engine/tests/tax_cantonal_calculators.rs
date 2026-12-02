//! #293: Reference cases from the official tax calculators of the cantons (mode «Wohnort»).
//!
//! Every case is made up and entered by hand into the calculator of the canton, as a person would (with Claude in
//! the browser, see `docs/TESTS.md`); no tool queries a calculator. The calculators take the taxable income and the
//! taxable wealth, so the cases check tariffs, multipliers, church tax and special rules of the canton, not the
//! deductions (those are checked by the ESTV cases in `tax_location.rs`). Federal tax is compared in every case; it
//! does not depend on the canton (DBG), but every calculator shows it.
//!
//! The same households in every canton (taxable amounts, canton and federal alike):
//!
//! | Kind                          | Income  | Wealth  |
//! |-------------------------------|---------|---------|
//! | single, retired               |  60 000 | 400 000 |
//! | married, retired              |  90 000 | 900 000 |
//! | single, employed              | 110 000 | 150 000 |
//! | married, employed, 2 children | 150 000 | 300 000 |
//! | single, Reformed church       |  80 000 | 200 000 |
//! | lump sum, single (age 65)     | 300 000 |         |
//! | lump sum, married (age 65)    | 600 000 |         |
//!
//! Tolerance ±5 % per part (federal, canton, municipality, church; income and wealth separately) or 10 francs for small
//! amounts; lump sums: sum of all parts. Measured deviations are far smaller; the test keeps them as a regression bound.

use engine::model::{Church, ManualMultipliers, TaxLocation};
use engine::tax;
use engine::taxdata::{self, Resolved, TaxData};

/// Federal reduction per child on the tax amount (DBG Art. 36 para. 2bis, 2025 and later). VivaPlan knows no children: «check-english: allow»
/// known deviation (AK6), the test adds it back to the reference.
const FEDERAL_CHILD_REDUCTION: f64 = 263.0;

/// Reductions of the cantonal income tax per child as shown by the calculator: canton, francs per child. VivaPlan knows
/// no children: known deviation (AK6), the test adds them back to the reference. Valais: «Spezialrabatt Kind(er)»
/// 300 per child on the cantonal tax; Thurgau 100 per minor child on canton and municipality. «check-english: allow»
const CANTON_CHILD_REDUCTIONS: &[(&str, f64)] = &[("VS", 300.0), ("TG", 100.0)];

/// A tax calculator of a canton (AK4).
struct Source {
    canton: &'static str,
    /// Name of the calculator as shown on the page. «check-english: allow»
    name: &'static str,
    url: &'static str,
    /// Date of retrieval.
    retrieved: &'static str,
    year: i32,
}

const SOURCES: &[Source] = &[
    Source {
        canton: "ZH",
        name: "Steuerrechner Kanton Zürich (Staats- und Gemeindesteuern, Direkte Bundessteuer, je auch auf Kapitalleistungen)",
        url: "https://www.zh.ch/de/steuern-finanzen/steuern/steuern-natuerliche-personen/steuererklaerung-natuerliche-personen/steuerrechner.html",
        retrieved: "29.11.2026",
        year: 2026,
    },
    Source {
        canton: "TI",
        name: "Calcolatori d'imposta persone fisiche (Reddito e sostanza; Prestazioni in capitale provenienti dalla previdenza)",
        url: "https://www4.ti.ch/dfe/dc/sportello/calcolatori-dimposta",
        retrieved: "29.11.2026",
        year: 2026,
    },
    Source {
        canton: "VS",
        name: "Steuerrechner Kanton Wallis (Natürliche Person; Kapitalleistung)",
        url: "https://taxcalculator.apps.vs.ch/",
        retrieved: "29.11.2026",
        year: 2026,
    },
    Source {
        canton: "ZG",
        name: "Steuerrechner Kanton Zug (Einkommens- und Vermögenssteuern; Kapitalabfindungen aus Vorsorge)",
        url: "https://steuern.zg.ch/private/calculator",
        retrieved: "29.11.2026",
        year: 2026,
    },
    Source {
        canton: "AG",
        name: "Steuerberechnungen Kanton Aargau (ordentliche Steuern natürliche Personen; Jahressteuer zum Vorsorgetarif)",
        url: "https://www.ag.ch/de/themen/steuern-finanzen/steuern/steuern-berechnen/steuerkalkulator",
        retrieved: "29.11.2026",
        year: 2026,
    },
    Source {
        canton: "SG",
        name: "Steuerkalkulator Kanton St.Gallen (Privatperson; Vorsorgeleistung)",
        url: "https://www.sg.ch/steuern-finanzen/steuern/steuerkalkulator.html",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "GR",
        name: "Steuern berechnen Kanton Graubünden (Einkommens- und Vermögenssteuer; Kapitalleistung aus Vorsorge)",
        url: "https://www.gr.ch/DE/institutionen/verwaltung/dfg/stv/berechnen/Seiten/einkommens_und_vermoegenssteuer.aspx",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "LU",
        name: "Steuerkalkulatoren Kanton Luzern (Einkommens- und Vermögenssteuern; Kapitalleistungen aus Vorsorge)",
        url: "https://steuern.lu.ch/steuererklaerung/kalkulatoren/kalkulatoren_natuerliche_personen",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "NW",
        name: "Steuerrechner Einkommen & Vermögen; Steuerrechner Kapitalleistungen aus Vorsorge (Steuerverwaltung Nidwalden)",
        url: "https://www.steuern-nw.ch/services/steuerrechner-einkommen-vermoegen/",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "SZ",
        name: "Steuerrechner Einkommen und Vermögen; Steuerkalkulator für Kapitalleistungen (Kantonale Steuerverwaltung Schwyz)",
        url: "https://www.sz.ch/finanzdepartement/steuerverwaltung/privatpersonen/steuerrechnung/steuerkalkulator-natuerliche-personen.html",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "BS",
        name: "Steuerrechner Kanton Basel-Stadt (Steuerberechnung für natürliche Personen, detaillierte Steuerberechnung)",
        url: "https://www.bs.ch/apps/steuerrechner",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "AI",
        name: "Steuerkalkulator für natürliche Personen; Steuerkalkulator Kapitalabfindung (Steuerverwaltung Appenzell I.Rh.)",
        url: "https://taxcalc.ai.ch/np/EingabeNP.php",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "TG",
        name: "Steuerkalkulatoren Kanton Thurgau (Einkommens- und Vermögenssteuern; Kapitalleistungen aus Vorsorge)",
        url: "https://steuerverwaltung.tg.ch/hilfsmittel/steuerkalkulatoren.html/2947",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "GE",
        name: "Simulation fiscale ICC/IFD Etat de Genève («Calculer mes impôts et modifier mes acomptes»)",
        url: "https://ge.ch/afcaelp1dmapublic/2026",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "VD",
        name: "Calculette impôts Etat de Vaud («Calculer mes impôts»)",
        url: "https://www.vd.ch/etat-droit-finances/impots/impots-pour-les-individus/calculer-mes-impots",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "NE",
        name: "Calcul de l'impôt direct - Personnes physiques (Service des contributions Neuchâtel)",
        url: "https://sccoonlinecalculatorpp.ne.ch/",
        retrieved: "30.11.2026",
        year: 2026,
    },
    Source {
        canton: "JU",
        name: "Guichet virtuel Jura, Calculez vos impôts (personnes physiques; prestations en capital)",
        url: "https://guichet.jura.ch/ExternalServices/TaxCalculator_v2/calculator.aspx",
        retrieved: "30.11.2026",
        year: 2026,
    },
];

/// Cantons without a usable calculator of their own, with the reason (AK4). Filled while the cases are collected.
const WITHOUT_CALCULATOR: &[(&str, &str)] = &[
    (
        "BE",
        "The tax administration links to the calculator of the ESTV for income, wealth and lump sums (sv.fin.be.ch, \
     «Steuern berechnen», 30.11.2026); the ESTV calculator is not used (#283/AK2). «check-english: allow»",
    ),
    (
        "SO",
        "The canton replaced its calculator by the one of the ESTV at the turn of 2024/2025 (so.ch, newsletter of the \
     tax office 01/2025, 30.11.2026); the ESTV calculator is not used (#283/AK2).",
    ),
    (
        "BL",
        "The tax administration links to the calculator of the ESTV for income, wealth and lump sums of private \
     persons (baselland.ch, «Steuerrechner», 30.11.2026); the ESTV calculator is not used (#283/AK2).",
    ),
    (
        "FR",
        "No online calculator: the tax administration offers only a guide to the calculation (fr.ch, «Le calcul des \
     impôts sur le revenu et/ou la fortune», PDF 2019, 30.11.2026). «check-english: allow»",
    ),
    (
        "AR",
        "The page of the canton for the calculation links to the calculator of the ESTV for income, wealth and lump \
     sums (ar.ch, «Steuerberechnungen/Steuerfüsse», 30.11.2026); the ESTV calculator is not used (#283/AK2). \
     «check-english: allow»",
    ),
    (
        "GL",
        "The «Steuerkalkulator» of the canton refers private persons to the calculator of the ESTV (gl.ch, \
     30.11.2026); the ESTV calculator is not used (#283/AK2). «check-english: allow»",
    ),
    (
        "OW",
        "The page «Steuerrechner» of the canton links to the calculator of the ESTV for income, wealth and lump sums \
     (ow.ch, 30.11.2026); the ESTV calculator is not used (#283/AK2). «check-english: allow»",
    ),
    (
        "UR",
        "The page of the canton on the tax calculation links only to the calculator of the ESTV (ur.ch, \
     «Natürliche Personen – Steuerberechnung», 30.11.2026); the ESTV calculator is not used (#283/AK2). \
     «check-english: allow»",
    ),
    (
        "SH",
        "The «eSteuerrechner» of the canton links to the calculator of the ESTV for private persons and lump sums \
     (sh.ch, 30.11.2026); the ESTV calculator is not used (#283/AK2). «check-english: allow»",
    ),
];

/// Known deviation (AK6): parts that VivaPlan does not model, with the reason: canton, household, income (true) or
/// wealth, reason. These parts are not compared.
const NOT_COMPARED: &[(&str, Kind, bool, &str)] = &[(
    "VD",
    Kind::EmployedMarriedTwoChildren,
    true,
    "family quotient: 0.5 per child (VivaPlan knows no children)",
)];

/// Cantons whose calculator offers lump sums only in a form that cannot be used here, with the reason (open, AK2).
const LUMP_SUMS_OPEN: &[(&str, &str)] = &[(
    "GE",
    "only a calculator as Excel file to download (ge.ch, «Calculer l'impôt sur une prestation en capital»)",
)];

/// Federal taxable income where the calculator takes gross values and applies the federal deductions itself
/// (married couples, children): canton, household, federal taxable income shown by the calculator.
const FEDERAL_TAXABLE: &[(&str, Kind, f64)] = &[
    ("GE", Kind::RetiredMarried, 87_200.0),
    ("GE", Kind::EmployedMarriedTwoChildren, 160_996.0),
    ("BS", Kind::RetiredSingle, 78_176.0),
    ("BS", Kind::RetiredMarried, 125_226.0),
    ("BS", Kind::EmployedSingle, 128_176.0),
    ("BS", Kind::EmployedMarriedTwoChildren, 188_226.0),
    ("BS", Kind::ChurchSingle, 98_176.0),
];

/// Cantons whose calculator shows canton, municipality and church only together: the test compares the sum (AK3).
const COMBINED: &[&str] = &["SG", "TG", "BS"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    RetiredSingle,
    RetiredMarried,
    EmployedSingle,
    EmployedMarriedTwoChildren,
    ChurchSingle,
}

impl Kind {
    fn married(self) -> bool {
        matches!(self, Kind::RetiredMarried | Kind::EmployedMarriedTwoChildren)
    }

    fn children(self) -> f64 {
        if self == Kind::EmployedMarriedTwoChildren {
            2.0
        } else {
            0.0
        }
    }

    /// Taxable income and wealth of the household.
    fn amounts(self) -> (f64, f64) {
        match self {
            Kind::RetiredSingle => (60_000.0, 400_000.0),
            Kind::RetiredMarried => (90_000.0, 900_000.0),
            Kind::EmployedSingle => (110_000.0, 150_000.0),
            Kind::EmployedMarriedTwoChildren => (150_000.0, 300_000.0),
            Kind::ChurchSingle => (80_000.0, 200_000.0),
        }
    }
}

/// Income and wealth tax of one case as shown by the calculator, in francs.
struct Case {
    canton: &'static str,
    bfs: u32,
    /// Municipality as named by the calculator. «check-english: allow»
    municipality: &'static str,
    kind: Kind,
    church: Church,
    federal: f64,
    /// Income tax: canton, municipality, church.
    income: [f64; 3],
    /// Wealth tax: canton, municipality, church.
    wealth: [f64; 3],
}

/// Lump sum from pension savings: sum of canton, municipality, church and federal tax.
struct LumpSum {
    canton: &'static str,
    bfs: u32,
    married: bool,
    amount: f64,
    /// Canton, municipality, church, federal.
    parts: [f64; 4],
}

// Zurich (BFS 261): the calculator shows the simple tax of income and of wealth; the parts are simple tax × multiplier
// (canton 95 %, municipality 119 %, Reformed church 10 %). Personal tax (24 per person) is not part of the income tax.
// Children: the cantonal calculator on taxable income has no field for them.
// Ticino (Lugano, BFS 5192): canton 100 %, municipality 80 %; Ticino levies no church tax through the canton.
// Valais (Sion, BFS 6266, index 176 %, coefficient 1.10): income tax after the reduction for married couples (#297);
// no church tax in the calculator.
// Zug (BFS 1711): simple tax × multiplier as for Zurich (canton 78 %, municipality 52 %, Reformed church 6 %); the
// citizens' community tax (Bürgergemeinde) is 0 for persons without citizenship of Zug. «check-english: allow»
// Aargau (Aarau, BFS 4001): simple tax × multiplier (canton 103 %, municipality 96 %, Reformed church 15 %), without
// the fire service tax.
// Grisons (Chur, BFS 3901): the calculator shows the cantonal tax (92 %) on income and on wealth, the municipal tax
// (88 %) and the church tax (Reformed 14.5 %) of the simple cantonal tax on both together; the parts are split with
// the simple tax (cantonal tax / 0.92). Without the tax of the fraction.
// Lucerne (BFS 1061): simple tax × units (canton 1.45, municipality 1.45, Reformed church 0.25); the personal tax
// (50) is not part of the income tax.
// Nidwalden (Stans, BFS 1509): simple tax × units (canton 2.61, municipality 2.35, Reformed church 0.26) as shown by
// the calculator; the personal tax (50) is not part of the income tax. The calculator (calc.etax.ch, embedded in
// the site of the canton) shows results only in Chrome; in the built-in browser of the app it stays at 0.00.
// Schwyz (BFS 1372): simple tax × units (canton 1.10, municipality 1.75, Reformed church 0.25) as shown by the
// calculator (calc.etax.ch, embedded in sz.ch; results only in Chrome, tax year 2026 chosen instead of the preset
// 2025). Lump sums: the revision 2026 of their taxation is before the Federal Supreme Court; until its decision the
// canton taxes them with the former tariff, as does the calculator.
// Basel-Stadt (Basel, BFS 2701): the calculator takes gross values and applies the deductions itself; the households
// are entered as other income and other assets raised by the deductions of the canton (insurance and social
// deductions, children; wealth allowances), so that the taxable amounts of the canton are those of the households. It
// shows the cantonal tax of the city (canton and municipality in one) in whole francs, compared together; the federal
// tax on its own taxable income (flat rates for travel and professional costs). Church tax: 8 % of the income tax.
// Appenzell I.Rh. (Appenzell, BFS 3101): the calculator takes the taxable amounts and shows the simple tax; the
// parts are simple tax × multiplier (canton 96 %, district Appenzell 16 % and school community Appenzell 40 % together
// as municipality, Reformed church Appenzell 10 %). It has no field for children; its federal tax is without the
// reduction per child (the case holds it with the reduction, as the other calculators show it).
// Thurgau (Frauenfeld, BFS 4566): simple tax × total multiplier of canton, municipality and school 253 % (Reformed
// church included 269 %), compared together; the calculator uses the municipal multipliers of 2025 for 2026.
// Geneva (BFS 6621): the calculator takes gross values; income entered as «autres revenus» without deductions and
// wealth raised by the social deductions, so that the taxable amounts («assiettes ICC») are those of the households.
// Canton: cantonal tax including the 12 % reduction and the additional centime for home care; municipality: share
// and additional centimes of the city. «check-english: allow»
// Neuchâtel (BFS 6458): canton 124 %, municipality 65 %; the income tax of the household with children before the
// reduction for children (shown on the total); the calculator subtracts 251 instead of 263 per child from the
// federal tax. «check-english: allow»
// Jura (Delémont, BFS 6711): the Reformed church tax is 8.1 % of the cantonal tax, split on income and wealth.
// St. Gallen (BFS 3203): canton and municipality (and church) together, multiplier 243 % (Reformed 268 %).
const CASES: &[Case] = &[
    Case {
        canton: "ZH",
        bfs: 261,
        municipality: "Zürich",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [2733.0 * 0.95, 2733.0 * 1.19, 0.0],
        wealth: [198.0 * 0.95, 198.0 * 1.19, 0.0],
    },
    Case {
        canton: "ZH",
        bfs: 261,
        municipality: "Zürich",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [4005.0 * 0.95, 4005.0 * 1.19, 0.0],
        wealth: [665.0 * 0.95, 665.0 * 1.19, 0.0],
    },
    Case {
        canton: "ZH",
        bfs: 261,
        municipality: "Zürich",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [7069.0 * 0.95, 7069.0 * 1.19, 0.0],
        wealth: [34.0 * 0.95, 34.0 * 1.19, 0.0],
    },
    Case {
        canton: "ZH",
        bfs: 261,
        municipality: "Zürich",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [8955.0 * 0.95, 8955.0 * 1.19, 0.0],
        wealth: [69.0 * 0.95, 69.0 * 1.19, 0.0],
    },
    Case {
        canton: "ZH",
        bfs: 261,
        municipality: "Zürich",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [4369.0 * 0.95, 4369.0 * 1.19, 4369.0 * 0.10],
        wealth: [59.0 * 0.95, 59.0 * 1.19, 59.0 * 0.10],
    },
    Case {
        canton: "TI",
        bfs: 5192,
        municipality: "Lugano",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [4063.10, 3250.50, 0.0],
        wealth: [660.00, 528.00, 0.0],
    },
    Case {
        canton: "TI",
        bfs: 5192,
        municipality: "Lugano",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [5275.60, 4220.50, 0.0],
        wealth: [2010.00, 1608.00, 0.0],
    },
    Case {
        canton: "TI",
        bfs: 5192,
        municipality: "Lugano",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [10050.35, 8040.30, 0.0],
        wealth: [0.0, 0.0, 0.0],
    },
    Case {
        canton: "TI",
        bfs: 5192,
        municipality: "Lugano",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [12767.25, 10213.80, 0.0],
        wealth: [410.00, 328.00, 0.0],
    },
    Case {
        canton: "VS",
        bfs: 6266,
        municipality: "Sion",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [3590.80, 3739.75, 0.0],
        wealth: [840.00, 924.00, 0.0],
    },
    Case {
        canton: "VS",
        bfs: 6266,
        municipality: "Sion",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1364.95,
        income: [4696.75, 4536.40, 0.0],
        wealth: [2196.00, 2415.60, 0.0],
    },
    Case {
        canton: "VS",
        bfs: 6266,
        municipality: "Sion",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [10362.00, 9271.65, 0.0],
        wealth: [285.00, 313.50, 0.0],
    },
    Case {
        canton: "VS",
        bfs: 6266,
        municipality: "Sion",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4881.95,
        income: [12814.10, 9132.60, 0.0],
        wealth: [600.00, 660.00, 0.0],
    },
    Case {
        canton: "ZG",
        bfs: 1711,
        municipality: "Zug",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [2551.0 * 0.78, 2551.0 * 0.52, 0.0],
        wealth: [232.05 * 0.78, 232.05 * 0.52, 0.0],
    },
    Case {
        canton: "ZG",
        bfs: 1711,
        municipality: "Zug",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [3446.0 * 0.78, 3446.0 * 0.52, 0.0],
        wealth: [882.25 * 0.78, 882.25 * 0.52, 0.0],
    },
    Case {
        canton: "ZG",
        bfs: 1711,
        municipality: "Zug",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [6634.50 * 0.78, 6634.50 * 0.52, 0.0],
        wealth: [63.75 * 0.78, 63.75 * 0.52, 0.0],
    },
    Case {
        canton: "ZG",
        bfs: 1711,
        municipality: "Zug",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [7061.0 * 0.78, 7061.0 * 0.52, 0.0],
        wealth: [147.0 * 0.78, 147.0 * 0.52, 0.0],
    },
    Case {
        canton: "ZG",
        bfs: 1711,
        municipality: "Zug",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [3930.50 * 0.78, 3930.50 * 0.52, 3930.50 * 0.06],
        wealth: [85.0 * 0.78, 85.0 * 0.52, 85.0 * 0.06],
    },
    Case {
        canton: "AG",
        bfs: 4001,
        municipality: "Aarau",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [3227.0 * 1.03, 3227.0 * 0.96, 0.0],
        wealth: [420.90 * 1.03, 420.90 * 0.96, 0.0],
    },
    Case {
        canton: "AG",
        bfs: 4001,
        municipality: "Aarau",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [3968.0 * 1.03, 3968.0 * 0.96, 0.0],
        wealth: [1215.30 * 1.03, 1215.30 * 0.96, 0.0],
    },
    Case {
        canton: "AG",
        bfs: 4001,
        municipality: "Aarau",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [7888.0 * 1.03, 7888.0 * 0.96, 0.0],
        wealth: [117.90 * 1.03, 117.90 * 0.96, 0.0],
    },
    Case {
        canton: "AG",
        bfs: 4001,
        municipality: "Aarau",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [9126.0 * 1.03, 9126.0 * 0.96, 0.0],
        wealth: [285.10 * 1.03, 285.10 * 0.96, 0.0],
    },
    Case {
        canton: "AG",
        bfs: 4001,
        municipality: "Aarau",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [5038.0 * 1.03, 5038.0 * 0.96, 5038.0 * 0.15],
        wealth: [167.90 * 1.03, 167.90 * 0.96, 167.90 * 0.15],
    },
    Case {
        canton: "SG",
        bfs: 3203,
        municipality: "St. Gallen",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.35,
        income: [8125.90, 0.0, 0.0],
        wealth: [1652.40, 0.0, 0.0],
    },
    Case {
        canton: "SG",
        bfs: 3203,
        municipality: "St. Gallen",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [10419.85, 0.0, 0.0],
        wealth: [3717.90, 0.0, 0.0],
    },
    Case {
        canton: "SG",
        bfs: 3203,
        municipality: "St. Gallen",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [19351.05, 0.0, 0.0],
        wealth: [619.65, 0.0, 0.0],
    },
    Case {
        canton: "SG",
        bfs: 3203,
        municipality: "St. Gallen",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [22941.15, 0.0, 0.0],
        wealth: [1239.30, 0.0, 0.0],
    },
    Case {
        canton: "SG",
        bfs: 3203,
        municipality: "St. Gallen",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [13883.45, 0.0, 0.0],
        wealth: [911.20, 0.0, 0.0],
    },
    Case {
        canton: "GR",
        bfs: 3901,
        municipality: "Chur",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [3447.85, 3447.85 / 0.92 * 0.88, 0.0],
        wealth: [526.35, 526.35 / 0.92 * 0.88, 0.0],
    },
    Case {
        canton: "GR",
        bfs: 3901,
        municipality: "Chur",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [4276.70, 4276.70 / 0.92 * 0.88, 0.0],
        wealth: [1407.60, 1407.60 / 0.92 * 0.88, 0.0],
    },
    Case {
        canton: "GR",
        bfs: 3901,
        municipality: "Chur",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [8330.00, 8330.00 / 0.92 * 0.88, 0.0],
        wealth: [145.45, 145.45 / 0.92 * 0.88, 0.0],
    },
    Case {
        canton: "GR",
        bfs: 3901,
        municipality: "Chur",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [10030.45, 10030.45 / 0.92 * 0.88, 0.0],
        wealth: [357.35, 357.35 / 0.92 * 0.88, 0.0],
    },
    Case {
        canton: "GR",
        bfs: 3901,
        municipality: "Chur",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [5381.85, 5381.85 / 0.92 * 0.88, 5381.85 / 0.92 * 0.145],
        wealth: [212.80, 212.80 / 0.92 * 0.88, 212.80 / 0.92 * 0.145],
    },
    Case {
        canton: "LU",
        bfs: 1061,
        municipality: "Luzern",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [2158.50 * 1.45, 2158.50 * 1.45, 0.0],
        wealth: [300.0 * 1.45, 300.0 * 1.45, 0.0],
    },
    Case {
        canton: "LU",
        bfs: 1061,
        municipality: "Luzern",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [2863.0 * 1.45, 2863.0 * 1.45, 0.0],
        wealth: [675.0 * 1.45, 675.0 * 1.45, 0.0],
    },
    Case {
        canton: "LU",
        bfs: 1061,
        municipality: "Luzern",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [4658.50 * 1.45, 4658.50 * 1.45, 0.0],
        wealth: [112.50 * 1.45, 112.50 * 1.45, 0.0],
    },
    Case {
        canton: "LU",
        bfs: 1061,
        municipality: "Luzern",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [5876.50 * 1.45, 5876.50 * 1.45, 0.0],
        wealth: [225.0 * 1.45, 225.0 * 1.45, 0.0],
    },
    Case {
        canton: "LU",
        bfs: 1061,
        municipality: "Luzern",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [3158.50 * 1.45, 3158.50 * 1.45, 3158.50 * 0.25],
        wealth: [150.0 * 1.45, 150.0 * 1.45, 150.0 * 0.25],
    },
    Case {
        canton: "NW",
        bfs: 1509,
        municipality: "Stans",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [3207.95, 2888.40, 0.0],
        wealth: [261.00, 235.00, 0.0],
    },
    Case {
        canton: "NW",
        bfs: 1509,
        municipality: "Stans",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [4294.90, 3867.05, 0.0],
        wealth: [587.25, 528.75, 0.0],
    },
    Case {
        canton: "NW",
        bfs: 1509,
        municipality: "Stans",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [7197.85, 6480.85, 0.0],
        wealth: [97.90, 88.15, 0.0],
    },
    Case {
        canton: "NW",
        bfs: 1509,
        municipality: "Stans",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [8985.70, 8090.60, 0.0],
        wealth: [195.75, 176.25, 0.0],
    },
    Case {
        canton: "NW",
        bfs: 1509,
        municipality: "Stans",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [4773.95, 4298.40, 475.55],
        wealth: [130.50, 117.50, 13.00],
    },
    Case {
        canton: "SZ",
        bfs: 1372,
        municipality: "Schwyz",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [1866.00, 2969.40, 0.0],
        wealth: [264.00, 420.00, 0.0],
    },
    Case {
        canton: "SZ",
        bfs: 1372,
        municipality: "Schwyz",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [2597.00, 4131.50, 0.0],
        wealth: [594.00, 945.00, 0.0],
    },
    Case {
        canton: "SZ",
        bfs: 1372,
        municipality: "Schwyz",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [4007.00, 6374.90, 0.0],
        wealth: [99.00, 158.00, 0.0],
    },
    Case {
        canton: "SZ",
        bfs: 1372,
        municipality: "Schwyz",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [5082.00, 8084.30, 0.0],
        wealth: [198.00, 315.00, 0.0],
    },
    Case {
        canton: "SZ",
        bfs: 1372,
        municipality: "Schwyz",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [2720.00, 4327.40, 618.20],
        wealth: [132.00, 210.00, 30.00],
    },
    Case {
        canton: "BS",
        bfs: 2701,
        municipality: "Basel",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 1265.0,
        income: [12_600.0, 0.0, 0.0],
        wealth: [2100.0, 0.0, 0.0],
    },
    Case {
        canton: "BS",
        bfs: 2701,
        municipality: "Basel",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 3287.0,
        income: [18_900.0, 0.0, 0.0],
        wealth: [5050.0, 0.0, 0.0],
    },
    Case {
        canton: "BS",
        bfs: 2701,
        municipality: "Basel",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 4961.0,
        income: [23_100.0, 0.0, 0.0],
        wealth: [675.0, 0.0, 0.0],
    },
    Case {
        canton: "BS",
        bfs: 2701,
        municipality: "Basel",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 9820.0,
        income: [31_500.0, 0.0, 0.0],
        wealth: [1350.0, 0.0, 0.0],
    },
    Case {
        canton: "BS",
        bfs: 2701,
        municipality: "Basel",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 2559.0,
        income: [16_800.0, 0.0, 1344.0],
        wealth: [900.0, 0.0, 0.0],
    },
    Case {
        canton: "AI",
        bfs: 3101,
        municipality: "Appenzell",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [3770.0 * 0.96, 3770.0 * 0.56, 3770.0 * 0.0],
        wealth: [600.0 * 0.96, 600.0 * 0.56, 600.0 * 0.0],
    },
    Case {
        canton: "AI",
        bfs: 3101,
        municipality: "Appenzell",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [4990.0 * 0.96, 4990.0 * 0.56, 4990.0 * 0.0],
        wealth: [1350.0 * 0.96, 1350.0 * 0.56, 1350.0 * 0.0],
    },
    Case {
        canton: "AI",
        bfs: 3101,
        municipality: "Appenzell",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [8200.0 * 0.96, 8200.0 * 0.56, 8200.0 * 0.0],
        wealth: [225.0 * 0.96, 225.0 * 0.56, 225.0 * 0.0],
    },
    Case {
        canton: "AI",
        bfs: 3101,
        municipality: "Appenzell",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [10_100.0 * 0.96, 10_100.0 * 0.56, 10_100.0 * 0.0],
        wealth: [450.0 * 0.96, 450.0 * 0.56, 450.0 * 0.0],
    },
    Case {
        canton: "AI",
        bfs: 3101,
        municipality: "Appenzell",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [5500.0 * 0.96, 5500.0 * 0.56, 5500.0 * 0.10],
        wealth: [300.0 * 0.96, 300.0 * 0.56, 300.0 * 0.10],
    },
    Case {
        canton: "TG",
        bfs: 4566,
        municipality: "Frauenfeld",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [2875.0 * 2.53, 0.0, 0.0],
        wealth: [440.0 * 2.53, 0.0, 0.0],
    },
    Case {
        canton: "TG",
        bfs: 4566,
        municipality: "Frauenfeld",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [3650.0 * 2.53, 0.0, 0.0],
        wealth: [990.0 * 2.53, 0.0, 0.0],
    },
    Case {
        canton: "TG",
        bfs: 4566,
        municipality: "Frauenfeld",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [6502.95 * 2.53, 0.0, 0.0],
        wealth: [165.0 * 2.53, 0.0, 0.0],
    },
    Case {
        canton: "TG",
        bfs: 4566,
        municipality: "Frauenfeld",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [7849.95 * 2.53, 0.0, 0.0],
        wealth: [330.0 * 2.53, 0.0, 0.0],
    },
    Case {
        canton: "TG",
        bfs: 4566,
        municipality: "Frauenfeld",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.22,
        income: [4275.0 * 2.69, 0.0, 0.0],
        wealth: [220.0 * 2.69, 0.0, 0.0],
    },
    Case {
        canton: "GE",
        bfs: 6621,
        municipality: "Genève",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [6114.65, 2126.55, 0.0],
        wealth: [1214.45, 360.85, 0.0],
    },
    Case {
        canton: "GE",
        bfs: 6621,
        municipality: "Genève",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1253.00,
        income: [7085.55, 2464.25, 0.0],
        wealth: [3470.10, 1000.20, 0.0],
    },
    Case {
        canton: "GE",
        bfs: 6621,
        municipality: "Genève",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [15169.55, 5275.70, 0.0],
        wealth: [354.40, 107.65, 0.0],
    },
    Case {
        canton: "GE",
        bfs: 6621,
        municipality: "Genève",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 6271.00,
        income: [17408.95, 6054.50, 0.0],
        wealth: [835.45, 250.20, 0.0],
    },
    Case {
        canton: "VD",
        bfs: 5586,
        municipality: "Lausanne",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [6380.35, 3401.40, 0.0],
        wealth: [1205.45, 610.50, 0.0],
    },
    Case {
        canton: "VD",
        bfs: 5586,
        municipality: "Lausanne",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [9024.95, 4811.25, 0.0],
        wealth: [3717.00, 1882.45, 0.0],
    },
    Case {
        canton: "VD",
        bfs: 5586,
        municipality: "Lausanne",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [14557.90, 7760.90, 0.0],
        wealth: [247.30, 125.25, 0.0],
    },
    Case {
        canton: "VD",
        bfs: 5586,
        municipality: "Lausanne",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [15358.05, 8187.45, 0.0],
        wealth: [779.40, 394.75, 0.0],
    },
    Case {
        canton: "NE",
        bfs: 6458,
        municipality: "Neuchâtel",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [6682.05, 3502.70, 0.0],
        wealth: [1612.00, 845.00, 0.0],
    },
    Case {
        canton: "NE",
        bfs: 6458,
        municipality: "Neuchâtel",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [8916.95, 4674.20, 0.0],
        wealth: [3910.70, 2049.95, 0.0],
    },
    Case {
        canton: "NE",
        bfs: 6458,
        municipality: "Neuchâtel",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [15292.10, 8016.05, 0.0],
        wealth: [372.00, 195.00, 0.0],
    },
    Case {
        canton: "NE",
        bfs: 6458,
        municipality: "Neuchâtel",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4906.00,
        income: [18550.20, 9723.90, 0.0],
        wealth: [758.30, 397.50, 0.0],
    },
    Case {
        canton: "JU",
        bfs: 6711,
        municipality: "Delémont",
        kind: Kind::RetiredSingle,
        church: Church::None,
        federal: 671.40,
        income: [5459.35, 3639.55, 0.0],
        wealth: [775.20, 516.80, 0.0],
    },
    Case {
        canton: "JU",
        bfs: 6711,
        municipality: "Delémont",
        kind: Kind::RetiredMarried,
        church: Church::None,
        federal: 1365.00,
        income: [7519.60, 5013.05, 0.0],
        wealth: [2125.80, 1417.20, 0.0],
    },
    Case {
        canton: "JU",
        bfs: 6711,
        municipality: "Delémont",
        kind: Kind::EmployedSingle,
        church: Church::None,
        federal: 3368.55,
        income: [12774.65, 8516.45, 0.0],
        wealth: [240.85, 160.55, 0.0],
    },
    Case {
        canton: "JU",
        bfs: 6711,
        municipality: "Delémont",
        kind: Kind::EmployedMarriedTwoChildren,
        church: Church::None,
        federal: 4882.00,
        income: [15666.90, 10444.60, 0.0],
        wealth: [561.45, 374.30, 0.0],
    },
    Case {
        canton: "JU",
        bfs: 6711,
        municipality: "Delémont",
        kind: Kind::ChurchSingle,
        church: Church::Reformed,
        federal: 1378.20,
        income: [8257.50, 5505.00, 8257.50 * 0.081],
        wealth: [347.70, 231.80, 347.70 * 0.081],
    },
];

const LUMP_SUMS: &[LumpSum] = &[
    LumpSum {
        canton: "ZH",
        bfs: 261,
        married: false,
        amount: 300_000.0,
        parts: [5700.00, 7140.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "ZH",
        bfs: 261,
        married: true,
        amount: 600_000.0,
        parts: [11400.00, 14280.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "TI",
        bfs: 5192,
        married: false,
        amount: 300_000.0,
        parts: [6000.00, 4800.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "TI",
        bfs: 5192,
        married: true,
        amount: 600_000.0,
        parts: [12000.00, 9600.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "VS",
        bfs: 6266,
        married: false,
        amount: 300_000.0,
        parts: [7233.60, 7688.35, 0.0, 5220.65],
    },
    LumpSum {
        canton: "VS",
        bfs: 6266,
        married: true,
        amount: 600_000.0,
        parts: [21907.10, 22953.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "ZG",
        bfs: 1711,
        married: false,
        amount: 300_000.0,
        parts: [5659.30, 3772.85, 0.0, 5220.65],
    },
    LumpSum {
        canton: "ZG",
        bfs: 1711,
        married: true,
        amount: 600_000.0,
        parts: [12819.05, 8546.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "AG",
        bfs: 4001,
        married: false,
        amount: 300_000.0,
        parts: [8498.50, 7921.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "AG",
        bfs: 4001,
        married: true,
        amount: 600_000.0,
        parts: [16998.10, 15842.90, 0.0, 12776.00],
    },
    LumpSum {
        canton: "SG",
        bfs: 3203,
        married: false,
        amount: 300_000.0,
        parts: [16038.00, 0.0, 0.0, 5220.65],
    },
    LumpSum {
        canton: "SG",
        bfs: 3203,
        married: true,
        amount: 600_000.0,
        parts: [29160.00, 0.0, 0.0, 12776.00],
    },
    LumpSum {
        canton: "GR",
        bfs: 3901,
        married: false,
        amount: 300_000.0,
        parts: [4140.00, 3960.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "GR",
        bfs: 3901,
        married: true,
        amount: 600_000.0,
        parts: [8280.00, 7920.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "LU",
        bfs: 1061,
        married: false,
        amount: 300_000.0,
        parts: [5568.00, 5568.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "LU",
        bfs: 1061,
        married: true,
        amount: 600_000.0,
        parts: [11658.00, 11658.00, 0.0, 12776.00],
    },
    LumpSum {
        canton: "NW",
        bfs: 1509,
        married: false,
        amount: 300_000.0,
        parts: [5380.50, 4844.55, 0.0, 5220.65],
    },
    LumpSum {
        canton: "NW",
        bfs: 1509,
        married: true,
        amount: 600_000.0,
        parts: [10761.40, 9689.40, 0.0, 12776.00],
    },
    LumpSum {
        canton: "SZ",
        bfs: 1372,
        married: false,
        amount: 300_000.0,
        parts: [4372.50, 6956.25, 0.0, 5220.65],
    },
    LumpSum {
        canton: "SZ",
        bfs: 1372,
        married: true,
        amount: 600_000.0,
        parts: [9048.60, 14395.50, 0.0, 12776.00],
    },
    LumpSum {
        canton: "BS",
        bfs: 2701,
        married: false,
        amount: 300_000.0,
        parts: [20_750.0, 0.0, 0.0, 5221.0],
    },
    LumpSum {
        canton: "BS",
        bfs: 2701,
        married: true,
        amount: 600_000.0,
        parts: [44_750.0, 0.0, 0.0, 12_776.0],
    },
    LumpSum {
        canton: "AI",
        bfs: 3101,
        married: false,
        amount: 300_000.0,
        parts: [5760.00, 3360.00, 0.0, 5220.65],
    },
    LumpSum {
        canton: "AI",
        bfs: 3101,
        married: true,
        amount: 600_000.0,
        parts: [11_520.00, 6720.00, 0.0, 12_776.00],
    },
    LumpSum {
        canton: "TG",
        bfs: 4566,
        married: false,
        amount: 300_000.0,
        parts: [18216.00, 0.0, 0.0, 5220.65],
    },
    LumpSum {
        canton: "TG",
        bfs: 4566,
        married: true,
        amount: 600_000.0,
        parts: [30360.00, 0.0, 0.0, 12776.00],
    },
    LumpSum {
        canton: "VD",
        bfs: 5586,
        married: false,
        amount: 300_000.0,
        parts: [11264.00, 5704.65, 0.0, 5220.65],
    },
    LumpSum {
        canton: "VD",
        bfs: 5586,
        married: true,
        amount: 600_000.0,
        parts: [23157.60, 11728.20, 0.0, 12776.00],
    },
    LumpSum {
        canton: "NE",
        bfs: 6458,
        married: false,
        amount: 300_000.0,
        parts: [12346.65, 6472.05, 0.0, 5257.20],
    },
    LumpSum {
        canton: "NE",
        bfs: 6458,
        married: true,
        amount: 600_000.0,
        parts: [24704.10, 12949.70, 0.0, 12814.20],
    },
    LumpSum {
        canton: "JU",
        bfs: 6711,
        married: false,
        amount: 300_000.0,
        parts: [12919.05, 8612.70, 0.0, 5220.65],
    },
    LumpSum {
        canton: "JU",
        bfs: 6711,
        married: true,
        amount: 600_000.0,
        parts: [21260.45, 14173.60, 0.0, 12776.00],
    },
];

/// Place of residence with only one part of the tax: the other multipliers by hand set to 0 (`None` = from the data).
fn part(canton: &str, bfs: u32, church: Church, multipliers: [Option<f64>; 3]) -> TaxLocation {
    TaxLocation {
        canton: canton.into(),
        municipality: Some(bfs),
        church,
        multipliers: Some(ManualMultipliers {
            canton: multipliers[0],
            municipal: multipliers[1],
            church: multipliers[2],
        }),
    }
}

/// Social deductions from wealth that the wealth curve of the tax data holds (it is a curve on the wealth before
/// deductions), while the calculators take the taxable wealth: canton, single, married. Cantons with the allowance in
/// the tariff itself (Zurich: StG § 47) are not listed.
const WEALTH_DEDUCTIONS: &[(&str, f64, f64)] = &[
    // LT TI Art. 48 lit. a: deduction for married couples
    ("TI", 0.0, 60_000.0),
    // LF VS Art. 59 Abs. 1 lit. a and b: married couples, single persons without children
    ("VS", 45_000.0, 90_000.0),
    // StG ZG § 44 Abs. 1 and § 45: single persons, married couples (indexed amounts 2026)
    ("ZG", 204_000.0, 408_000.0),
    // StG AG § 54 Abs. 1 lit. a and b: single persons, married couples
    ("AG", 130_000.0, 260_000.0),
    // StG SG Art. 64 Abs. 1 lit. a: 75 000 per taxable person
    ("SG", 75_000.0, 150_000.0),
    // StG GR Art. 63 Abs. 1 lit. a and c (indexed amounts 2026)
    ("GR", 69_000.0, 138_000.0),
    // StG LU § 52 Abs. 1 lit. a and b
    ("LU", 62_500.0, 125_000.0),
    // StG NW Art. 53 Abs. 1 Ziff. 1 and 2
    ("NW", 35_000.0, 70_000.0),
    // StG SZ § 47 Abs. 1 lit. a and b
    ("SZ", 125_000.0, 250_000.0),
    // StG TG § 53 Abs. 1 Ziff. 1 and 2
    ("TG", 100_000.0, 200_000.0),
    // LIPP GE Art. 58 Abs. 1, RCEPF Art. 16 Abs. 1 (indexed 2026)
    ("GE", 87_872.0, 175_743.0),
    ("JU", 28_500.0, 57_000.0),
    // StG BS § 49 Abs. 1 lit. a and b
    ("BS", 75_000.0, 150_000.0),
    // StG AI Art. 45 Abs. 1 lit. a: 50 000 per taxable person
    ("AI", 50_000.0, 100_000.0),
];

/// Wealth before deductions for the taxable wealth of a case.
fn gross_wealth(c: &Case) -> f64 {
    let (_, taxable) = c.kind.amounts();
    let d = WEALTH_DEDUCTIONS
        .iter()
        .find(|d| d.0 == c.canton)
        .map_or(0.0, |d| if c.kind.married() { d.2 } else { d.1 });
    taxable + d
}

/// #354: Supplementary wealth tax of the canton (Geneva) on the wealth before deductions, without multipliers.
fn wealth_supplement(data: &TaxData, c: &Case, wealth: f64) -> f64 {
    let canton = data.canton(c.canton).unwrap();
    canton
        .wealth_supplement
        .as_ref()
        .map_or(0.0, |s| tax::tax(s.get(c.kind.married()), wealth, 1.0))
}

/// Canton, municipality and church alone: `(income tax, wealth tax)` each, and the federal tax. The supplementary
/// wealth tax (#354) belongs to the canton; no multiplier applies to it, so it is taken out of the other two parts.
fn parts(data: &TaxData, c: &Case) -> ([f64; 3], [f64; 3], f64) {
    let (income, _) = c.kind.amounts();
    let wealth = gross_wealth(c);
    let supplement = wealth_supplement(data, c, wealth);
    let only = [
        [None, Some(0.0), Some(0.0)],
        [Some(0.0), None, Some(0.0)],
        [Some(0.0), Some(0.0), None],
    ];
    let mut i = [0.0; 3];
    let mut w = [0.0; 3];
    let mut federal = 0.0;
    for (k, m) in only.iter().enumerate() {
        let r: Resolved = data
            .resolve(&part(c.canton, c.bfs, c.church, *m), c.kind.married())
            .unwrap();
        i[k] = r.income_tax_on(income, 0.0, 1.0);
        w[k] = r.wealth_tax(wealth, 1.0) - if k > 0 { supplement } else { 0.0 };
        let federal_income = FEDERAL_TAXABLE
            .iter()
            .find(|f| f.0 == c.canton && f.1 == c.kind)
            .map_or(income, |f| f.2);
        federal = tax::tax(&r.federal, federal_income, 1.0);
    }
    (i, w, federal)
}

/// Deviation from the reference: relative, or 0 if within 10 francs (small amounts, wealth below the threshold).
fn deviation(mine: f64, want: f64) -> f64 {
    if (mine - want).abs() <= 10.0 {
        0.0
    } else {
        (mine / want - 1.0).abs()
    }
}

/// #293/AK1, AK3: Every case matches the calculator of its canton within ±5 %, federal, canton, municipality and church
/// separately, income and wealth separately.
#[test]
fn issue_293_ak1_ak3_cases_match_the_cantonal_calculators() {
    let data = taxdata::builtin();
    let mut worst: f64 = 0.0;
    let mut worst_at = String::new();
    let mut failures = Vec::new();
    for c in CASES {
        let (i, w, federal) = parts(data, c);
        let what = format!("{} {} {:?}", c.canton, c.municipality, c.kind);
        let want_federal = c.federal + FEDERAL_CHILD_REDUCTION * c.kind.children();
        let child_reduction = CANTON_CHILD_REDUCTIONS
            .iter()
            .find(|r| r.0 == c.canton)
            .map_or(0.0, |r| r.1 * c.kind.children());
        let want_income = [c.income[0] + child_reduction, c.income[1], c.income[2]];
        let skip = |income: bool| {
            NOT_COMPARED
                .iter()
                .any(|n| n.0 == c.canton && n.1 == c.kind && n.2 == income)
        };
        let want_wealth = c.wealth;
        let mut check = |name: &str, mine: f64, want: f64| {
            let d = deviation(mine, want);
            if d > worst {
                worst = d;
                worst_at = format!("{what} {name}: {mine:.2} instead of {want:.2}");
            }
            if d > 0.05 {
                failures.push(format!("{what} {name}: {mine:.2} instead of {want:.2}"));
            }
        };
        check("federal", federal, want_federal);
        if COMBINED.contains(&c.canton) {
            // the calculator shows canton, municipality and church together, in the first part
            let sum = |p: [f64; 3]| p[0] + p[1] + p[2];
            if !skip(true) {
                check("income together", sum(i), sum(want_income));
            }
            if !skip(false) {
                check("wealth together", sum(w), sum(want_wealth));
            }
        } else {
            for (k, name) in ["canton", "municipality", "church"].iter().enumerate() {
                if !skip(true) {
                    check(&format!("income {name}"), i[k], want_income[k]);
                }
                if !skip(false) {
                    check(&format!("wealth {name}"), w[k], want_wealth[k]);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // Regression: measured at most 3.8 % (29.11.2026: Valais, single, wealth 400 000, and Ticino, single, income
    // 60 000, 2.0 %: the tariffs between two grid points of the curve); the others below 2.5 %
    assert!(worst < 0.04, "largest deviation {worst} ({worst_at})");
}

/// #354/AK1, AK2: Geneva levies a supplementary wealth tax by its own tariff without any tax multiplier (LIPP GE
/// Art. 59 Abs. 2, brackets indexed by RCEPF Art. 18 Abs. 2): the supplement matches the amounts shown by the
/// calculator, and the cantonal wealth tax of the four cases matches within ±1 % without any correction of the
/// reference. «check-english: allow»
#[test]
fn issue_354_ak1_ak2_geneva_wealth_supplement_matches_the_calculator() {
    let data = taxdata::builtin();
    assert!(data.canton("GE").unwrap().wealth_supplement.is_some());
    let others: Vec<_> = data
        .cantons
        .iter()
        .filter(|c| c.id != "GE" && c.wealth_supplement.is_some())
        .map(|c| c.id.clone())
        .collect();
    assert!(others.is_empty(), "supplement only in Geneva: {others:?}");
    // supplement shown by the calculator
    let shown = [
        (Kind::RetiredSingle, 36.45),
        (Kind::RetiredMarried, 204.85),
        (Kind::EmployedSingle, 3.00),
        (Kind::EmployedMarriedTwoChildren, 18.65),
    ];
    for (kind, want) in shown {
        let c = CASES.iter().find(|c| c.canton == "GE" && c.kind == kind).unwrap();
        let wealth = gross_wealth(c);
        let supplement = wealth_supplement(data, c, wealth);
        assert!(
            (supplement - want).abs() <= 0.01 * want + 1.0,
            "{kind:?} supplement: {supplement:.2} instead of {want:.2}"
        );
        let (_, w, _) = parts(data, c);
        for (name, mine, want) in [
            ("wealth canton", w[0], c.wealth[0]),
            ("wealth municipality", w[1], c.wealth[1]),
        ] {
            assert!(
                (mine / want - 1.0).abs() <= 0.01,
                "{kind:?} {name}: {mine:.2} instead of {want:.2}"
            );
        }
        // no multiplier applies to the supplement: with all multipliers 0 it is all that is left
        let r = data
            .resolve(
                &part("GE", 6621, Church::None, [Some(0.0), Some(0.0), Some(0.0)]),
                kind.married(),
            )
            .unwrap();
        assert!(
            (r.wealth_tax(wealth, 1.0) - supplement).abs() <= 0.01,
            "{kind:?}: {} ≠ {supplement}",
            r.wealth_tax(wealth, 1.0)
        );
    }
}

/// #356/AK1, AK2: Vaud reduces the cantonal income tax by 5 % in 2026 for every household (LRIPP Art. 4 Abs. 2), not
/// the municipal tax (Art. 2 Abs. 2), the wealth tax or lump sums (LI Art. 49): the cases of the Calculette match
/// within ±1 % without any correction of the reference.
#[test]
fn issue_356_ak1_ak2_vaud_reduction_matches_the_calculette() {
    let data = taxdata::builtin();
    let vd = data.canton("VD").unwrap();
    let rule = vd.income_rebate.canton.as_ref().unwrap();
    assert_eq!((rule.rate, rule.min, rule.max, rule.everyone), (0.05, 0.0, 0.0, true));
    assert!(rule.source.contains("LRIPP Art. 4 Abs. 2"), "{}", rule.source);
    assert!(vd.income_rebate.municipal.is_none(), "not on the municipal tax");
    let kinds = [Kind::RetiredSingle, Kind::RetiredMarried, Kind::EmployedSingle];
    for c in CASES.iter().filter(|c| c.canton == "VD" && kinds.contains(&c.kind)) {
        let (i, w, _) = parts(data, c);
        for (name, mine, want) in [
            ("income canton", i[0], c.income[0]),
            ("income municipality", i[1], c.income[1]),
            ("wealth canton", w[0], c.wealth[0]),
            ("wealth municipality", w[1], c.wealth[1]),
        ] {
            assert!(
                (mine / want - 1.0).abs() <= 0.01,
                "{:?} {name}: {mine:.2} instead of {want:.2}",
                c.kind
            );
        }
        // the reduction is 5 % of the cantonal tax, for single persons as well as married couples
        let r = data
            .resolve(
                &part("VD", 5586, Church::None, [None, Some(0.0), Some(0.0)]),
                c.kind.married(),
            )
            .unwrap();
        let (income, _) = c.kind.amounts();
        let full = tax::tax(&r.cantonal, income, 1.0);
        assert!(
            (full * 0.95 - i[0]).abs() <= 0.01,
            "{:?}: {full} × 0.95 ≠ {}",
            c.kind,
            i[0]
        );
    }
}

/// #355/AK1, AK2: In Jura the church tax is a percentage of the cantonal tax on income and wealth (LREE RSJU 471.1
/// Art. 17 Abs. 1 lit. a): the Reformed case of the Calculette (Delémont, 8.1 %, total 697.00) matches within ±1 %
/// without any correction of the reference; the church multiplier of the tax data is 8.1 % × 2.85.
#[test]
fn issue_355_ak1_ak2_jura_church_tax_on_the_cantonal_tax() {
    let data = taxdata::builtin();
    let delemont = data.municipality(6711).unwrap();
    for m in [&delemont.3, &delemont.4] {
        assert!(
            (m[2] - 0.081 * m[0]).abs() < 1e-9,
            "Reformed: {} ≠ 8.1 % × {}",
            m[2],
            m[0]
        );
    }
    let c = CASES
        .iter()
        .find(|c| c.canton == "JU" && c.church == Church::Reformed)
        .unwrap();
    let (i, w, _) = parts(data, c);
    for (name, mine, want) in [
        ("income church", i[2], c.income[2]),
        ("wealth church", w[2], c.wealth[2]),
        ("church total", i[2] + w[2], 697.00),
    ] {
        assert!(
            (mine / want - 1.0).abs() <= 0.01,
            "{name}: {mine:.2} instead of {want:.2}"
        );
    }
    // lump sums: the church tax is 8.1 % of the cantonal tax on the lump sum as well (an income tax, lit. a)
    let r = |church| {
        data.resolve(&part("JU", 6711, church, [None, Some(0.0), None]), false)
            .unwrap()
    };
    let (with, without) = (r(Church::Reformed), r(Church::None));
    let federal = tax::tax(&data.federal_capital.single, 300_000.0, 1.0);
    let cantonal = tax::tax(&without.capital, 300_000.0, 1.0) - federal;
    let church = tax::tax(&with.capital, 300_000.0, 1.0) - federal - cantonal;
    assert!(
        (church - 0.081 * cantonal).abs() <= 0.01,
        "{church:.2} ≠ 8.1 % × {cantonal:.2}"
    );
}

/// #356: Regression: the reduction of Vaud leaves lump sums from pension savings unchanged (LI Art. 49 is excluded):
/// the tax on a lump sum (capital curve, as in the simulation) matches the Calculette within ±1 %.
#[test]
fn issue_356_vaud_lump_sums_without_reduction() {
    let data = taxdata::builtin();
    for l in LUMP_SUMS.iter().filter(|l| l.canton == "VD") {
        let r = data
            .resolve(
                &TaxLocation {
                    canton: "VD".into(),
                    municipality: Some(l.bfs),
                    church: Church::None,
                    multipliers: None,
                },
                l.married,
            )
            .unwrap();
        assert_eq!(r.rebates.len(), 1, "the income tax has the reduction");
        let mine = tax::tax(&r.capital, l.amount, 1.0);
        let want: f64 = l.parts.iter().sum();
        assert!(
            (mine / want - 1.0).abs() <= 0.01,
            "married={}: {mine:.2} instead of {want:.2}",
            l.married
        );
    }
}

/// #293/AK2, AK3: Lump sums from pension savings, single and married, match the calculator of the canton within ±5 %
/// (sum of all parts).
#[test]
fn issue_293_ak2_lump_sums_match_the_cantonal_calculators() {
    let data = taxdata::builtin();
    let mut worst: f64 = 0.0;
    for l in LUMP_SUMS {
        let r = data
            .resolve(
                &TaxLocation {
                    canton: l.canton.into(),
                    municipality: Some(l.bfs),
                    church: Church::None,
                    multipliers: None,
                },
                l.married,
            )
            .unwrap();
        let mine = tax::tax(&r.capital, l.amount, 1.0);
        let want: f64 = l.parts.iter().sum();
        let d = deviation(mine, want);
        assert!(
            d <= 0.05,
            "{} married={} {}: {mine:.2} instead of {want:.2}",
            l.canton,
            l.married,
            l.amount
        );
        worst = worst.max(d);
    }
    assert!(worst < 0.01, "largest deviation {worst}");
}

/// #293/AK2: Every canton with cases has a church case and a lump sum for single and married persons, unless it levies
/// no church tax through the canton (listed here).
#[test]
fn issue_293_ak2_every_canton_has_church_and_lump_sum_cases() {
    // Geneva: the church tax is voluntary and not part of the calculator
    const NO_CHURCH_TAX: &[&str] = &["TI", "VS", "GE", "VD", "NE"];
    for s in SOURCES {
        let has = |k: Kind| CASES.iter().any(|c| c.canton == s.canton && c.kind == k);
        if !NO_CHURCH_TAX.contains(&s.canton) {
            assert!(has(Kind::ChurchSingle), "{}: church case missing", s.canton);
        }
        if LUMP_SUMS_OPEN.iter().any(|o| o.0 == s.canton) {
            continue;
        }
        for married in [false, true] {
            assert!(
                LUMP_SUMS.iter().any(|l| l.canton == s.canton && l.married == married),
                "{}: lump sum (married={married}) missing",
                s.canton
            );
        }
    }
}

/// #293/AK1, AK4: Every canton with cases has the four households and a source with calculator, address, date and
/// tax year; no case without source; no canton twice; every canton has cases or is listed without calculator.
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "test scenario: one flow with its checks in sequence"
)]
fn issue_293_ak1_ak4_every_case_has_a_source_and_four_households() {
    let data = taxdata::builtin();
    let mut seen = std::collections::BTreeSet::new();
    for s in SOURCES {
        assert!(seen.insert(s.canton), "{} twice", s.canton);
        assert!(data.canton(s.canton).is_some(), "{}", s.canton);
        assert!(!s.name.is_empty() && s.url.starts_with("https://"), "{}", s.canton);
        assert_eq!(s.year, data.year, "{}: tax year", s.canton);
        assert_eq!(s.retrieved.len(), 10, "{}: date dd.mm.yyyy", s.canton);
        for k in [
            Kind::RetiredSingle,
            Kind::RetiredMarried,
            Kind::EmployedSingle,
            Kind::EmployedMarriedTwoChildren,
        ] {
            assert!(
                CASES.iter().any(|c| c.canton == s.canton && c.kind == k),
                "{}: {k:?} missing",
                s.canton
            );
        }
    }
    for c in CASES {
        assert!(seen.contains(c.canton), "{}: case without source", c.canton);
        let m = data.municipality(c.bfs).expect("municipality");
        assert_eq!(m.2, c.canton, "{} {}", c.canton, c.municipality);
    }
    for l in LUMP_SUMS {
        assert!(seen.contains(l.canton), "{}: lump sum without source", l.canton);
    }
    for (canton, reason) in WITHOUT_CALCULATOR {
        assert!(!seen.contains(canton) && !reason.is_empty(), "{canton}");
    }
    // every canton has cases from its calculator or is listed without one, with the reason
    for canton in [
        "ZH", "BE", "LU", "UR", "SZ", "OW", "NW", "GL", "ZG", "FR", "SO", "BS", "BL", "SH", "AR", "AI", "SG", "GR",
        "AG", "TG", "TI", "VD", "VS", "NE", "GE", "JU",
    ] {
        assert!(
            seen.contains(canton) || WITHOUT_CALCULATOR.iter().any(|w| w.0 == canton),
            "{canton}: neither cases nor a reason"
        );
    }
}

/// #293 with #339: Ticino, Lugano, taxable income without wealth, simple cantonal tax (coefficient 100 %) from the
/// calculator of the canton (29.11.2026): `(income, single, married)`. Above about 630 000 married couples pay more
/// than single persons; the calculator of the canton does the same.
const TI_HIGH_INCOMES: [(f64, f64, f64); 3] = [
    (700_000.0, 91_604.10, 92_108.80),
    (1_000_000.0, 133_604.00, 134_507.00),
    (2_000_000.0, 273_604.00, 274_506.00),
];

/// #293 (#339): The simple cantonal tax of Ticino on high incomes matches the calculator of the canton within 0.1 %,
/// married couples above single persons as there.
#[test]
fn issue_293_ticino_high_incomes_as_the_calculator() {
    let data = taxdata::builtin();
    let simple = |married: bool, income: f64| {
        let l = part("TI", 5192, Church::None, [Some(1.0), Some(0.0), Some(0.0)]);
        data.resolve(&l, married).unwrap().income_tax_on(income, 0.0, 1.0)
    };
    for (income, single, married) in TI_HIGH_INCOMES {
        let (s, m) = (simple(false, income), simple(true, income));
        assert!(deviation(s, single) < 0.001, "{income} single: {s} instead of {single}");
        assert!(
            deviation(m, married) < 0.001,
            "{income} married: {m} instead of {married}"
        );
        assert!(m > s, "{income}: married {m} not above single {s}");
    }
}
