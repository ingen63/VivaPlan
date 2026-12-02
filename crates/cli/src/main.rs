//! Command line for the calculation engine (until the desktop app is ready; also for tests and comparisons).

mod describe;
mod devserver;
mod evaluate;
mod mcp;
mod optimize;

mod args;
mod cmd;
mod data;

pub(crate) use args::{chf, json_out, opt, positional, positionals, print_json, JsonOut, R};
pub(crate) use data::{app_data, project, AppData};

// #116: memory limit per test process (engine::test_alloc).
#[cfg(test)]
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
VivaPlan – calculation engine

Usage:
  vivaplan run <plan.vplan> [--csv <file>] [--json [<file.json>]] [--events] [--metric <json>]…
        (--metric: a metric as JSON, or a list of them; several times possible; see the help, reference)
  vivaplan validate <plan.vplan> [--json]
  vivaplan set <plan.vplan> <path>[@<time>]=<value>… [-o <plan.vplan>] [--overwrite]
        (<time>: milestone id, age:<years> or YYYY-MM; without -o a new file plan-1.vplan, plan-2.vplan, …)
  vivaplan diff <a.vplan> <b.vplan> [--json]
  vivaplan import-legacy <config.json> --start-year <YYYY> [-o <plan.vplan>] [--base <directory>]
  vivaplan bench <plan.vplan> [--paths <count>] [--json]
  vivaplan optimize <plan.vplan> [--strategy all|standard|three_buckets|guardrails|fixed_rate|vpw|endowment]
        [--goal 1|2] [--min-consumption 90] [--max-ruin 5] [--ruin-age 95] [--weight-median 0.5] [--vol-weight 1] [--max-vol 10]
        [--paths 2000] [--check-paths 10000] [--samples 30] [--seed 1] [--json [<file.json>]]
        [--compare] [--property planned|never-sell|both]
        (--compare: strategies with the plan's values, without search, on the plan's paths as in run)
  vivaplan evaluate <plan.vplan> <experiment.json> [--json] [--yes]
        (experiment: changes, variations, metrics, constraints, objective; see the help, reference;
         from an estimated 60 s only with --yes)
  vivaplan describe [<section>] [--plan <plan.vplan>] [--json]
        (catalog for AIs: fields, series, state, metrics, experiment, examples, performance, limits;
         performance measured in about 0.5 s on the plan, otherwise on the example plan)
  vivaplan mcp [--data-dir <folder>] [--library <folder>] [--names] [--read-only] [--allow-dir <folder>]…
               [--beta-token=<token>]
        (MCP server over stdio for AI programs: plans, checks, simulation, evaluate, change and undo, save;
         names replaced unless --names; with --allow-dir opens and saves plans only in those folders,
         otherwise saves only into the folder of the plan; --read-only offers no saving; during the beta it
         needs the activation of the app or a beta token, which then activates the app as well)
  vivaplan schema
  vivaplan --version
  vivaplan --help   (this help)
  vivaplan library [--library <folder>] [--data-dir <folder>]   (time series of the data library)
  vivaplan import-shiller <ie_data.xls|.xlsx|.ods> [--library <folder>]
  vivaplan import-snb <cube.csv>… [--library <folder>]   (devkum, plkopr, zimoma, rendoblim from data.snb.ch)
  vivaplan ui-dev [--port 8787] [--ui <folder>] [--library <folder>]   (user interface in the browser, local only)

--json alone prints the result in a fixed format to the standard output (see the help, reference);
--json <file.json> saves the detailed result as before.
Data folder: like the app, the command line calculates with the data folder of the app (time series in
“Zeitreihen”, limits from “einstellungen.json”); --data-dir <folder> uses another one, --library <folder> another
data library. Without the data folder: built-in series and default limits. Plans refer to the data library with
“library:<file>”; ui-dev uses the folder crates/engine/data/ of the project. Messages and events are in English.

Model calculation without guarantee. No tax or investment advice. Taxes are estimates.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("run") => cmd::run::cmd_run(&args[1..]),
        Some("validate") => cmd::validate::cmd_validate(&args[1..]),
        Some("set") => cmd::set::cmd_set(&args[1..]),
        Some("diff") => cmd::diff::cmd_diff(&args[1..]),
        Some("import-legacy") => cmd::import::cmd_import(&args[1..]),
        Some("bench") => cmd::bench::cmd_bench(&args[1..]),
        Some("optimize") => optimize::cmd_optimize(&args[1..]),
        Some("evaluate") => evaluate::cmd_evaluate(&args[1..]),
        Some("describe") => describe::cmd_describe(&args[1..]),
        Some("mcp") => mcp::cmd_mcp(&args[1..]),
        Some("library") => cmd::library::cmd_library(&args[1..]),
        Some("import-shiller") => cmd::library::cmd_import_shiller(&args[1..]),
        Some("import-snb") => cmd::library::cmd_import_snb(&args[1..]),
        Some("ui-dev") => {
            let port = opt(&args, &["--port"]).and_then(|p| p.parse().ok()).unwrap_or(8787);
            let ui = opt(&args, &["--ui"])
                .map(PathBuf::from)
                .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/ui"));
            devserver::serve(port, ui, data::dev_library_dir(&args)).map_err(Into::into)
        }
        // #208: the help on request goes to the standard output and ends without an error code.
        Some("--help" | "-h" | "help") => {
            print!("{USAGE}");
            Ok(())
        }
        Some("--version" | "-V") => {
            println!("vivaplan {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("schema") => {
            let schema = schemars_schema();
            println!("{schema}");
            Ok(())
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn schemars_schema() -> String {
    engine::schema_json()
}
