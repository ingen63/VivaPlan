use super::*;
use serde_json::json;

const EXAMPLE: &str = include_str!("../../assets/new.vplan");

// #40: Default values when reading and compact output when writing.
#[test]
fn defaults_when_reading() {
    let mut v: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    v.as_object_mut().unwrap().remove("format");
    let plan = Plan::from_json(&v.to_string()).unwrap();
    assert_eq!(plan.format, FORMAT);

    let b: BootstrapParams = serde_json::from_value(json!({})).unwrap();
    assert_eq!(
        b,
        BootstrapParams {
            paths: 10_000,
            block: 12.0,
            seed: 42
        }
    );
    assert_eq!(BootstrapParams::default(), b);
    let p: ParametricParams = serde_json::from_value(json!({"mu": 0.07, "sigma": 0.15, "df": 6.0})).unwrap();
    assert_eq!((p.paths, p.seed), (10_000, 42));
    let d = ParametricParams::default();
    assert_eq!((d.paths, d.seed), (10_000, 42));
}

#[test]
fn fixed_milestone_is_written_only_when_set() {
    let mut m = Milestone {
        id: "m".into(),
        name: "M".into(),
        kind: MilestoneKind::Date {
            date: YearMonth::new(2030, 1),
        },
        fixed: false,
    };
    assert!(serde_json::to_value(&m).unwrap().get("fixed").is_none());
    m.fixed = true;
    assert_eq!(serde_json::to_value(&m).unwrap()["fixed"], json!(true));
}

#[test]
fn series_constructors() {
    assert_eq!(
        serde_json::to_value(Series::constant(2.5)).unwrap(),
        json!({"mode": "const", "value": 2.5})
    );
    assert_eq!(
        serde_json::to_value(Series::timed(vec![(TimeRef("2030-01".into()), 1.5)])).unwrap(),
        json!({"mode": "timed", "rows": [{"from": "2030-01", "value": 1.5}]})
    );
}

// #124/AK7: A payout by age keeps its kind when saving; the kind «date» (default) is omitted.
#[test]
fn issue_124_ak7_payout_kind_is_saved_only_for_age() {
    let age: Pillar3aPayout = serde_json::from_value(json!({"kind": "age", "years": 61.5})).unwrap();
    let date: Pillar3aPayout = serde_json::from_value(json!({"date": "2040-06"})).unwrap();
    assert_eq!(serde_json::to_value(&age).unwrap()["kind"], json!("age"));
    assert!(serde_json::to_value(&date).unwrap().get("kind").is_none());
}

/// #187/AK2: German names of the fixed milestones as older plans stored them, by id.
#[test]
fn issue_187_ak2_stored_milestone_names() {
    let name = |id: &str| stored_milestone_name(id);
    assert_eq!(name("start").as_deref(), Some(START_NAME));
    assert_eq!(name("end").as_deref(), Some(END_NAME));
    assert_eq!(name("retire").as_deref(), Some(PK_NAME));
    assert_eq!(name("ahv").as_deref(), Some(AHV_NAME));
    assert_eq!(name("retire2"), Some(format!("{PK_NAME} Person 2")));
    assert_eq!(name("ahv2"), Some(format!("{AHV_NAME} Person 2")));
    assert_eq!(name("house"), None);
}

/// #187/AK2: a fixed milestone without a name is the fixed name as a message, any other the name entered.
#[test]
fn issue_187_ak2_name_arg_of_milestones() {
    use crate::message::Arg;
    let ms = |id: &str, name: &str| Milestone {
        id: id.into(),
        name: name.into(),
        kind: MilestoneKind::Date {
            date: YearMonth::new(2040, 1),
        },
        fixed: false,
    };
    assert_eq!(ms("retire", "").name_arg(), Arg::Msg(Box::new(msg!(milestone_retire))));
    assert_eq!(ms("retire", "Frühpension").name_arg(), Arg::Text("Frühpension".into()));
    assert_eq!(ms("house", "Hauskauf").name_arg(), Arg::Text("Hauskauf".into()));
    assert_eq!(ms("house", "").name_arg(), Arg::Text("house".into()));
}

/// Lines of code of a source file: without empty lines and comment lines.
fn code_lines(source: &str) -> usize {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

/// #398/AK1: `model.rs` is split into one module per area under `model/`; every file has at most about 500 lines of
/// code (without tests).
#[test]
fn issue_398_ak1_one_module_per_area_and_files_short() {
    let files = [
        ("model.rs", include_str!("../model.rs")),
        ("household.rs", include_str!("household.rs")),
        ("wealth.rs", include_str!("wealth.rs")),
        ("withdrawal.rs", include_str!("withdrawal.rs")),
        ("taxes.rs", include_str!("taxes.rs")),
        ("real_estate.rs", include_str!("real_estate.rs")),
        ("pillar3a.rs", include_str!("pillar3a.rs")),
    ];
    let has = |name: &str, text: &str| files.iter().any(|(n, s)| *n == name && s.contains(text));
    let items = [
        ("model.rs", "pub struct Plan {"),
        ("model.rs", "pub enum Series {"),
        ("household.rs", "pub struct Household {"),
        ("household.rs", "pub struct Milestone {"),
        ("household.rs", "pub struct PensionFund {"),
        ("wealth.rs", "pub struct Wealth {"),
        ("wealth.rs", "pub struct Returns {"),
        ("withdrawal.rs", "pub struct Withdrawal {"),
        ("withdrawal.rs", "pub enum Strategy {"),
        ("taxes.rs", "pub struct Taxes {"),
        ("taxes.rs", "pub struct PropertyGainTax {"),
        ("real_estate.rs", "pub struct Property {"),
        ("real_estate.rs", "pub struct Mortgage {"),
        ("pillar3a.rs", "pub struct Pillar3aAccount {"),
    ];
    for (name, item) in items {
        assert!(has(name, item), "{item} in {name}");
    }
    assert!(!has("model.rs", "pub struct Taxes {"));
    for (name, source) in files {
        let lines = code_lines(source);
        assert!(lines <= 500, "{name} has {lines} lines of code");
    }
}

/// FNV-1a over a text: a fingerprint of the schema and of written plans.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// #398/AK2: The JSON schema of the plan (`schema_json`, base of `plan_schema`) and the written project files are the
/// same as before the split: fingerprints taken before the split; reading and writing the example plans gives the
/// same bytes as before.
#[test]
fn issue_398_ak2_schema_and_project_files_unchanged() {
    let schema = crate::schema_json();
    let example = Plan::from_json(include_str!("../../assets/example.vplan"))
        .unwrap()
        .to_json();
    let new = Plan::from_json(EXAMPLE).unwrap().to_json();
    let got = [fnv1a(&schema), fnv1a(&example), fnv1a(&new)];
    // #424: the schema knows the index «Schweiz (Pictet)» (`chPictet`) for stocks and bonds again.
    // #323: the strategy «Eigene Regel» (`custom`) with `withdrawal.custom` and the expression tree; the example plans
    // stay the same bytes.
    // #326: the experiment schema knows `simplex`, the search `cma`, `generations`, `maxRuns` and `holdout`.
    // #440: descriptions of `constraints`, `search` and the forms of `objective` in the experiment schema; the
    // project files stay the same bytes.
    // #443: titles and descriptions without issue numbers and Rust references, the title is the first sentence; the
    // structure of the schema and the project files stay the same.
    // #445: the descriptions of the emergency sale and of the cash reserve say «no taxes»; the structure and the
    // project files stay the same.
    assert_eq!(
        got,
        [0xf1bf_7f1f_0df4_40dc, 0x282d_04a2_ac79_bd9a, 0xe945_ed01_b9f8_1ef6],
        "{got:x?}"
    );
    // Writing what was read again gives the same bytes.
    assert_eq!(Plan::from_json(&example).unwrap().to_json(), example);
    assert_eq!(Plan::from_json(&new).unwrap().to_json(), new);
}
