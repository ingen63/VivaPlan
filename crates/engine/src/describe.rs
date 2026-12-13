//! #219: Catalog for AIs (`vivaplan describe`, later a tool of the MCP server #210). It tells a client without the
//! source code what it can change, vary and measure: the fields of the plan with type, unit, range and meaning, the
//! forms of a course over time, the state variables of characteristic curves, the building blocks of metrics, the forms
//! of the space of variations and of the objective, three example experiments, the measured microseconds per run and
//! the limits of the model.
//!
//! The catalog is generated from the JSON schema and the code: paths, types, allowed values and most meanings come from
//! the schema of the plan ([`crate::model::Plan`]), of a metric ([`crate::measure::Metric`]) and of the experiment
//! ([`crate::experiment::Experiment`]); units and ranges come from the table [`UNITS`], missing meanings from
//! [`MEANINGS`]. The tests check both tables against the schema in both directions.
//!
//! The catalog stays small (under 20 000 characters, also as JSON); single sections with [`Section`].

use std::path::Path;

use serde_json::Value;

mod answer;
mod examples;
mod recipes;
mod results;
mod rules;
mod schema;
mod sections;
mod units;

use answer::item;
pub use answer::*;
pub use examples::*;
pub use recipes::recipes;
pub use results::{result_notes, ResultNotes, NOMINAL_IN_REAL};
pub use rules::TEMPLATES;
pub use schema::*;
pub use sections::FEASIBLE;
use sections::{experiment_forms, metric_blocks, series_forms, state_items};
pub use units::*;

/// The catalog, all sections or one. The performance is measured on `plan` (`None`: the example plan) only if it is
/// part of the answer. #304: the section `choices` only when asked for, with the labels in `language` (de, en, fr, it;
/// another one: German).
pub fn describe(
    section: Option<Section>,
    plan: Option<&Value>,
    base_dir: &Path,
    library: Option<&Path>,
    language: &str,
) -> Catalog {
    let want = |s: Section| section.is_none_or(|x| x == s);
    Catalog {
        format: FORMAT,
        engine: env!("CARGO_PKG_VERSION"),
        sections: Section::ALL.iter().map(|s| item(s.name(), s.purpose())).collect(),
        fields: want(Section::Fields).then(|| Fields::new(section == Some(Section::Fields))),
        series: want(Section::Series).then(series_forms),
        state: want(Section::State).then(state_items),
        metrics: want(Section::Metrics).then(metric_blocks),
        experiment: want(Section::Experiment).then(experiment_forms),
        examples: want(Section::Examples).then(examples),
        performance: want(Section::Performance).then(|| performance(plan, base_dir, library)),
        limits: want(Section::Limits).then(|| LIMITS.to_vec()),
        choices: (section == Some(Section::Choices)).then(|| crate::choices::choices(language)),
        // #327: rules and recipes only when asked for (the whole catalog stays under 20 000 characters).
        rules: (section == Some(Section::Rules)).then(rules::rules),
        recipes: (section == Some(Section::Recipes)).then(recipes),
        // #445: the meaning of the results only when asked for (the whole catalog stays under 20 000 characters).
        results: (section == Some(Section::Results)).then(result_notes),
    }
}

#[cfg(test)]
mod tests;
