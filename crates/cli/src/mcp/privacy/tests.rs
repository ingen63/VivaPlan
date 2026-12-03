use super::*;
use serde_json::json;

fn plan() -> Value {
    json!({
        "project": { "name": "Plan Hans Muster" },
        "household": { "persons": [ { "id": "A", "name": "Hans Muster" }, { "id": "B", "name": "Eva" } ] },
        "partner": { "name": "Eva Beispiel" },
        "flows": { "extras": [ { "label": "Boot", "date": "2030-01" } ] },
        "milestones": [ { "id": "start", "name": "" }, { "id": "x", "name": "Umzug Tessin" } ],
        "realestate": { "properties": [ { "name": "Chalet", "mortgage": { "tranches": [ { "name": "Festhypothek UBS" } ] } } ] }
    })
}

/// #210/AK5: Each free text is replaced at its place by a neutral label; empty names stay empty.
#[test]
fn issue_210_ak5_neutral_labels_in_the_plan() {
    let n = neutral_plan(&plan());
    assert_eq!(n["project"]["name"], "Plan");
    assert_eq!(n["household"]["persons"][0]["name"], "Person 1");
    assert_eq!(n["household"]["persons"][1]["name"], "Person 2");
    assert_eq!(n["partner"]["name"], "Person 2");
    assert_eq!(n["flows"]["extras"][0]["label"], "Expense 1");
    assert_eq!(n["milestones"][0]["name"], "");
    assert_eq!(n["milestones"][1]["name"], "Milestone 2");
    assert_eq!(n["realestate"]["properties"][0]["name"], "Property 1");
    assert_eq!(
        n["realestate"]["properties"][0]["mortgage"]["tranches"][0]["name"],
        "Tranche 1"
    );
    assert!(!n.to_string().contains("Muster"));
}

/// #210/AK5: Names in messages are replaced as whole words, also the first or last name alone; paths become file names.
#[test]
fn issue_210_ak5_names_and_paths_in_texts() {
    let mut r = Redactor::new(Some(PathBuf::from("/Users/hans")));
    r.add_plan(&plan());
    r.add_file(Path::new("/Users/hans/Pläne/rente.vplan"));
    assert_eq!(
        r.text("Hans Muster: Rente ab 2030; Muster zahlt; Hansruedi bleibt"),
        "Person 1: Rente ab 2030; Person 1 zahlt; Hansruedi bleibt"
    );
    assert_eq!(
        r.text("Chalet verkauft (Festhypothek UBS)"),
        "Property 1 verkauft (Tranche 1)"
    );
    assert_eq!(
        r.text("File /Users/hans/Pläne/rente.vplan not found"),
        "File rente.vplan not found"
    );
    assert_eq!(r.text("in /Users/hans/Pläne/other.vplan"), "in other.vplan");
    assert_eq!(r.text("in /Users/hans/Desktop/x.csv"), "in ~/Desktop/x.csv");
    let mut v = json!({ "a": ["C:\\Users\\hans\\x.csv", "/opt/data/y.csv", "Eva Beispiel"], "b": 3 });
    r.value(&mut v);
    assert_eq!(v, json!({ "a": ["x.csv", "y.csv", "Person 2"], "b": 3 }));
}

/// #210/AK5: A Windows folder is removed from texts with `\` and with `/` as separator.
#[test]
fn issue_210_ak5_windows_folder_with_both_separators() {
    let mut r = Redactor::new(None);
    r.add_dir(Path::new("C:\\Users\\hans\\Pläne"));
    assert_eq!(r.text("in C:\\Users\\hans\\Pläne\\a.csv"), "in a.csv");
    assert_eq!(r.text("in C:\\Users\\hans\\Pläne/a.csv"), "in a.csv");
}

/// #210/AK5: Without plans and home folder nothing changes.
#[test]
fn issue_210_ak5_nothing_to_replace() {
    let r = Redactor::new(None);
    assert_eq!(r.text("Plan 1 lasts"), "Plan 1 lasts");
    assert_eq!(replace_word("aXa", "X", "Y"), "aXa");
    assert_eq!(replace_word("X a X", "X", "Y"), "Y a Y");
}

/// #405/AK2: Only the fields named «name» or «label» are free texts (a changed value there keeps its raw values).
/// Breaks if `is_free_text` always answers the same or looks at the wrong key.
#[test]
fn issue_405_ak2_free_text_is_decided_by_the_last_key() {
    assert!(is_free_text("flows.extras.0.label"));
    assert!(is_free_text("project.name"));
    assert!(is_free_text("name"));
    assert!(!is_free_text("flows.extras.0.amount"));
    assert!(!is_free_text("name.first_year"));
}

/// #405/AK2: The entry name is the one of the innermost named list entry above the field, never the entry itself.
/// Breaks with a wrong index arithmetic or when an unnamed inner entry hides the outer one.
#[test]
fn issue_405_ak2_entry_name_of_the_innermost_named_entry() {
    let p = plan();
    assert_eq!(entry_name(&p, "flows.extras.0.amount").as_deref(), Some("Boot"));
    assert_eq!(entry_name(&p, "flows.extras.0"), None);
    assert_eq!(entry_name(&p, "project.name"), None);
    assert_eq!(entry_name(&p, "milestones.0.date"), None);
    assert_eq!(
        entry_name(&p, "realestate.properties.0.mortgage.tranches.0.rate").as_deref(),
        Some("Festhypothek UBS")
    );
    let mut q = plan();
    q["realestate"]["properties"][0]["mortgage"]["tranches"][0]["name"] = json!("");
    assert_eq!(
        entry_name(&q, "realestate.properties.0.mortgage.tranches.0.rate").as_deref(),
        Some("Chalet")
    );
}
