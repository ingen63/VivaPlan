//! #424: The index «Schweiz (Pictet)» (table 3 of the Pictet study, with permission) is bundled again.

use std::path::{Path, PathBuf};

use engine::batch;
use engine::market::{DataSet, Freq};
use engine::model::{BondIndex, Investment, Plan, RegionWeights, StockIndex};
use engine::validate::Severity;
use engine::{api, library, strategy};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn table() -> DataSet {
    let (_, text) = library::BUILTIN
        .iter()
        .find(|(f, _)| *f == library::PICTET_FILE)
        .expect("Pictet is bundled");
    DataSet::parse_csv("Pictet CH", text).unwrap()
}

fn ds(stocks: StockIndex, bonds: BondIndex, lib: Option<&Path>) -> DataSet {
    let s = Investment {
        stocks,
        bonds,
        weights: RegionWeights::default(),
    };
    strategy::dataset(&s, lib).unwrap()
}

/// #424/AK1: The bundled table: 99 years 1926–2024, CHF, annual; the key years as in the publication (values of the
/// file shipped until #90, taken over unchanged; the publication itself is not in the repository).
#[test]
fn issue_424_ak1_bundled_table_with_the_key_years() {
    let t = table();
    assert_eq!(t.freq, Freq::Yearly);
    assert_eq!((t.first.year(), t.last().year(), t.len()), (1926, 2024, 99));
    assert_eq!(t.currency(), Some("CHF"));
    let at = |y: i32| {
        let k = (y - 1926) as usize;
        (t.stocks[k], t.bonds[k], t.inflation[k])
    };
    assert_eq!(at(1926), (0.217, 0.062, -0.035));
    assert_eq!(at(1975), (0.467538, 0.165908, 0.034425));
    assert_eq!(at(2024), (0.0618, 0.053489, 0.006537));
    // Title, source and the note of Pictet are texts with their code (translated by the user interface).
    assert_eq!(t.meta.source.as_ref().unwrap().code(), "series_source_pictet");
    assert!(t.meta.notes.iter().any(|n| n.code() == "series_note_pictet_values"));
    assert!(
        t.meta.notes.iter().all(|n| n.code() != "plain_text"),
        "{:?}",
        t.meta.notes
    );
}

/// #424/AK2: «Schweiz (Pictet)» for stocks and bonds: the values of the table; inflation from the table (FSO) when the
/// stocks are Pictet, otherwise from the source of the stocks; combinations over the common years.
#[test]
fn issue_424_ak2_strategies_with_pictet() {
    let t = table();
    assert_eq!(serde_json::to_value(StockIndex::ChPictet).unwrap(), json!("chPictet"));
    assert_eq!(serde_json::to_value(BondIndex::ChPictet).unwrap(), json!("chPictet"));
    assert_eq!(strategy::stock_name(StockIndex::ChPictet), "Switzerland (Pictet)");
    assert_eq!(strategy::bond_name(BondIndex::ChPictet), "Switzerland (Pictet)");
    let both = ds(StockIndex::ChPictet, BondIndex::ChPictet, None);
    assert_eq!(both.freq, Freq::Yearly);
    assert_eq!((both.first.year(), both.last().year()), (1926, 2024));
    assert_eq!(
        (&both.stocks, &both.bonds, &both.inflation),
        (&t.stocks, &t.bonds, &t.inflation)
    );
    // Pictet stocks with US bonds: common years, inflation from Pictet
    let usa = ds(StockIndex::ChPictet, BondIndex::Usa, None);
    assert_eq!((usa.first.year(), usa.last().year()), (1926, 2024));
    assert_eq!(usa.inflation, t.inflation);
    // World (JST) with Pictet bonds: 1926–2020, bonds from Pictet, inflation not from Pictet
    let world = ds(StockIndex::WorldJst, BondIndex::ChPictet, None);
    assert_eq!((world.first.year(), world.last().year()), (1926, 2020));
    assert_eq!(world.bonds[..], t.bonds[..world.len()]);
    assert!(world
        .meta
        .notes
        .iter()
        .all(|n| n.code() != "series_note_pictet_inflation"));
}

/// #424: The strategy computes with the bundled table, never with a copy in the data library: a changed old copy
/// stays untouched and has no effect.
#[test]
fn issue_424_strategy_ignores_a_copy_in_the_library() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(
        tmp.path().join(library::PICTET_FILE),
        "Years,Stocks,Bonds,Inflation\n1926,0.5,0.5,0.5\n1927,0.5,0.5,0.5\n",
    )
    .unwrap();
    let with_copy = ds(StockIndex::ChPictet, BondIndex::ChPictet, Some(tmp.path()));
    assert_eq!(with_copy.stocks, table().stocks);
}

/// #424/AK3: The info of the strategy (popup) names the source and the note of Pictet; QUELLEN.md, the help and the
/// user interface hold the text of the permission.
#[test]
fn issue_424_ak3_source_and_note_in_the_info_and_the_documents() {
    let r = format!("{}{}", strategy::PREFIX, json!({ "stocks": "chPictet", "bonds": "ch" }));
    let i = api::series_info(&r, Path::new("."), None, 1950).unwrap();
    let source = i.source.unwrap();
    assert!(
        source.contains(
            "Pictet Wealth Management, Die langfristige Performance von Schweizer Aktien und Obligationen (1926–2024)"
        ),
        "{source}"
    );
    assert!(i.notes.iter().any(|n| n.code() == "series_note_pictet_values"));
    let sentence = "Quelle: Pictet Wealth Management, Die langfristige Performance von Schweizer Aktien und Obligationen (1926–2024).";
    for file in [
        "crates/engine/data/QUELLEN.md",
        "crates/app/ui/hilfe/de/20-renditen.md",
        "crates/app/ui/i18n/de.json",
    ] {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        assert!(text.contains(sentence), "{file}");
    }
    // Without Pictet no note of Pictet
    let r = format!("{}{}", strategy::PREFIX, json!({ "stocks": "chJst", "bonds": "ch" }));
    let i = api::series_info(&r, Path::new("."), None, 1950).unwrap();
    assert!(i.notes.iter().all(|n| !n.contains("Pictet")));
}

/// #424/AK3 (change of 8.12.2026): Pictet wants the source only. The disclaimer appears nowhere: not in the info of
/// the series, the bundled table, `QUELLEN.md`, the help or the texts of the user interface, in no language.
#[test]
fn issue_424_ak3_source_without_the_disclaimer() {
    let r = format!(
        "{}{}",
        strategy::PREFIX,
        json!({ "stocks": "chPictet", "bonds": "chPictet" })
    );
    let i = api::series_info(&r, Path::new("."), None, 1950).unwrap();
    let mut texts: Vec<String> = vec![i.source.map(|s| s.to_string()).unwrap_or_default()];
    texts.extend(i.notes.iter().map(|n| n.to_string()));
    texts.push(include_str!("../data/Pictet CH.csv").to_string());
    for file in ["crates/engine/data/QUELLEN.md", "README.md", "docs/BESCHREIBUNG.md"] {
        texts.push(std::fs::read_to_string(root().join(file)).unwrap());
    }
    for lang in ["de", "en", "fr", "it"] {
        for file in [
            format!("crates/app/ui/hilfe/{lang}/20-renditen.md"),
            format!("crates/app/ui/i18n/{lang}.json"),
        ] {
            texts.push(std::fs::read_to_string(root().join(file)).unwrap());
        }
    }
    let disclaimers = [
        "keine Verantwortung",
        "no responsibility",
        "décline toute responsabilité",
        "declina ogni responsabilità",
    ];
    for text in &texts {
        for d in disclaimers {
            assert!(!text.contains(d), "{d}: {}", &text[..text.len().min(80)]);
        }
    }
}

fn plan(stocks: &str, bonds: &str, source: &str) -> Value {
    let mut v: Value = serde_json::from_str(include_str!("../assets/example.vplan")).unwrap();
    v["returns"]["strategy"] = json!({ "stocks": stocks, "bonds": bonds });
    v["returns"]["source"] = json!(source);
    v["returns"]["bootstrap"] = json!({ "paths": 30, "block": 12, "seed": 1 });
    v
}

fn end_totals(v: &Value) -> Vec<f64> {
    let plan: Plan = serde_json::from_value(v.clone()).unwrap();
    let sim = engine::sim::Simulator::new(&plan).unwrap();
    let data = batch::load_series(&plan, Path::new("."), None).unwrap();
    let paths = batch::market_paths(&plan, &sim, data.as_ref()).unwrap();
    batch::run_all(&sim, &paths)
        .iter()
        .map(|r| r.summary.end_total)
        .collect()
}

/// #424/AK5: Simulation (historical from a start point), all historical start points and Monte Carlo (historical,
/// bootstrap) compute with Pictet; the plan reaches beyond 2024 and is continued as with the other series.
#[test]
fn issue_424_ak5_simulation_and_monte_carlo_with_pictet() {
    for (stocks, bonds) in [("chPictet", "chPictet"), ("chPictet", "chShort"), ("sp500", "chPictet")] {
        for source in ["historical", "rolling", "bootstrap"] {
            let v = plan(stocks, bonds, source);
            let errors = api::validate(&v).into_iter().filter(|i| i.severity == Severity::Error);
            assert_eq!(errors.count(), 0, "{stocks}/{bonds}/{source}");
            let totals = end_totals(&v);
            assert!(!totals.is_empty(), "{stocks}/{bonds}/{source}");
            assert!(totals.iter().all(|t| t.is_finite()), "{stocks}/{bonds}/{source}");
        }
    }
    // Pictet gives other results than Switzerland (JST) with the same plan
    assert_ne!(
        end_totals(&plan("chPictet", "chPictet", "bootstrap")),
        end_totals(&plan("chJst", "ch", "bootstrap"))
    );
}
