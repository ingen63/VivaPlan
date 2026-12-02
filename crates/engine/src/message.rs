//! #171: Messages of the engine for the user interface. Every message has a stable code (English, snake_case) and
//! parameters (numbers, names, months and nested messages as values, never formatted text); the English text is
//! rendered from the template of the code (#176; the same template as `engine.<code>` in the table `en`). The user interface translates by the code (key `engine.<code>` in
//! `crates/app/ui/i18n/<language>.json`, formatted by `engineText` in `util.js`) and shows the text for an unknown
//! code; the command line and the golden files use the text.
//!
//! Placeholders in a template: `{name}` or `{name:format}`.
//! - without a format: a text as is, a number as Rust and JavaScript print it, a list joined by ", ", a nested
//!   message rendered from its own template;
//! - `int`: rounded (half away from zero), thousands separator `'` (12'500);
//! - `fix0`, `fix1`, `fix2`: fixed number of decimals (as `{:.1}`);
//! - `pct0`, `pct1`, `pct2`: a fraction × 100 with a fixed number of decimals, without « %»;
//! - `ym`: a month `YYYY-MM` shown as `MM.YYYY`;
//! - `lines`: a list, one entry per line.
//!
//! A new message: add the code with its English template to the table in `message/table.rs`, the same template as
//! `engine.<code>` to `crates/app/ui/i18n/en.json` and its translations to the other tables; then `MESSAGES_UPDATE=1 cargo nextest run -p vivaplan-engine -E
//! 'test(issue_171_ak3)'` writes the examples for the test of the user interface (`e2e/unit/engine-messages.json`).

use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Serialize, Serializer};
use std::fmt;
use std::sync::OnceLock;

use crate::time::YearMonth;

mod table;
pub use table::Code;

/// Value of a parameter. Lighter than `serde_json::Value` (no map per message): a run with many paths creates many
/// events.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Arg {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Num(f64),
    Text(String),
    Msg(Box<Message>),
    List(Vec<Arg>),
}

/// Serialized as JSON value; a nested message as `{code, params, text}`.
impl Serialize for Arg {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Arg::Null => s.serialize_none(),
            Arg::Bool(b) => s.serialize_bool(*b),
            Arg::Int(i) => s.serialize_i64(*i),
            Arg::Num(x) => s.serialize_f64(*x),
            Arg::Text(t) => s.serialize_str(t),
            Arg::Msg(m) => m.serialize(s),
            Arg::List(l) => {
                let mut q = s.serialize_seq(Some(l.len()))?;
                for x in l {
                    q.serialize_element(x)?;
                }
                q.end()
            }
        }
    }
}

/// Conversion of a value into a parameter (used by [`msg!`] through [`arg`]).
pub trait ToArg {
    fn to_arg(&self) -> Arg;
}

macro_rules! int_args {
    ($($t:ty),*) => {$(
        impl ToArg for $t {
            fn to_arg(&self) -> Arg {
                Arg::Int(*self as i64)
            }
        }
    )*};
}
int_args!(i32, i64, u8, u32, u64, usize);

impl ToArg for f64 {
    fn to_arg(&self) -> Arg {
        Arg::Num(*self)
    }
}
impl ToArg for bool {
    fn to_arg(&self) -> Arg {
        Arg::Bool(*self)
    }
}
impl ToArg for str {
    fn to_arg(&self) -> Arg {
        Arg::Text(self.to_string())
    }
}
impl ToArg for String {
    fn to_arg(&self) -> Arg {
        Arg::Text(self.clone())
    }
}
/// A month as `YYYY-MM` (format `ym` shows `MM.YYYY`).
impl ToArg for YearMonth {
    fn to_arg(&self) -> Arg {
        Arg::Text(self.iso())
    }
}
impl ToArg for Message {
    fn to_arg(&self) -> Arg {
        Arg::Msg(Box::new(self.clone()))
    }
}
impl ToArg for Arg {
    fn to_arg(&self) -> Arg {
        self.clone()
    }
}
impl<T: ToArg> ToArg for Option<T> {
    fn to_arg(&self) -> Arg {
        self.as_ref().map_or(Arg::Null, ToArg::to_arg)
    }
}
impl<T: ToArg> ToArg for [T] {
    fn to_arg(&self) -> Arg {
        Arg::List(self.iter().map(ToArg::to_arg).collect())
    }
}
impl<T: ToArg, const N: usize> ToArg for [T; N] {
    fn to_arg(&self) -> Arg {
        self[..].to_arg()
    }
}
impl<T: ToArg> ToArg for Vec<T> {
    fn to_arg(&self) -> Arg {
        self[..].to_arg()
    }
}
impl<T: ToArg + ?Sized> ToArg for &T {
    fn to_arg(&self) -> Arg {
        (**self).to_arg()
    }
}

/// Parameters of a message (name → value), in the order given.
pub type Params = Vec<(&'static str, Arg)>;

/// A message: code, parameters and the English text rendered from them. The text is rendered on first use (a run
/// with many paths creates many events whose texts are never shown).
#[derive(Clone, Debug)]
pub struct Message {
    code: Code,
    params: Params,
    text: OnceLock<String>,
}

/// Equal code and parameters (the text follows from them).
impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code && self.params == other.params
    }
}

impl Message {
    pub fn new(code: Code, params: Params) -> Self {
        Message {
            code,
            params,
            text: OnceLock::new(),
        }
    }
    pub fn code(&self) -> &'static str {
        self.code.as_str()
    }
    /// The parameters as a JSON object when serialized (`{name: value}`).
    pub fn params(&self) -> ParamsMap<'_> {
        ParamsMap(&self.params)
    }
    /// The parameters in the order given.
    pub fn args(&self) -> &[(&'static str, Arg)] {
        &self.params
    }
    /// Value of a parameter.
    pub fn param(&self, name: &str) -> Option<&Arg> {
        self.params.iter().find(|(k, _)| *k == name).map(|(_, v)| v)
    }
    pub fn text(&self) -> &str {
        self.text.get_or_init(|| render(self.code.template(), &self.params))
    }
    /// The English text (like `String::as_str`).
    pub fn as_str(&self) -> &str {
        self.text()
    }
}

/// Parameters, serialized as a JSON object.
#[derive(Clone, Copy, Debug)]
pub struct ParamsMap<'a>(pub &'a [(&'static str, Arg)]);

impl Serialize for ParamsMap<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in self.0 {
            m.serialize_entry(k, v)?;
        }
        m.end()
    }
}

/// Serialized as `{ "code", "params", "text" }`.
impl Serialize for Message {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(3))?;
        m.serialize_entry("code", self.code.as_str())?;
        m.serialize_entry("params", &ParamsMap(&self.params))?;
        m.serialize_entry("text", self.text())?;
        m.end()
    }
}

/// The parameters of a message as a JSON object (for tests and the user interface).
pub fn params_json(params: &[(&'static str, Arg)]) -> serde_json::Value {
    serde_json::to_value(ParamsMap(params)).unwrap_or_default()
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::ops::Deref for Message {
    type Target = str;
    fn deref(&self) -> &str {
        self.text()
    }
}

impl PartialEq<str> for Message {
    fn eq(&self, other: &str) -> bool {
        self.text() == other
    }
}

impl PartialEq<&str> for Message {
    fn eq(&self, other: &&str) -> bool {
        self.text() == *other
    }
}

impl PartialEq<String> for Message {
    fn eq(&self, other: &String) -> bool {
        self.text() == other
    }
}

impl From<Message> for String {
    fn from(m: Message) -> String {
        m.text().to_string()
    }
}

/// An empty message (default of result fields that always get a text).
impl Default for Message {
    fn default() -> Self {
        crate::msg!(empty)
    }
}

/// Value of a parameter (used by [`msg!`]).
pub fn arg<T: ToArg + ?Sized>(v: &T) -> Arg {
    v.to_arg()
}

/// `msg!(code, name = value, …)`: message with the code from the table and the parameters as values.
#[macro_export]
macro_rules! msg {
    ($code:ident $(, $k:ident = $v:expr)* $(,)?) => {{
        $crate::message::Message::new(
            $crate::message::Code::$code,
            vec![$((stringify!($k), $crate::message::arg(&$v))),*],
        )
    }};
}

/// Renders a template with the parameters (see the module documentation). A placeholder without a parameter stays.
pub fn render(template: &str, params: &[(&'static str, Arg)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find('}');
        let inner = end.map(|j| &after[..j]);
        match inner.and_then(placeholder) {
            Some((name, format)) => {
                match params.iter().find(|(k, _)| *k == name) {
                    Some((_, v)) => value(v, format, &mut out),
                    None => {
                        debug_assert!(false, "parameter {name} missing in «{template}»");
                        out.push_str(&rest[i..i + inner.map_or(0, str::len) + 2]);
                    }
                }
                rest = &after[end.unwrap_or(0) + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `name` or `name:format` (word characters as `\w` in JavaScript).
fn placeholder(s: &str) -> Option<(&str, &str)> {
    let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    match s.split_once(':') {
        Some((name, format)) => (word(name) && word(format)).then_some((name, format)),
        None => word(s).then_some((s, "")),
    }
}

fn value(v: &Arg, format: &str, out: &mut String) {
    use std::fmt::Write;
    match v {
        Arg::Msg(m) => out.push_str(m.text()),
        Arg::List(l) => {
            let sep = if format == "lines" { "\n" } else { ", " };
            for (i, x) in l.iter().enumerate() {
                if i > 0 {
                    out.push_str(sep);
                }
                value(x, format, out);
            }
        }
        Arg::Text(s) if format == "ym" => match s.split_once('-') {
            Some((y, m)) => {
                let _ = write!(out, "{m}.{y}");
            }
            None => out.push_str(s),
        },
        Arg::Text(s) => out.push_str(s),
        Arg::Int(i) => number(*i as f64, format, &i.to_string(), out),
        Arg::Num(x) => number(*x, format, &x.to_string(), out),
        Arg::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Arg::Null => {}
    }
}

fn number(x: f64, format: &str, plain: &str, out: &mut String) {
    use std::fmt::Write;
    let _ = match format {
        "int" => write!(out, "{}", group(x)),
        "fix0" => write!(out, "{x:.0}"),
        "fix1" => write!(out, "{x:.1}"),
        "fix2" => write!(out, "{x:.2}"),
        "pct0" => write!(out, "{:.0}", x * 100.0),
        "pct1" => write!(out, "{:.1}", x * 100.0),
        "pct2" => write!(out, "{:.2}", x * 100.0),
        _ => write!(out, "{plain}"),
    };
}

/// Placeholders of a template: (name, format), in order of appearance.
pub fn placeholders(template: &str) -> Vec<(&str, &str)> {
    let mut out = vec![];
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        let after = &rest[i + 1..];
        match after.find('}').and_then(|j| placeholder(&after[..j]).map(|p| (j, p))) {
            Some((j, p)) => {
                out.push(p);
                rest = &after[j + 1..];
            }
            None => rest = after,
        }
    }
    out
}

/// #171/AK3: Example of a message with a value for every placeholder, chosen by its format (numbers for `int`,
/// `fix…` and `pct…`, a month for `ym`, a list for `lines`, otherwise a nested message). The test of the user
/// interface (`e2e/unit/engine-messages.test.js`) renders the examples with the text table and compares the text.
pub fn example(code: Code) -> Message {
    let mut params: Params = vec![];
    for (name, format) in placeholders(code.template()) {
        if params.iter().any(|(k, _)| *k == name) {
            continue;
        }
        let v = match format {
            "int" | "fix0" | "fix1" | "fix2" => Arg::Num(12345.678),
            "pct0" | "pct1" | "pct2" => Arg::Num(0.0371),
            "ym" => Arg::Text("2031-07".into()),
            "lines" => arg(&[msg!(person_n, n = 1), msg!(person_n, n = 2)]),
            _ => arg(&msg!(person_n, n = 2)),
        };
        params.push((name, v));
    }
    Message::new(code, params)
}

/// Rounded amount with thousands separator `'` («12'500», «-3'000»).
pub fn group(v: f64) -> String {
    let n = v.round() as i64;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\'');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests;
