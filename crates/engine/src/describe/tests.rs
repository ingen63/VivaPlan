use super::*;

#[test]
fn issue_219_ak1_short_meaning() {
    assert_eq!(short("#218: Stock share 0..1. More text."), "Stock share 0..1.");
    assert_eq!(
        short("63: Denomination for the church tax."),
        "Denomination for the church tax."
    );
    assert_eq!(short("Value 0.5 = half"), "Value 0.5 = half");
    assert_eq!(
        short("Margin p.a. on SARON (kind `saron`)."),
        "Margin p.a. on SARON (kind `saron`)."
    );
    assert_eq!(short("Share 0..1; #218: also a curve."), "Share 0..1; also a curve.");
    assert_eq!(short("Empty (#170): from the id."), "Empty: from the id.");
    let long = "word ".repeat(40);
    let s = short(&long);
    assert!(s.chars().count() <= MEANING_CHARS && s.ends_with('…'), "{s}");
}

#[test]
fn issue_219_ak1_sections_by_name() {
    for s in Section::ALL {
        assert_eq!(Section::parse(s.name()), Some(s));
    }
    assert_eq!(Section::parse("nothing"), None);
}

/// Lines of code of a source file: without empty lines and comment lines.
fn code_lines(source: &str) -> usize {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

/// #399/AK1: `describe.rs` is split into one module per section under `describe/`; every file has at most about 500
/// lines of code (without tests).
#[test]
fn issue_399_ak1_one_module_per_section_and_files_short() {
    let files = [
        ("describe.rs", include_str!("../describe.rs")),
        ("answer.rs", include_str!("answer.rs")),
        ("units.rs", include_str!("units.rs")),
        ("schema.rs", include_str!("schema.rs")),
        ("sections.rs", include_str!("sections.rs")),
        ("examples.rs", include_str!("examples.rs")),
        ("rules.rs", include_str!("rules.rs")),
        ("recipes.rs", include_str!("recipes.rs")),
    ];
    let has = |name: &str, text: &str| files.iter().any(|(n, s)| *n == name && s.contains(text));
    assert!(has("answer.rs", "pub struct Catalog"));
    assert!(has("units.rs", "pub const UNITS"));
    assert!(has("units.rs", "pub const MEANINGS"));
    assert!(has("schema.rs", "pub fn schema_leaves"));
    assert!(has("sections.rs", "fn metric_blocks"));
    assert!(has("examples.rs", "pub fn examples"));
    assert!(has("examples.rs", "pub const LIMITS"));
    assert!(has("describe.rs", "pub fn describe("));
    for (name, source) in files {
        let lines = code_lines(source);
        assert!(lines <= 500, "{name} has {lines} lines of code");
    }
}

/// #399/AK2: The whole catalog is the sum of its single sections: every section of `describe(None, …)` equals the
/// answer for that section alone (the performance is measured and therefore left out; `fields` alone adds the
/// meanings). Together with the comparison
/// of the output before and after the split (in the issue) and the content tests in `tests/describe.rs`.
#[test]
fn issue_399_ak2_whole_catalog_equals_single_sections() {
    let base = Path::new(".");
    let whole = serde_json::to_value(describe(None, None, base, None, "de")).expect("JSON");
    for s in Section::ALL {
        // #327: rules and recipes, like choices, only when asked for; #445: results as well.
        if matches!(
            s,
            Section::Performance | Section::Choices | Section::Rules | Section::Recipes | Section::Results
        ) {
            continue;
        }
        let single = serde_json::to_value(describe(Some(s), None, base, None, "de")).expect("JSON");
        let (a, b) = (&single[s.name()], &whole[s.name()]);
        if s == Section::Fields {
            // Alone the section carries the meanings (#219); notes, units and groups are the same.
            assert_eq!(a["notes"], b["notes"]);
            assert_eq!(a["units"], b["units"]);
            let keys = |v: &Value| v["groups"].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>());
            assert_eq!(keys(a), keys(b));
            continue;
        }
        assert_eq!(a, b, "section {}", s.name());
    }
}

/// #449/AK15: the results section names the compact format of the AI server: columns, rows and the rounding.
#[test]
fn issue_449_ak15_results_name_the_compact_format() {
    let value = serde_json::to_value(results::result_notes()).expect("JSON");
    let texts: Vec<&str> = value["aiServer"]
        .as_array()
        .expect("aiServer is a list")
        .iter()
        .map(|t| t.as_str().expect("text"))
        .collect();
    assert_eq!(texts.len(), 3);
    let all = texts.join(" ");
    assert!(all.contains("columns"), "{all}");
    assert!(all.contains("rows"), "{all}");
    assert!(all.contains("4 significant digits"), "{all}");
}
