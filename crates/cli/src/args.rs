//! Arguments of the commands and their output: options, positional arguments, JSON on the standard output, amounts.

pub(crate) type R = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn opt(args: &[String], names: &[&str]) -> Option<String> {
    args.windows(2)
        .find(|w| names.contains(&w[0].as_str()))
        .map(|w| w[1].clone())
}

/// Whether the option `flag` takes the next argument as its value. #207: `--json` only takes a file ending in `.json`.
fn takes_value(flag: &str, next: Option<&String>) -> bool {
    match flag {
        "--events" | "--compare" | "--overwrite" | "--yes" => false,
        "--json" => next.is_some_and(|n| n.ends_with(".json")),
        _ => true,
    }
}

pub(crate) fn positionals(args: &[String]) -> Vec<&String> {
    let mut out = vec![];
    let mut skip = false;
    for (i, a) in args.iter().enumerate() {
        if skip {
            skip = false;
        } else if a.starts_with('-') {
            skip = takes_value(a, args.get(i + 1));
        } else {
            out.push(a);
        }
    }
    out
}

/// #207: Where the result goes as JSON.
#[derive(Debug, PartialEq)]
pub(crate) enum JsonOut {
    None,
    /// `--json` alone: fixed format on the standard output.
    Stdout,
    /// `--json <file.json>`: detailed result in a file.
    File(String),
}

pub(crate) fn json_out(args: &[String]) -> JsonOut {
    match args.iter().position(|a| a == "--json") {
        None => JsonOut::None,
        Some(i) => match args.get(i + 1) {
            Some(f) if takes_value("--json", Some(f)) => JsonOut::File(f.clone()),
            _ => JsonOut::Stdout,
        },
    }
}

/// #207: Prints a fixed format on the standard output.
pub(crate) fn print_json(v: &impl serde::Serialize) -> R {
    println!("{}", serde_json::to_string(v)?);
    Ok(())
}

pub(crate) fn positional(args: &[String]) -> Option<&String> {
    positionals(args).into_iter().next()
}

pub(crate) fn chf(v: f64) -> String {
    let neg = v < 0.0;
    let digits = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('\'');
        }
        out.push(ch);
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

/// #442: English ordinal number («1st», «2nd», «3rd», «5th», «11th», «21st»).
pub(crate) fn ordinal(n: u64) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// #442: Count with the English noun in singular or plural («1 path», «2 paths»).
pub(crate) fn count(n: u64, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

#[cfg(test)]
mod tests;
