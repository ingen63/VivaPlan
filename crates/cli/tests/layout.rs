//! #397: Layout of the large files of the command line and the app: split into modules, at most about 500 lines of
//! code per file, and every exception to the limits of #316 names its reason.

// #116: memory limit per test process (engine::test_alloc).
#[global_allocator]
static TEST_ALLOC: engine::test_alloc::Limited = engine::test_alloc::Limited;

use std::path::{Path, PathBuf};

/// Limit for the lines of code of a file (#316: «rund 500»).
const MAX_CODE_LINES: usize = 500;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Lines of code: without empty lines and comment lines.
fn code_lines(path: &str) -> usize {
    read(path)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .count()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// #397/AK1: the commands of `main.rs` are modules of `cmd/`; reading the project file is one function.
#[test]
fn issue_397_ak1_commands_in_modules_and_one_loading_function() {
    for cmd in ["run", "bench", "validate", "set", "diff", "import", "library"] {
        let file = format!("crates/cli/src/cmd/{cmd}.rs");
        assert!(read(&file).contains("pub(crate) fn cmd_"), "{file}");
    }
    let main = read("crates/cli/src/main.rs");
    assert!(!main.contains("fn cmd_"), "main.rs only dispatches");
    assert!(code_lines("crates/cli/src/main.rs") <= 150);
    // The sequence «project file from the arguments, data folder, load» exists once (`set` reads without the data
    // folder of the app and is not one of the copies).
    let mut files = vec![];
    rust_files(&root().join("crates/cli/src"), &mut files);
    let copies: Vec<String> = files
        .iter()
        .filter(|f| !f.ends_with("tests.rs"))
        .filter(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            text.contains("\"Project file missing\"") && text.contains("app_data(args)")
        })
        .map(|f| f.display().to_string())
        .collect();
    assert_eq!(copies.len(), 1, "{copies:?}");
    assert!(copies[0].ends_with("data.rs"), "{copies:?}");
    for user in ["cmd/run.rs", "cmd/bench.rs", "cmd/validate.rs", "optimize.rs"] {
        let file = format!("crates/cli/src/{user}");
        assert!(read(&file).contains("project(args)?"), "{file}");
    }
}

/// #397/AK2: the reading tools of the MCP server are split into tools for plans and for results; `edit.rs` and
/// `mod.rs` stay under about 500 lines of code.
#[test]
fn issue_397_ak2_mcp_tools_split_and_files_short() {
    let plan = read("crates/cli/src/mcp/tools/plan.rs");
    let result = read("crates/cli/src/mcp/tools/result.rs");
    for f in ["fn plan_open", "fn plan_get", "fn plan_schema", "fn plan_validate"] {
        assert!(plan.contains(f), "{f}");
    }
    for f in ["fn result_list", "fn result_get", "fn library_list"] {
        assert!(result.contains(f), "{f}");
    }
    for file in [
        "crates/cli/src/mcp/tools.rs",
        "crates/cli/src/mcp/tools/plan.rs",
        "crates/cli/src/mcp/tools/result.rs",
        "crates/cli/src/mcp/edit.rs",
        "crates/cli/src/mcp/edit/save.rs",
        "crates/cli/src/mcp/mod.rs",
    ] {
        assert!(
            code_lines(file) <= MAX_CODE_LINES,
            "{file}: {} lines of code",
            code_lines(file)
        );
    }
}

/// #397/AK3: `main.rs` of the app under about 500 lines of code, the commands by area in modules.
#[test]
fn issue_397_ak3_app_main_short_and_commands_by_area() {
    for file in ["main", "compute", "files", "plans", "menu", "settings", "info"] {
        let file = format!("crates/app/src/{file}.rs");
        assert!(
            code_lines(&file) <= MAX_CODE_LINES,
            "{file}: {} lines of code",
            code_lines(&file)
        );
    }
    let compute = read("crates/app/src/compute.rs");
    assert!(compute.contains("fn run_simulation"));
    assert!(!read("crates/app/src/main.rs").contains("fn run_simulation"));
}

/// #397/AK5: no exception to the limits of #316 keeps the collective reason; each names its own.
#[test]
fn issue_397_ak5_every_exception_names_its_reason() {
    let mut files = vec![];
    rust_files(&root().join("crates"), &mut files);
    let mut seen = 0;
    for f in files.iter().filter(|f| !f.ends_with("tests/layout.rs")) {
        let text = std::fs::read_to_string(f).unwrap();
        assert!(!text.contains(concat!("existing before ", "#320")), "{}", f.display());
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if l.contains("clippy::too_many_lines") || l.contains("clippy::cognitive_complexity") {
                seen += 1;
                let around = lines[i..(i + 4).min(lines.len())].join(" ");
                assert!(around.contains("reason = \""), "{}:{}: no reason", f.display(), i + 1);
            }
        }
    }
    assert!(seen > 0, "the exceptions were found");
}
