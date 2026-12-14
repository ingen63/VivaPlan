use super::*;
use serde_json::json;

/// Every field path `field_label` knows a label for: the inputs of the app (a course also with a row), the other
/// inputs, the fields the app does not show and the own rule.
fn labelled_paths() -> Vec<String> {
    let mut paths = vec![];
    for (pattern, _, course) in inputs() {
        let path = match pattern.split_first() {
            Some((first, rest)) if first == "*" => format!("a.b.{}", rest.join(".")),
            _ => pattern.join("."),
        }
        .replace('*', "0");
        if *course {
            paths.push(format!("{path}.rows.0.value"));
        }
        paths.push(path);
    }
    paths.extend(OTHER_INPUTS.iter().map(|(p, _)| p.replace('*', "0")));
    paths.extend(crate::hidden::HIDDEN.iter().map(|h| h.path.replace('*', "0")));
    paths.extend(
        [
            "withdrawal.custom",
            "withdrawal.custom.params.x",
            "withdrawal.custom.budget",
            "withdrawal.custom.memory",
        ]
        .map(str::to_string),
    );
    paths
}

/// A plan with the simulation start on `start` (a milestone with a date).
fn plan_starting(start: &str) -> Value {
    json!({ "milestones": [{ "id": "start", "kind": "date", "date": start }] })
}

/// #433/AK2: no label `field_label` can give contains a placeholder in braces, in any language, with or without a
/// plan.
#[test]
fn issue_433_ak2_no_placeholder_in_any_label() {
    let plans = [Value::Null, plan_starting("2031-04"), crate::api::example_plan()];
    let paths = labelled_paths();
    let mut checked = 0;
    for language in crate::choices::LANGUAGES {
        for path in &paths {
            for plan in &plans {
                let Some(label) = plan_field_label(language, plan, path) else {
                    continue;
                };
                assert!(!label.contains(['{', '}']), "{language}: {path}: {label}");
                checked += 1;
            }
        }
    }
    assert!(checked > 400, "only {checked} labels");
}

/// #433/AK1, AK3: the labels with the simulation start name it as MM.YYYY in every language; without a start the
/// parentheses are left out.
#[test]
fn issue_433_ak1_ak3_simulation_start_as_month_and_year() {
    let plan = plan_starting("2031-04");
    let paths = [
        "pension.pk.capital",
        "partner.pk.capital",
        "pillar3a.0.balance",
        "realestate.properties.0.worth",
        "wealth",
    ];
    for language in crate::choices::LANGUAGES {
        for path in paths {
            let label = plan_field_label(language, &plan, path).unwrap();
            assert!(label.ends_with(" (04.2031)"), "{language}: {path}: {label}");
            let without = field_label(language, path).unwrap();
            assert_eq!(format!("{without} (04.2031)"), label, "{language}: {path}");
            assert!(!without.contains('('), "{language}: {path}: {without}");
        }
    }
    // a start as an age: the birth of the person plus the years
    let by_age = json!({
        "household": { "persons": [{ "id": "p1", "birth": "1970-11" }] },
        "milestones": [{ "id": "start", "kind": "age", "person": "p1", "years": 60.5 }],
    });
    assert_eq!(
        plan_field_label("de", &by_age, "pension.pk.capital").as_deref(),
        Some("Altersguthaben per Simulationsstart (05.2031)")
    );
    assert_eq!(start_text(&json!({ "milestones": [] })), None);
}

/// #433/AK2: the income of the partner names the person as the app does («· Name»), without a name it is left out.
#[test]
fn issue_433_ak2_income_of_the_partner_with_its_person() {
    let plan = json!({ "household": { "persons": [{ "name": "Anna" }, { "name": "Ben" }] } });
    assert_eq!(
        plan_field_label("de", &plan, "partner.income").as_deref(),
        Some("Einkünfte aus Erwerb netto / Jahr · Ben")
    );
    assert_eq!(
        field_label("de", "partner.income.rows.0.value").as_deref(),
        Some("Einkünfte aus Erwerb netto / Jahr, Zeile 1")
    );
}

/// #436/AK3: fields `plan_set` accepts that have no label yet, with the reason; the labels follow in #447.
const UNLABELLED: &[(&str, &[&str])] = &[
    (
        "switches of the inflation: the app labels them from a list with the person (`editor.js`)",
        &[
            "flows.extrasIndexed",
            "flows.incomeIndexed",
            "flows.spendingIndexed",
            "household.persons.*.careHome.indexed",
            "partner.ahv.indexed",
            "partner.incomeIndexed",
            "partner.pk.contributionIndexed",
            "pension.ahv.indexed",
            "pension.pk.contributionIndexed",
            "pillar3a.*.contributionIndexed",
            "taxes.indexed",
            "taxes.oneOffIndexed",
            "taxes.oneOffWealthIndexed",
            "taxes.pillar3aMaxIndexed",
        ],
    ),
    (
        "rows of a list (extras, deductions, payouts, mortgages, milestones, relocations): the app builds the path from a variable",
        &[
            "flows.extras.*.amount",
            "flows.extras.*.date",
            "flows.extras.*.label",
            "milestones.*.date",
            "milestones.*.fixed",
            "milestones.*.id",
            "milestones.*.kind",
            "milestones.*.name",
            "milestones.*.person",
            "milestones.*.years",
            "pillar3a.*.payouts.*.amount",
            "pillar3a.*.payouts.*.date",
            "pillar3a.*.payouts.*.kind",
            "pillar3a.*.payouts.*.use",
            "pillar3a.*.payouts.*.years",
            "realestate.properties.*.mortgage.amountMode",
            "realestate.properties.*.mortgage.pillar3a.balance",
            "realestate.properties.*.mortgage.pillar3a.payout",
            "realestate.properties.*.mortgage.pillar3a.rate",
            "realestate.properties.*.mortgage.pillar3a.use",
            "realestate.properties.*.mortgage.tranches.*.after",
            "realestate.properties.*.mortgage.tranches.*.amount",
            "realestate.properties.*.mortgage.tranches.*.name",
            "realestate.properties.*.mortgage.tranches.*.periods.*.amort",
            "realestate.properties.*.mortgage.tranches.*.periods.*.amortMode",
            "realestate.properties.*.mortgage.tranches.*.periods.*.margin",
            "realestate.properties.*.mortgage.tranches.*.periods.*.rate",
            "realestate.properties.*.mortgage.tranches.*.periods.*.term",
            "realestate.properties.*.mortgage.tranches.*.pillar3a",
            "realestate.properties.*.mortgage.tranches.*.start",
            "taxes.deductions.*.amount",
            "taxes.deductions.*.extra",
            "taxes.deductions.*.from",
            "taxes.deductions.*.kind",
            "taxes.deductions.*.rate",
            "taxes.deductions.*.taxBill",
            "taxes.oneOffDeductions.*.amount",
            "taxes.oneOffDeductions.*.label",
            "taxes.oneOffDeductions.*.year",
            "taxes.oneOffWealthDeductions.*.amount",
            "taxes.oneOffWealthDeductions.*.label",
            "taxes.oneOffWealthDeductions.*.year",
            "taxes.relocations.*.from",
            "taxes.wealthDeductions.*.amount",
            "taxes.wealthDeductions.*.from",
        ],
    ),
    (
        "tables and lists as a whole (tariffs, ranges, sweeps)",
        &[
            "optimization.ranges",
            "optimization.strategies",
            "scenarios.sweeps",
            "taxes.couple.income",
            "taxes.couple.wealth",
            "taxes.income",
            "taxes.propertyGain.brackets",
            "taxes.propertyGain.duration",
            "taxes.propertyGain.durationRates",
            "taxes.wealth",
        ],
    ),
    (
        "internal ids and settings without an input of the app",
        &[
            "household.persons.*.id",
            "pillar3a.*.person",
            "project.currency",
            "realestate.properties.*.id",
            "returns.series",
        ],
    ),
    (
        "settings of the optimization in its dialog: the app builds the path from a variable",
        &[
            "optimization.checkPaths",
            "optimization.maxRuin",
            "optimization.maxVol",
            "optimization.minConsumption",
            "optimization.paths",
            "optimization.property",
            "optimization.ruinAge",
            "optimization.samples",
            "optimization.volWeight",
            "optimization.weightMedian",
        ],
    ),
    (
        "other inputs whose path the app builds from a variable (`P + \".x\"`) or whose label it chooses at run time",
        &[
            "flows.incomeEndsAtRetirement",
            "household.persons.*.careHome.age",
            "household.persons.*.careHome.at",
            "household.persons.*.careHome.sell",
            "partner.ahv.at",
            "partner.incomeEndsAtRetirement",
            "partner.pk.at",
            "pension.ahv.at",
            "pension.pk.at",
            "pillar3a.*.rate",
            "pillar3a.*.tranches.count",
            "pillar3a.*.tranches.enabled",
            "pillar3a.*.tranches.fromAge",
            "pillar3a.*.use",
            "realestate.defaultTaxValue",
            "realestate.properties.*.bought",
            "realestate.properties.*.fixCosts",
            "realestate.properties.*.name",
            "realestate.properties.*.price",
            "realestate.properties.*.rent",
            "realestate.properties.*.status",
            "realestate.properties.*.taxValue.value",
            "realestate.properties.*.until",
            "returns.parametric.auto",
            "returns.parametric.df",
            "returns.parametric.jumpLambda",
            "returns.parametric.jumpMu",
            "returns.parametric.jumpSigma",
            "returns.parametric.mu",
            "returns.parametric.sigma",
            "returns.strategy.weights.eu",
            "returns.strategy.weights.usa",
            "taxes.mode",
            "taxes.propertyGain.exemptBelow",
            "taxes.propertyGain.reduction",
            "taxes.propertyGain.useMultiplier",
            "taxes.propertyGainOwn",
            "withdrawal.buckets.spending",
        ],
    ),
];

/// Whether `path` (indices as `0`) is one of the fields of [`UNLABELLED`].
fn unlabelled(pattern: &str) -> bool {
    UNLABELLED.iter().any(|(_, paths)| paths.contains(&pattern))
}

/// #436/AK3: no change text of a field `plan_set` accepts (every field of `describe` the app shows) begins with the
/// field path, in any language; every exception in [`UNLABELLED`] is still needed.
#[test]
fn issue_436_ak3_no_change_text_starts_with_the_field_path() {
    let plan = crate::api::example_plan();
    let fields: Vec<String> = crate::describe::fields().into_iter().map(|f| f.path).collect();
    let mut needed = vec![];
    for pattern in &fields {
        let path = pattern.replace('*', "0");
        if crate::hidden::find(&path).is_some() {
            continue;
        }
        for language in crate::choices::LANGUAGES {
            let text = change_text(language, &plan, &path, &Value::Null, &json!(1));
            if !text.starts_with(&format!("{path}:")) {
                continue;
            }
            assert!(unlabelled(pattern), "{language}: {text}");
            needed.push(pattern.as_str());
        }
    }
    for (reason, paths) in UNLABELLED {
        for p in *paths {
            assert!(needed.contains(p), "exception no longer needed ({reason}): {p}");
        }
    }
    assert!(fields.len() > 200, "only {} fields", fields.len());
}

/// #436/AK1: canton and municipality with the labels of the app, the canton and the municipality with their names,
/// an empty old value as «–»; also a further place of residence and the canton of a property.
#[test]
fn issue_436_ak1_place_of_residence_with_labels_and_names() {
    let plan = Value::Null;
    let change = |path: &str, old: Value, new: Value| change_text("de", &plan, path, &old, &new);
    assert_eq!(
        change("taxes.location.canton", json!(""), json!("ZH")),
        "Kanton: – → Zürich"
    );
    assert_eq!(
        change("taxes.location.municipality", Value::Null, json!(261)),
        "Gemeinde: – → Zürich"
    );
    assert_eq!(
        change("taxes.relocations.0.municipality", json!(261), json!(351)),
        "Gemeinde: Zürich → Bern"
    );
    assert_eq!(
        change("taxes.relocations.0.canton", json!("ZH"), json!("BE")),
        "Kanton: Zürich → Bern"
    );
    assert_eq!(
        change("realestate.properties.0.canton", json!(""), json!("BE")),
        "Kanton der Liegenschaft (Grundstückgewinnsteuer): – → Bern"
    );
    assert_eq!(
        setting_text("de", &plan, "taxes.location.municipality", &json!(351)),
        "Gemeinde: Bern"
    );
    for language in crate::choices::LANGUAGES {
        for path in ["taxes.location.canton", "taxes.location.municipality"] {
            let text = change_text(language, &plan, path, &Value::Null, &json!(261));
            assert!(!text.starts_with(path), "{language}: {text}");
        }
    }
}

/// #436/AK2: parts of a course (`flows.income.value`, `flows.spending.value`) have the label of the field.
#[test]
fn issue_436_ak2_parts_of_a_course_with_the_label_of_the_field() {
    for (path, course) in [
        ("flows.income.value", "flows.income"),
        ("flows.spending.value", "flows.spending"),
    ] {
        assert_eq!(field_label("de", path), field_label("de", course), "{path}");
        assert!(field_label("de", path).is_some(), "{path}");
    }
    assert_eq!(
        field_label("de", "flows.income.rows.1.value").as_deref(),
        Some("Einkünfte aus Erwerb netto / Jahr, Zeile 2")
    );
    let constant = json!({ "mode": "const", "value": 9000 });
    assert_eq!(
        change_text("de", &Value::Null, "flows.income", &Value::Null, &constant),
        "Einkünfte aus Erwerb netto / Jahr: – → 108'000"
    );
}

/// #436/AK4: a municipality number without a name in the tax data appears as the number, without a thousands
/// separator and without an error; a canton without a name as its id.
#[test]
fn issue_436_ak4_unknown_municipality_as_its_number() {
    let text = change_text(
        "de",
        &Value::Null,
        "taxes.location.municipality",
        &json!(261),
        &json!(99999),
    );
    assert_eq!(text, "Gemeinde: Zürich → 99999");
    let text = change_text(
        "de",
        &Value::Null,
        "taxes.location.municipality",
        &Value::Null,
        &json!(-3),
    );
    assert_eq!(text, "Gemeinde: – → -3");
    let text = change_text("de", &Value::Null, "taxes.location.canton", &Value::Null, &json!("XX"));
    assert_eq!(text, "Kanton: – → XX");
    // only the places of residence and the properties: another field `canton` keeps its value
    assert_eq!(place("household.canton", &json!("ZH")), None);
    assert_eq!(place("taxes.location.church", &json!("ZH")), None);
}

/// #436/AK2: only a course shows a constant value as the value; another object lists its fields.
#[test]
fn issue_436_ak2_only_a_course_shows_a_constant_as_its_value() {
    let constant = json!({ "mode": "const", "value": 1 });
    let text = setting_text("de", &Value::Null, "taxes.location", &constant);
    assert_eq!(text, "Wohnort: mode: const, value: 1");
}

/// #432/AK2: an income the app shows per year and stores per month appears with twelve times the stored value, as a
/// constant course, a row or a point, for both persons; other amounts per month stay as stored.
#[test]
fn issue_432_ak2_income_per_year_twelve_times_the_month() {
    let old = json!({ "mode": "const", "value": 0 });
    let new = json!({ "mode": "const", "value": 10000 });
    assert_eq!(
        change_text("de", &Value::Null, "flows.income", &old, &new),
        "Einkünfte aus Erwerb netto / Jahr: 0 → 120'000"
    );
    assert_eq!(
        change_text(
            "de",
            &Value::Null,
            "partner.income.rows.0.value",
            &json!(500),
            &json!(1000)
        ),
        "Einkünfte aus Erwerb netto / Jahr, Zeile 1: 6'000 → 12'000"
    );
    assert!(setting_text("de", &Value::Null, "flows.income.points.1.value", &json!(1)).ends_with(": 12"));
    assert!(setting_text("de", &Value::Null, "flows.income@retire", &json!(2)).ends_with(": 24"));
    assert!(shown_per_year("flows.income") && shown_per_year("partner.income.value"));
    assert!(!shown_per_year("flows.incomeIndexed") && !shown_per_year("flows.income.rows.0.from"));
    let spending = change_text("de", &Value::Null, "flows.spending", &old, &new);
    assert!(spending.ends_with(": 0 → 10'000"), "{spending}");
}

/// #432/AK3: a course with a constant value appears as the number, not as «mode: const, value: 0».
#[test]
fn issue_432_ak3_constant_course_as_a_number() {
    for path in [
        "flows.income",
        "flows.spending",
        "pension.pk.contribution",
        "partner.income",
    ] {
        let text = change_text(
            "de",
            &Value::Null,
            path,
            &json!({ "mode": "const", "value": 0 }),
            &json!(5),
        );
        assert!(!text.contains("mode") && text.contains(": 0 → "), "{text}");
    }
}

/// #450/AK1, AK2: Numbers outside the parameters of the own rule show at most 2 decimals; parameters of the own rule up
/// to 6.
#[test]
fn issue_450_ak1_two_decimals_outside_the_own_rule() {
    let text = setting_text("de", &Value::Null, "wealth.stocks", &json!(1234.5678));
    assert!(text.ends_with(": 1'234.57"), "{text}");
    let text = setting_text("de", &Value::Null, "withdrawal.custom.params.rate", &json!(0.0123456));
    assert!(text.ends_with(": 0.012346"), "{text}");
}
