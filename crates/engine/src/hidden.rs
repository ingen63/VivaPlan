//! #333: Fields of the plan that the app does not show as an input, and the translation of the computing helper
//! `flows.spendingFactor` into fields the app shows.
//!
//! The AI (`vivaplan mcp`) may vary such fields in an experiment (`evaluate`), but what it takes over into the plan and
//! shows to the user changes only fields the app shows: `plan_set` refuses a field of the list and names the field to
//! change instead, `plan_apply` translates the factor (AK2, AK3).

use crate::message::Message;
use crate::model::{Plan, Series, SeriesDef, Strategy};
use serde::Serialize;
use serde_json::{json, Value};

/// Why a field has no input in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Purpose {
    /// Set by the program (version, markers of an upgrade).
    Program,
    /// Helper of a variation: only for the computation of experiments.
    Computation,
    /// Value of the plan without an input in the app (file or AI only).
    NoInput,
    /// Value of a template or of the tax data file.
    Template,
    /// Only in older plans.
    Legacy,
}

/// A field of the schema without an input in the app. `path` uses `*` for a list index.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenField {
    pub path: &'static str,
    pub purpose: Purpose,
    /// What the field is for.
    pub why: &'static str,
    /// Field(s) the app shows that a change should go to instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instead: Option<&'static str>,
    /// Value that means «not used»: with another value the app shows a hint when opening the plan (AK6).
    #[serde(skip)]
    pub neutral: Option<f64>,
}

const fn field(
    path: &'static str,
    purpose: Purpose,
    why: &'static str,
    instead: Option<&'static str>,
    neutral: Option<f64>,
) -> HiddenField {
    HiddenField {
        path,
        purpose,
        why,
        instead,
        neutral,
    }
}

/// #333/AK1: all fields of the schema the app does not show as an input, with their purpose. A test fails if a new
/// field of the schema neither has an input in the app nor is listed here.
pub const HIDDEN: &[HiddenField] = &[
    field("format", Purpose::Program, "Version of the file format.", None, None),
    field(
        "indexedByDefault",
        Purpose::Program,
        "Marker: missing inflation flags mean yes.",
        None,
        None,
    ),
    field(
        "flows.spendingFactor",
        Purpose::Computation,
        "Factor on the living costs without housing; helper of the variation «spending» in experiments.",
        Some("withdrawal.floor and withdrawal.ceiling (strategies with a withdrawal rate) or flows.spending"),
        Some(1.0),
    ),
    field(
        "flows.savings",
        Purpose::NoInput,
        "Further inflows per month (not taxable); no input in the app.",
        Some("flows.extras (one-off amounts) or flows.income"),
        Some(0.0),
    ),
    field(
        "flows.amortExcluded",
        Purpose::Program,
        "Marker of the upgrade: the housing share no longer contains the amortization.",
        None,
        None,
    ),
    field(
        "flows.spendingIncludesHousing",
        Purpose::Program,
        "Marker: the spending includes the housing costs (set when opening older plans).",
        Some("flows.spending"),
        None,
    ),
    field(
        "household.marriedNoted",
        Purpose::Program,
        "Marker: the note on «married» was shown.",
        None,
        None,
    ),
    field(
        "*.ahv.referenceAge",
        Purpose::Program,
        "Marker: the pension is already adjusted to the reference age.",
        None,
        None,
    ),
    field(
        "*.ahv.thirteenthNoted",
        Purpose::Program,
        "Marker: the 13th AHV pension was noted.",
        None,
        None,
    ),
    field(
        "realestate.affordability.wealthContribution",
        Purpose::Program,
        "Fixed share of the free wealth in the affordability.",
        None,
        None,
    ),
    field(
        "realestate.properties.*.inflation",
        Purpose::Legacy,
        "Inflation flag of older plans (replaced by the single flags).",
        Some("realestate.properties.*.inflationValue, realestate.properties.*.inflationRent, realestate.properties.*.inflationFixCosts"),
        None,
    ),
    field(
        "withdrawal.custom.budget",
        Purpose::NoInput,
        "#323: tree of the own rule (strategy «Eigene Regel»), from the file or the AI; the app shows it with #328.",
        Some("withdrawal.strategy"),
        None,
    ),
    field(
        "withdrawal.custom.memory",
        Purpose::NoInput,
        "#323: tree of the value kept for the next year of the own rule, from the file or the AI; the app shows it with #328.",
        Some("withdrawal.strategy"),
        None,
    ),
    field(
        "returns.saronSeries",
        Purpose::NoInput,
        "Series of the SARON (library file); no input in the app.",
        Some("returns.fixed.saron"),
        None,
    ),
    field(
        "returns.parametric.sampler",
        Purpose::Program,
        "Method of the random sampling (set by the program).",
        None,
        None,
    ),
    field(
        "withdrawal.buckets.reserveMonths",
        Purpose::Program,
        "Cash reserve of the bucket strategy (fixed).",
        Some("withdrawal.buckets.cashYears"),
        None,
    ),
    field(
        "taxes.propertyGain.allowance",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.durationAbove",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.gainDuration",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.longBrackets",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.maxShare",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.rateCurve",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.returnBounds",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.returnMaxDuration",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.shortSurcharge",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
    field(
        "taxes.propertyGain.uniformAbove",
        Purpose::Template,
        "Value of the template of the property gains tax.",
        Some("taxes.propertyGain.model (template of the property gains tax in the section Taxes)"),
        None,
    ),
];

/// Whether `path` (with list indices as numbers, or `*`) matches the pattern `pattern` (with `*`).
fn matches(pattern: &str, path: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (pattern.split('.').collect(), path.split('.').collect());
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y || *x == "*" || *y == "*")
}

/// The entry of the list for a field path (`flows.spendingFactor`, `realestate.properties.0.inflation`); a step of a
/// course (`path@…`) counts as the field. Subfields of a listed field count as the field.
pub fn find(path: &str) -> Option<&'static HiddenField> {
    let path = path.split('@').next().unwrap_or(path);
    HIDDEN.iter().find(|h| {
        matches(h.path, path)
            || (path.len() > h.path.len()
                && path.as_bytes()[h.path.len()] == b'.'
                && matches(h.path, &path[..h.path.len()]))
    })
}

/// #333/AK6: hidden fields of a plan whose value is not neutral, with their value (for the hint when opening).
pub fn deviations(plan: &Value) -> Vec<Value> {
    HIDDEN
        .iter()
        .filter_map(|h| {
            let neutral = h.neutral?;
            let keys: Vec<&str> = h.path.split('.').collect();
            let v = keys.iter().try_fold(plan, |v, k| v.get(*k))?;
            let x = match v {
                Value::Number(n) => n.as_f64(),
                Value::Object(o) if o.get("mode") == Some(&json!("const")) => o.get("value").and_then(Value::as_f64),
                Value::Null => None,
                _ => Some(f64::NAN),
            };
            match x {
                Some(x) if (x - neutral).abs() < 1e-12 => None,
                None => None,
                _ => Some(json!({ "path": h.path, "value": v, "neutral": neutral, "why": h.why })),
            }
        })
        .collect()
}

/// Result of translating `flows.spendingFactor` into visible fields: assignments `path=value` and notes for the AI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Translation {
    pub assignments: Vec<String>,
    pub notes: Vec<String>,
}

/// `x` on a multiple of `step`; halves up, also where the product lies just below in binary (1.5 × 0.85).
fn round_to(x: f64, step: f64) -> f64 {
    let n = (x / step + 1e-9).round();
    (n * step * 1e6).round() / 1e6
}

/// The spending series with every value `v` replaced by `(v − share) × f + share` (whole amounts).
fn scaled(series: &Series, share: f64, f: f64) -> Value {
    let t = |v: f64| json!(round_to((v - share) * f + share, 1.0));
    match series {
        Series::Number(x) => t(*x),
        Series::Def(def) => {
            let mut v = serde_json::to_value(def).unwrap_or(Value::Null);
            match def {
                SeriesDef::Const { value } => v["value"] = t(*value),
                SeriesDef::Timed { rows } => {
                    for (i, r) in rows.iter().enumerate() {
                        v["rows"][i]["value"] = t(r.value);
                    }
                }
                SeriesDef::Linear { start, end } => {
                    v["start"]["value"] = t(start.value);
                    v["end"]["value"] = t(end.value);
                }
                SeriesDef::Table { points, .. } => {
                    for (i, p) in points.iter().enumerate() {
                        v["points"][i]["value"] = t(p.value);
                    }
                }
                SeriesDef::Factor { base, .. } => v["base"] = t(*base),
            }
            v
        }
    }
}

/// #333/AK3: translates the factor `f` on the living costs into fields the app shows, so that the simulation gives
/// the same result (up to rounding; #362: the simulation applies the factor the same way):
/// - strategy with a withdrawal rate (guardrails, fixed rate, VPW, endowment, 3 buckets with guardrails): floor and
///   ceiling of the living costs times `f`, on whole percent; the spending stays.
/// - strategy with planned spending (standard, 3 buckets without guardrails): the spending without the housing share
///   times `f`, on whole amounts.
pub fn translate_spending_factor(plan: &Value, f: f64) -> Result<Translation, Message> {
    let p: Plan = serde_json::from_value(plan.clone()).map_err(|e| msg!(raw_error, detail = e.to_string()))?;
    let mut out = Translation::default();
    if (f - 1.0).abs() < 1e-12 {
        return Ok(out);
    }
    let w = &p.withdrawal;
    let rate = matches!(
        w.strategy,
        Strategy::Guardrails | Strategy::FixedRate | Strategy::Vpw | Strategy::Endowment | Strategy::Custom
    ) || w.buckets_with_guardrails();
    if rate {
        let mut any = false;
        for (name, v) in [("floor", w.floor), ("ceiling", w.ceiling)] {
            let Some(x) = v.filter(|x| *x > 0.0) else { continue };
            any = true;
            let exact = x * f;
            let new = round_to(exact, 0.01);
            out.assignments.push(format!("withdrawal.{name}={new}"));
            out.notes.push(format!(
                "withdrawal.{name}: {:.0} % × factor {f} = {:.2} %, rounded to {:.0} %",
                x * 100.0,
                exact * 100.0,
                new * 100.0
            ));
        }
        if !any {
            out.notes.push(format!(
                "The factor {f} has no effect with a strategy with a withdrawal rate without floor or ceiling: nothing taken over"
            ));
        }
    } else {
        let share = match crate::resolve::Resolver::new(&p) {
            Ok(r) if p.flows.spending_includes_housing => crate::housing::start_housing(&p, &r),
            _ => 0.0,
        };
        out.assignments
            .push(format!("flows.spending={}", scaled(&p.flows.spending, share, f)));
        out.notes.push(format!(
            "flows.spending: (spending − housing share {share:.0}) × factor {f} + housing share, on whole amounts"
        ));
    }
    Ok(out)
}
