//! Command `validate`.

use engine::model::Plan;
use engine::validate::{self, Issue, Severity};

use crate::{json_out, print_json, project, JsonOut, R};

pub(super) fn print_issues(plan: &Plan) -> bool {
    print_list(&validate::validate(plan))
}

fn print_list(issues: &[Issue]) -> bool {
    for i in issues {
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
    let library = project.data.library();
    if json_out(args) == JsonOut::Stdout {
        // #435: with the checks that need the series of the plan
        let issues = engine::api::validate_with_data(&project.value, &project.base, library);
        let report = engine::report::validate(issues);
        print_json(&report)?;
        return if report.valid {
            Ok(())
        } else {
            Err("The plan contains errors.".into())
        };
    }
    let plan = project.plan()?;
    let mut issues = validate::validate(&plan);
    issues.extend(validate::series_issues(&plan, &project.base, library));
    if print_list(&issues) {
        return Err("The plan contains errors.".into());
    }
    println!("The plan is valid.");
    Ok(())
}
