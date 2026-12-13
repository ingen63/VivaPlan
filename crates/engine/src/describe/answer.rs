//! Answer of the catalog (#219): sections, the catalog and its parts.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::schema::fields;
use super::units::UNIT_LEGEND;
use crate::message::Message;

/// Format of the answer.
pub const FORMAT: &str = "vivaplan-describe/1";

/// Most characters of a meaning (longer texts are cut at a word; the full text is in `vivaplan schema`).
pub const MEANING_CHARS: usize = 58;

/// Sections of the catalog (`vivaplan describe <section>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    /// Fields of the plan with type, unit, range and meaning.
    Fields,
    /// Forms of a course over time and points in time of field paths.
    Series,
    /// State variables of characteristic curves.
    State,
    /// Building blocks of metrics.
    Metrics,
    /// Forms of the experiment: space of variations, constraints, objective, search, budget.
    Experiment,
    /// Three example experiments.
    Examples,
    /// Measured microseconds per run.
    Performance,
    /// Limits of the model.
    Limits,
    /// #304: Every value of a choice field with its label in the app and its meaning.
    Choices,
    /// #327: The own withdrawal rule as an expression tree: nodes, variables, limits, the fixed strategies as trees.
    Rules,
    /// #327: Experiments for own rules, weights on a simplex and `cma` with a test outside the sample.
    Recipes,
    /// #445: Fields of a year row, real values and the simplifications of the model.
    Results,
}

impl Section {
    pub const ALL: [Section; 12] = [
        Section::Fields,
        Section::Series,
        Section::State,
        Section::Metrics,
        Section::Experiment,
        Section::Examples,
        Section::Performance,
        Section::Limits,
        Section::Choices,
        Section::Rules,
        Section::Recipes,
        Section::Results,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Section::Fields => "fields",
            Section::Series => "series",
            Section::State => "state",
            Section::Metrics => "metrics",
            Section::Experiment => "experiment",
            Section::Examples => "examples",
            Section::Performance => "performance",
            Section::Limits => "limits",
            Section::Choices => "choices",
            Section::Rules => "rules",
            Section::Recipes => "recipes",
            Section::Results => "results",
        }
    }

    /// #327: The purpose of the section in one sentence (the overview of the catalog).
    pub fn purpose(self) -> &'static str {
        match self {
            Section::Fields => "Plan fields: path, type, unit, range.",
            Section::Series => "Courses over time, points in time.",
            Section::State => "Inputs of a curve (state).",
            Section::Metrics => "Building blocks of a metric.",
            Section::Experiment => "Experiment form for evaluate.",
            Section::Examples => "Example experiments.",
            Section::Performance => "Computing time per run.",
            Section::Limits => "Limits of the model and searches.",
            Section::Choices => "Choice values with app labels.",
            Section::Rules => "Own withdrawal rules, strategies as trees.",
            Section::Recipes => "Own rule, simplex, cma with holdout.",
            Section::Results => "Year rows, real values, simplifications.",
        }
    }

    /// The section of a name (`None`: unknown).
    pub fn parse(name: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// The catalog; a section is missing if another one was asked for.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub format: &'static str,
    /// Version of the engine.
    pub engine: &'static str,
    /// #327: All sections, each with its purpose in one sentence.
    #[serde(serialize_with = "as_map")]
    pub sections: Vec<Item>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Fields>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<SeriesForms>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "as_map_opt")]
    pub state: Option<Vec<Item>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<MetricBlocks>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiment: Option<ExperimentForms>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<Example>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance: Option<Performance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Vec<&'static str>>,
    /// #304: only as the section `choices` (the whole catalog stays small).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<crate::choices::Choices>,
    /// #327: only as the section `rules`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Rules>,
    /// #327: only as the section `recipes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipes: Option<Vec<Example>>,
    /// #445: only as the section `results`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<super::results::ResultNotes>,
}

/// A name with its meaning.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub meaning: String,
}

pub(super) fn item(name: impl Into<String>, meaning: impl Into<String>) -> Item {
    Item {
        name: name.into(),
        meaning: meaning.into(),
    }
}

/// Fields of the plan, grouped by the object that holds them (path = group + `.` + name; `*` in a path stands for an
/// index of a list, `pillar3a.0.rate`). Each field is a short row `name: type, unit, range – meaning`; the meaning
/// only in the section `fields` (the whole catalog stays small).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fields {
    pub notes: Vec<&'static str>,
    /// Units with their meaning.
    #[serde(serialize_with = "as_map")]
    pub units: Vec<Item>,
    /// Form of a row.
    pub row: &'static str,
    /// Group (`""` for the top level) → rows.
    pub groups: BTreeMap<String, Vec<String>>,
}

impl Fields {
    /// Field list of the catalog, with the meanings or without.
    pub fn new(meanings: bool) -> Fields {
        let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for f in fields() {
            let (group, name) = f.path.rsplit_once('.').unwrap_or(("", &f.path));
            let kind = if f.values.is_empty() {
                f.kind.clone()
            } else {
                f.values.join("|")
            };
            let parts: Vec<&str> = [kind.as_str(), f.unit, f.range]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect();
            let mut row = format!("{name}: {}", parts.join(", "));
            if meanings && !f.meaning.is_empty() {
                row.push_str(" – ");
                row.push_str(&f.meaning);
            }
            groups.entry(group.to_string()).or_default().push(row);
        }
        // #285: a group that repeats all rows of an earlier group (a further place of residence repeats the place of
        // residence) names that group instead, so that the list stays small (#219).
        let names: Vec<String> = groups.keys().cloned().collect();
        for (i, b) in names.iter().enumerate() {
            let Some(a) = names[..i]
                .iter()
                .find(|a| groups[*a].len() >= 2 && groups[*a].iter().all(|r| groups[b].contains(r)))
            else {
                continue;
            };
            let shared = groups[a].clone();
            let rows = groups.get_mut(b).expect("group of the list");
            rows.retain(|r| !shared.contains(r));
            rows.insert(0, format!("= {a}"));
        }
        Fields {
            notes: vec![
                "Set with vivaplan set <plan> <path>=<value> or experiment set, vary; * is a list index.",
                "type series: a course over time (section series); one step with path@<point in time>.",
                "Meanings: describe fields; full texts and structure: vivaplan schema.",
                "Values a|b with the labels of the app: describe choices.",
                "= <group>: the fields of that group.",
            ],
            units: UNIT_LEGEND.iter().map(|&(u, m)| item(u, m)).collect(),
            row: if meanings {
                "name: type (an enum as its values a|b), unit, range – meaning"
            } else {
                "name: type (an enum as its values a|b), unit, range"
            },
            groups,
        }
    }
}

fn as_map_opt<S: serde::Serializer>(items: &Option<Vec<Item>>, s: S) -> Result<S::Ok, S::Error> {
    as_map(items.as_deref().unwrap_or_default(), s)
}

/// A list of names with meanings as a JSON object in the order of the list (smaller than a list of objects).
pub(super) fn as_map<S: serde::Serializer>(items: &[Item], s: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let mut m = s.serialize_map(Some(items.len()))?;
    for i in items {
        m.serialize_entry(&i.name, &i.meaning)?;
    }
    m.end()
}

/// A field of the plan.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Field {
    pub path: String,
    /// `number`, `integer`, `string`, `boolean`, `enum`, `series` (a course over time), `series|curve` (also a
    /// characteristic curve), `array` (a table), `object` (a map).
    #[serde(rename = "type")]
    pub kind: String,
    /// Allowed values of an `enum`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub unit: &'static str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub range: &'static str,
    pub meaning: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesForms {
    /// Forms of a value of type `series` (`mode`).
    #[serde(serialize_with = "as_map")]
    pub forms: Vec<Item>,
    /// Points in time of the forms and of field paths.
    #[serde(serialize_with = "as_map")]
    pub points_in_time: Vec<Item>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricBlocks {
    /// A metric as JSON; `name` for constraints and objective.
    pub shape: Value,
    #[serde(serialize_with = "as_map")]
    pub quantities: Vec<Item>,
    #[serde(serialize_with = "as_map")]
    pub window: Vec<Item>,
    #[serde(serialize_with = "as_map")]
    pub reduce: Vec<Item>,
    #[serde(serialize_with = "as_map")]
    pub aggregate: Vec<Item>,
    #[serde(serialize_with = "as_map")]
    pub ops: Vec<Item>,
    pub notes: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExperimentForms {
    /// Keys of an experiment.
    #[serde(serialize_with = "as_map")]
    pub keys: Vec<Item>,
    /// Forms of an entry of `vary`.
    #[serde(serialize_with = "as_map")]
    pub vary: Vec<Item>,
    /// Forms of `objective` (exactly one).
    #[serde(serialize_with = "as_map")]
    pub objective: Vec<Item>,
    /// A constraint as JSON.
    pub constraint: Value,
    /// Methods of `search.method`.
    #[serde(serialize_with = "as_map")]
    pub methods: Vec<Item>,
    /// Defaults of `search` and `budget`.
    pub defaults: Value,
    pub max_variants: usize,
    /// From this estimated duration (seconds) only with `"confirm": true`.
    pub confirm_seconds: f64,
    /// #445: Meaning of `feasible` in the answer of evaluate.
    pub feasible: &'static str,
}

/// An example experiment.
#[derive(Clone, Debug, Serialize)]
pub struct Example {
    pub name: &'static str,
    pub question: &'static str,
    pub experiment: Value,
}

/// Measured computing time on this machine.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Performance {
    /// `given` (the plan of the call) or `example` (the example plan with parametric returns, as in the examples).
    pub plan: &'static str,
    /// Microseconds per run (all cores together), including generating the return path; `None` if the measurement
    /// failed (`error`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_per_run: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub us_generate: Option<f64>,
    pub cores: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub months: Option<usize>,
    /// Duration of the measurement in milliseconds.
    pub measured_ms: f64,
    pub estimate: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Message>,
}

/// #327: The own withdrawal rule as an expression tree (#323).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    pub notes: Vec<&'static str>,
    /// An own rule as the changes of `set` or `plan_set`.
    pub shape: Value,
    /// Operators: key → (number of arguments) meaning.
    #[serde(serialize_with = "as_map")]
    pub nodes: Vec<Item>,
    #[serde(serialize_with = "as_map")]
    pub variables: Vec<Item>,
    /// Most levels, nodes (all trees of a rule together) and parameters.
    pub limits: Value,
    /// The fixed strategies as trees (`withdrawal.custom`) with their default parameters.
    pub strategies: std::collections::BTreeMap<&'static str, Value>,
}
