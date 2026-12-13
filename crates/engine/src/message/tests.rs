use super::*;

#[test]
fn issue_171_render_formats() {
    let params: Params = vec![
        ("n", arg(&3)),
        ("x", arg(&1234567.5)),
        ("r", arg(&0.0425)),
        ("m", arg("2031-07")),
        ("s", arg("Anna")),
        ("l", arg(&["A", "B"])),
        ("f", arg(&65.5)),
        ("neg", arg(&-2500.4)),
        ("nested", arg(&msg!(cancelled))),
    ];
    let t = "{n} {x:int} {x:fix0} {r:pct1} {r:pct2} {r:pct0} {m:ym} {s} {l} {f} {neg:int} {nested} {missing_fmt:}";
    assert_eq!(
        render(t, &params),
        "3 1'234'568 1234568 4.2 4.25 4 07.2031 Anna A, B 65.5 -2'500 Cancelled {missing_fmt:}"
    );
    // Braces that are no placeholder stay.
    assert_eq!(render("{ a } {", &params), "{ a } {");
}

/// #187/AK1: formats `fix1` and `fix2` round to one and two decimals (not the plain number).
#[test]
fn issue_187_ak1_fixed_decimals() {
    let params: Params = vec![("x", arg(&1234.5678))];
    assert_eq!(render("{x:fix1} {x:fix2} {x}", &params), "1234.6 1234.57 1234.5678");
}

/// #187/AK1: messages are equal only with equal code and equal parameters; comparison with texts and the
/// conversion to a string use the rendered text.
#[test]
fn issue_187_ak1_equality_text_and_parameters() {
    assert_eq!(msg!(person_n, n = 1), msg!(person_n, n = 1));
    assert_ne!(msg!(person_n, n = 1), msg!(person_n, n = 2));
    assert_ne!(msg!(cancelled), msg!(plain_text, text = "Cancelled"));
    let m = msg!(cancelled);
    assert!(m == "Cancelled");
    assert!(m != "Nope");
    let (same, other) = (String::from("Cancelled"), String::from("Nope"));
    assert!(m == same);
    assert!(m != other);
    assert_eq!(String::from(msg!(cancelled)), "Cancelled");
    let m = Message::new(Code::person_n, vec![("a", Arg::Int(1)), ("n", Arg::Int(2))]);
    assert_eq!(m.param("n"), Some(&Arg::Int(2)));
    assert_eq!(m.param("a"), Some(&Arg::Int(1)));
    assert_eq!(m.param("x"), None);
    assert_eq!(arg(&true), Arg::Bool(true));
    assert_eq!(arg(&false), Arg::Bool(false));
}

#[test]
fn issue_171_message_serializes_code_params_text() {
    let m = msg!(cancelled);
    assert_eq!(
        serde_json::to_value(&m).unwrap(),
        serde_json::json!({ "code": "cancelled", "params": {}, "text": "Cancelled" })
    );
    assert_eq!(m, "Cancelled");
    assert_eq!(m.to_string(), "Cancelled");
    assert_eq!(Code::parse("cancelled"), Some(Code::cancelled));
    assert_eq!(Code::parse("nope"), None);
}

/// #171/AK3: The examples of all codes for the test of the user interface (`e2e/unit/engine-messages.json`:
/// code, English template, parameters, text). A new code changes the file: write it again with
/// `MESSAGES_UPDATE=1 cargo nextest run -p vivaplan-engine -E 'test(issue_171_ak3)'`.
#[test]
fn issue_171_ak3_examples_file_is_current() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../e2e/unit/engine-messages.json");
    let examples: Vec<serde_json::Value> = Code::ALL
            .iter()
            .map(|&c| {
                let m = example(c);
                serde_json::json!({ "code": c.as_str(), "template": c.template(), "params": params_json(m.args()), "text": m.text() })
            })
            .collect();
    let now = serde_json::to_string_pretty(&examples).unwrap() + "\n";
    if std::env::var("MESSAGES_UPDATE").is_ok() {
        std::fs::write(&file, &now).unwrap();
    }
    let saved = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(
        saved == now,
        "e2e/unit/engine-messages.json is outdated: write it again with MESSAGES_UPDATE=1"
    );
}

/// #182/AK5: the English templates corrected in the review of the translations (the same text as `en.json`).
#[test]
fn issue_182_ak5_english_templates_follow_the_review() {
    let cases = [
        (Code::event_amortization_direct, "directly instead of via pillar 3a"),
        (Code::import_chf_ends, "series ends in {month:ym}"),
        (Code::import_chf_ends, "do not extend further"),
        (Code::index_world_custom, "World, custom (JST)"),
        (Code::index_world_custom_weights, "World, custom (CH"),
        (Code::note_pillar3a_repay_to_wealth, "goes to liquid wealth"),
        (Code::paths_memory, "for the available memory"),
        (Code::pillar3a_payout_repay_without_indirect, "goes to liquid wealth"),
        (Code::pillar3a_repay_without_indirect, "goes to liquid wealth"),
    ];
    for (code, part) in cases {
        assert!(code.template().contains(part), "{}: {}", code.as_str(), code.template());
    }
    for &c in Code::ALL {
        assert!(!c.template().contains("free wealth"), "{}", c.as_str());
    }
}

/// #171: Codes are unique snake_case words, every template has valid placeholders, and every example renders
/// without a placeholder left.
#[test]
fn issue_171_codes_and_templates_are_valid() {
    let mut seen = std::collections::HashSet::new();
    for &c in Code::ALL {
        let s = c.as_str();
        assert!(seen.insert(s), "{s} twice");
        assert!(
            s.chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'),
            "{s}"
        );
        for (name, format) in placeholders(c.template()) {
            assert!(
                matches!(
                    format,
                    "" | "int" | "fix0" | "fix1" | "fix2" | "pct0" | "pct1" | "pct2" | "ym" | "lines"
                ),
                "{s}: {name}:{format}"
            );
        }
        let text = example(c).text().to_string();
        assert!(
            placeholders(&text).is_empty() || c.template().contains("{missing"),
            "{s}: {text}"
        );
    }
}

#[test]
fn issue_171_nested_message_and_month() {
    let m = msg!(
        milestone_before_start,
        name = msg!(milestone_retire),
        month = YearMonth::new(2031, 7)
    );
    assert_eq!(
        m.text(),
        "“Pension fund payout” (07.2031) is before the simulation start."
    );
    assert_eq!(
        params_json(m.args()),
        serde_json::json!({ "name": { "code": "milestone_retire", "params": {}, "text": "Pension fund payout" }, "month": "2031-07" })
    );
    assert_eq!(render("{x}|{y}", &[("x", Arg::Null), ("y", Arg::Bool(true))]), "|true");
}

/// Lines of code of a source file: without empty lines and comment lines.
fn code_lines(source: &str) -> usize {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

/// #402/AK1: The table of the messages stands in `message/table.rs`; `message.rs` keeps the types, `msg!` and the
/// rendering with at most about 500 lines of code.
#[test]
fn issue_402_ak1_table_in_own_file_and_message_short() {
    let message = include_str!("../message.rs");
    let table = include_str!("table.rs");
    assert!(table.contains("codes! {") && table.contains("macro_rules! codes"));
    assert!(!message.contains("codes! {"));
    assert!(message.contains("macro_rules! msg"));
    let lines = code_lines(message);
    assert!(lines <= 500, "message.rs has {lines} lines of code");
}

/// Position of a number of four or more digits without thousands separator right before « CHF», if any (#442).
fn bare_amount_before_chf(text: &str) -> Option<usize> {
    text.match_indices(" CHF").map(|(i, _)| i).find(|&i| {
        let digits = text[..i].chars().rev().take_while(char::is_ascii_digit).count();
        digits >= 4
    })
}

/// #442/AK5: every message of the engine, rendered with invented amounts in CHF, writes amounts of four or more digits
/// with the thousands separator ', never «2116961 CHF».
#[test]
fn issue_442_ak5_no_amount_without_separator_before_chf() {
    let mut checked = 0;
    for &c in Code::ALL {
        let mut params: Params = vec![];
        for (name, format) in placeholders(c.template()) {
            let v = match (name, format) {
                ("currency", _) => arg("CHF"),
                (_, "int" | "fix0" | "fix1" | "fix2") => arg(&2116961.4),
                (_, "pct0" | "pct1" | "pct2") => arg(&0.0371),
                (_, "ym") => arg("2031-07"),
                _ => arg("Haus"),
            };
            params.push((name, v));
        }
        let text = Message::new(c, params).text().to_string();
        if text.contains(" CHF") {
            checked += 1;
        }
        assert_eq!(bare_amount_before_chf(&text), None, "{}: {text}", c.as_str());
    }
    assert!(checked > 30, "{checked}");
    assert_eq!(bare_amount_before_chf("Sale: 2116961 CHF"), Some(13));
    assert_eq!(bare_amount_before_chf("Sale: 2'116'961 CHF, 422 CHF"), None);
}

/// #442/AK1, AK2: amounts of an event with thousands separator; months, the number of months and shares stay without.
#[test]
fn issue_442_ak2_only_amounts_get_the_separator() {
    let reason = msg!(
        reason_emergency_reserve,
        months = 1200,
        liquid = 2116961.4,
        available = 1234.5,
        gap = 4000.0,
        currency = "CHF"
    );
    assert_eq!(
        reason.text(),
        "Emergency sale threshold of 1200 months undercut: liquid wealth of 2'116'961 CHF covers only 1234.5 months \
         of uncovered spending (4'000 CHF / month)"
    );
    let period = msg!(
        event_mortgage_period,
        name = "Haus",
        tranche = "",
        rate = 0.02,
        origin = "fixed rate",
        amount = 1200000.0,
        currency = "CHF"
    );
    assert_eq!(
        period.text(),
        "New mortgage period Haus: 2.00 % (fixed rate), 1'200'000 CHF"
    );
}
