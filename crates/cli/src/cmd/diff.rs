//! Command `diff`.

use std::path::Path;

use crate::{json_out, positionals, print_json, JsonOut, R};

/// #207/AK4: Lists the differences between two plans: field path, old and new value.
pub(crate) fn cmd_diff(args: &[String]) -> R {
    let list = positionals(args);
    let [a, b] = list.as_slice() else {
        return Err("Two project files expected".into());
    };
    let a = engine::api::read_plan(Path::new(a.as_str()))?;
    let b = engine::api::read_plan(Path::new(b.as_str()))?;
    let changes = engine::api::diff_plans(&a, &b);
    if json_out(args) == JsonOut::Stdout {
        return print_json(&engine::report::diff(changes));
    }
    for c in &changes {
        println!("{}: {} → {}", c.path, c.old, c.new);
    }
    if changes.is_empty() {
        println!("No differences.");
    }
    Ok(())
}
