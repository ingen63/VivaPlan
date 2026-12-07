//! #422/AK3: doc text, short meaning and the kind of a map in the walk through the schema.

use super::*;
use serde_json::json;

/// #422/AK3: Title and description together, or the one that is there.
#[test]
fn issue_422_ak3_doc_joins_title_and_description() {
    assert_eq!(
        doc(&json!({ "title": "Rate.", "description": "Per year." })),
        "Rate. Per year."
    );
    assert_eq!(doc(&json!({ "title": "Rate." })), "Rate.");
    assert_eq!(doc(&json!({ "description": "Per year." })), "Per year.");
}

/// #422/AK3: Only `#` with digits is an issue reference; the first sentence ends after «p.a.» only at the next one.
#[test]
fn issue_422_ak3_short_keeps_words_that_are_no_issue() {
    assert_eq!(short("Use # and #abc here."), "Use # and #abc here.");
    assert_eq!(short("#218: Rate (#170) per year."), "Rate per year.");
    assert_eq!(short("Rate 3 % p.a. on top. Second sentence."), "Rate 3 % p.a. on top.");
    assert_eq!(
        short("Rate 3 % p.a. and e.g. more. Second."),
        "Rate 3 % p.a. and e.g. more."
    );
}

/// #422/AK3: A meaning of exactly the maximum length stays whole, a longer one is cut at a word and ends with «…».
#[test]
fn issue_422_ak3_short_cuts_after_the_maximum() {
    let exact = format!("{} end", "x".repeat(MEANING_CHARS - 4));
    assert_eq!(exact.chars().count(), MEANING_CHARS);
    assert_eq!(short(&exact), exact);
    let long = format!("{} {} end", "a".repeat(30), "b".repeat(30));
    assert_eq!(short(&long), format!("{}…", "a".repeat(30)));
    let words = "word ".repeat(20);
    let cut = short(&words);
    assert_eq!(cut.chars().count(), 55, "{cut}");
    assert!(cut.ends_with("word…"), "{cut}");
    // One long word has no space to cut at: the maximum length with «…» as its last character.
    let word = short(&"y".repeat(70));
    assert_eq!(word, format!("{}…", "y".repeat(MEANING_CHARS - 1)));
}

/// #422/AK3: A node with an object as `additionalProperties` (a map) is an object, also without a type.
#[test]
fn issue_422_ak3_map_without_type_is_an_object() {
    let root = json!({ "definitions": {} });
    let node = json!({ "additionalProperties": { "type": "number" }, "description": "Amounts by name." });
    let mut out = vec![];
    walk(&root, &[&node], "m", &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!((out[0].path.as_str(), out[0].kind.as_str()), ("m", "object"));
}
