//! Command `validate`.

use engine::model::Plan;
use engine::validate::{self, Severity};

use crate::{json_out, print_json, project, JsonOut, R};

pub(super) fn print_issues(plan: &Plan) -> bool {
    let issues = validate::validate(plan);
    for i in &issues {
        let tag = if i.severity == Severity::Error {
            "ERROR  "
        } else {
            "Note   "
        };
        println!("  {tag} [{}] {}", i.section, i.message);
    }
    issues.iter().any(|i| i.severity == Severity::Error)
}

pub(crate) fn cmd_validate(args: &[String]) -> R {
    let project = project(args)?;
    if json_out(args) == JsonOut::Stdout {
        let report = engine::api::validate_report(&project.value);
        print_json(&report)?;
        return if report.valid {
            Ok(())
        } else {
            Err("The plan contains errors.".into())
        };
    }
    if print_issues(&project.plan()?) {
        return Err("The plan contains errors.".into());
    }
    println!("The plan is valid.");
    Ok(())
}
