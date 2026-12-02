//! Takeover of older plans when loading (#52, #51).
//!
//! [`upgrade`] works on the plan's JSON as the user interface holds it and returns a note for every change,
//! so that nothing is lost silently:
//! - Every person gets the fixed milestones «Bezug Pensionskasse» and «AHV-Bezug» (default 65 years); an age
//!   outside the limits from the settings is set to the nearest limit.
//! - Pension fund and AHV pension refer to these milestones.
//! - The pillar 3a on a mortgage becomes a 3a account of its own of the first person with a payout plan.
//! - #69: The chosen series becomes an investment strategy (index for stocks and bonds).
//! - #100/#101: The parametric model gets the flag `auto` (parameters follow the stock index). If the
//!   plan computes parametrically, its parameters stay (`auto` = false) and a note names the changed computation.
//! - #132: The parametric model gets the flag `sampler` (sampling method). If the plan computes
//!   parametrically, a note names the different random paths.
//! - #190: The AHV gets the marker `thirteenthNoted`. If the plan has an AHV pension, a note names the 13th AHV
//!   pension (from December 2026); the plan stays the same otherwise.
//! - #191: The AHV gets the marker `referenceAge`. An older plan with an AHV payout before or after 65 held the pension
//!   already adjusted; it is converted back to the pension at 65 (amount / (1 − reduction) or / (1 + supplement)),
//!   with a note per person; the simulation computes with about the same pension (reduction and supplement in francs,
//!   for married couples after the cap).
//! - #250: The household gets the marker `marriedNoted`. Before, `married` had no effect for a single person (and was
//!   true by default); such a plan is taken over as single (`married` = false) with a note, so it computes as before.
//! - #264: The living costs get the marker `amortExcluded`. A plan whose living costs include the housing costs
//!   counted the amortization as part of the housing share; its living costs are lowered by the amortization of the
//!   start month (with a note), so that the result stays the same.
//! - #306: Amounts follow inflation as in reality (marker `indexedByDefault`). An older plan keeps its earlier rules:
//!   every amount that stayed nominal (earned income, AHV, tariffs, one-off amounts and deductions, pension fund and
//!   pillar 3a contributions, value and fix costs of a property) gets the exception «nominal», a rent that grew
//!   throughout keeps that (`inflationRent: true`), with a note; the result stays the same.

use std::borrow::Cow;

use serde_json::{json, Map, Value};

use crate::message::Message;
use crate::model::{person_milestone_name, person_milestones, stored_milestone_name, Plan, AHV_NAME, PK_NAME};
use crate::settings::{Limits, DEFAULT_AGE};
use crate::time::YearMonth;

fn ym(v: &Value) -> Option<YearMonth> {
    serde_json::from_value(v.clone()).ok()
}

/// #171: Age with at most one decimal as a parameter (65, 62.5).
fn age_value(y: f64) -> f64 {
    (y * 10.0).round() / 10.0
}

/// Month of a milestone from the JSON (date or age of a person).
fn milestone_month(ms: &Value, births: &[(String, YearMonth)]) -> Option<YearMonth> {
    match ms.get("kind").and_then(Value::as_str) {
        Some("date") => ms.get("date").and_then(ym),
        Some("age") => {
            let person = ms.get("person").and_then(Value::as_str)?;
            let years = ms.get("years").and_then(Value::as_f64)?;
            let birth = births.iter().find(|(id, _)| id == person)?.1;
            Some(birth.plus((years * 12.0).round() as i32))
        }
        _ => None,
    }
}

/// Brings a plan up to date; the notes describe every change.
pub fn upgrade(v: &mut Value) -> Vec<Message> {
    let mut notes = vec![];
    if !v.is_object() {
        return notes;
    }
    let limits: Limits = v
        .get("limits")
        .and_then(|l| serde_json::from_value(l.clone()).ok())
        .unwrap_or_default();
    let births: Vec<(String, YearMonth)> = v
        .pointer("/household/persons")
        .and_then(Value::as_array)
        .map(|ps| {
            ps.iter()
                .filter_map(|p| Some((p.get("id")?.as_str()?.to_string(), p.get("birth").and_then(ym)?)))
                .collect()
        })
        .unwrap_or_default();
    format(v);
    milestones(v, &births, &limits, &mut notes);
    pension_refs(v, &births, &mut notes);
    pillar3a(v, &births, &mut notes);
    strategy(v, &mut notes);
    pictet(v, &mut notes);
    parametric(v, &mut notes);
    sampler(v, &mut notes);
    thirteenth_ahv(v, &mut notes);
    ahv_reference_age(v, &births, &mut notes);
    married(v, &mut notes);
    // #154: last, because `housing` needs a readable plan, and the steps before can only make it readable
    // (e.g. an invalid `returns.series`). Otherwise only the next opening would catch up on the adjustment.
    housing(v, &mut notes);
    // #264: after `housing`, which marks the plans it converts.
    amort_excluded(v, &mut notes);
    // #306: last, it needs a readable plan
    indexation(v, &mut notes);
    notes
}

/// #101: Note when opening a plan that computed parametrically before #100/#101.
pub const PARAMETRIC_NOTE: &str = "Parametric Monte Carlo now also draws bonds and inflation at random, correlated with stocks according to the investment strategy (previously fixed values). Your parameters of the stock model are kept; the suggested values for the stock index are on the “Simulation” tab. The result changes.";

/// #100/#101: Flag `auto` for the parameters of the stock model. Plans that compute parametrically keep their
/// values (with a note, #101/AK6); for all others the values were not in use and from now on follow the
/// stock index.
fn parametric(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(ret) = v.get_mut("returns").and_then(Value::as_object_mut) else {
        return;
    };
    let active = ret.get("source").and_then(Value::as_str) == Some("parametric");
    match ret.get_mut("parametric").and_then(Value::as_object_mut) {
        Some(q) if q.contains_key("auto") => return,
        Some(q) => {
            q.insert("auto".into(), json!(!active));
        }
        // without saved values it computed with the previous default values; these stay
        None if active => {
            let q = serde_json::to_value(crate::model::ParametricParams::default()).unwrap_or_default();
            ret.insert("parametric".into(), q);
        }
        None => {}
    }
    if active {
        notes.push(msg!(note_parametric));
    }
}

/// #132/AK7: Note when opening a plan that computed parametrically before #132.
pub const SAMPLER_NOTE: &str = "Parametric Monte Carlo now generates the random paths with a faster method. The distribution of returns stays the same, but the individual paths are different. The result therefore changes slightly; with the same random seed it remains repeatable.";

/// #132: Flag `sampler` for the parametric model. If it is missing, the plan dates from before #132; if it computes
/// parametrically, it gets a note (not in addition to [`PARAMETRIC_NOTE`], which already names the change).
fn sampler(v: &mut Value, notes: &mut Vec<Message>) {
    let active = v.pointer("/returns/source").and_then(Value::as_str) == Some("parametric");
    let Some(q) = v.pointer_mut("/returns/parametric").and_then(Value::as_object_mut) else {
        return;
    };
    if q.contains_key("sampler") {
        return;
    }
    q.insert("sampler".into(), json!(crate::montecarlo::SAMPLER));
    if active && !notes.iter().any(|n| n == PARAMETRIC_NOTE) {
        notes.push(msg!(note_sampler));
    }
}

/// #190: Note when opening a plan from before the 13th AHV pension.
pub const THIRTEENTH_AHV_NOTE: &str = "From December 2026 the simulation includes the 13th AHV pension: every December one twelfth of the AHV pensions paid in the year in addition. The result may therefore differ from before (more income in retirement).";

/// #190: Marker `pension.ahv.thirteenthNoted`. If it is missing, the plan dates from before the 13th AHV pension; with an AHV
/// pension (person or partner) it gets a note once. Nothing else in the plan changes.
fn thirteenth_ahv(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(ahv) = v.pointer_mut("/pension/ahv").and_then(Value::as_object_mut) else {
        return;
    };
    if ahv.get("thirteenthNoted").and_then(Value::as_bool) == Some(true) {
        return;
    }
    ahv.insert("thirteenthNoted".into(), json!(true));
    let pension = |p: &str| v.pointer(p).and_then(Value::as_f64).unwrap_or(0.0) > 0.0;
    if pension("/pension/ahv/monthly") || pension("/partner/ahv/monthly") {
        notes.push(msg!(note_thirteenth_ahv));
    }
}

/// #250: Note when a plan with a single person is taken over as single.
pub const MARRIED_SINGLE_NOTE: &str = "“Married” now also applies to a single person (tariffs and deductions for married couples). Until now it had no effect with one person; the plan is therefore taken over as unmarried and computes as before. If you are married, tick “Married” under “General”.";

/// #250: Marker `household.marriedNoted`. If it is missing, `married` had no effect for a single person; such a plan
/// with `married` (also by default) becomes single, with a note. Plans with two persons stay the same.
fn married(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(h) = v.pointer_mut("/household").and_then(Value::as_object_mut) else {
        return;
    };
    if h.get("marriedNoted").and_then(Value::as_bool) == Some(true) {
        return;
    }
    h.insert("marriedNoted".into(), json!(true));
    let single = h.get("persons").and_then(Value::as_array).is_some_and(|p| p.len() == 1);
    if single && h.get("married").and_then(Value::as_bool) != Some(false) {
        h.insert("married".into(), json!(false));
        notes.push(msg!(note_married_single));
    }
}

/// #191: Marker `pension.ahv.referenceAge`. If it is missing, the AHV pensions of the plan (person and partner) are the
/// pensions as paid; with a payout before or after 65 they are converted back to the pension at 65, so that the
/// simulation, which now adjusts itself, computes with about the same pension. One note per converted pension.
fn ahv_reference_age(v: &mut Value, births: &[(String, YearMonth)], notes: &mut Vec<Message>) {
    match v.pointer("/pension/ahv").and_then(Value::as_object) {
        None => return,
        Some(o) if o.get("referenceAge").and_then(Value::as_bool) == Some(true) => return,
        Some(_) => {}
    }
    v["pension"]["ahv"]["referenceAge"] = json!(true);
    let multi = births.len() > 1 && v.get("partner").is_some_and(Value::is_object);
    for (i, base) in [(0usize, "/pension/ahv"), (1usize, "/partner/ahv")] {
        let Some((_, birth)) = births.get(i) else {
            continue;
        };
        let Some(old) = v
            .pointer(&format!("{base}/monthly"))
            .and_then(Value::as_f64)
            .filter(|m| *m > 0.0)
        else {
            continue;
        };
        let at = v.pointer(&format!("{base}/at")).and_then(Value::as_str).unwrap_or("");
        let at = v
            .get("milestones")
            .and_then(Value::as_array)
            .and_then(|l| l.iter().find(|m| m.get("id").and_then(Value::as_str) == Some(at)))
            .and_then(|ms| milestone_month(ms, births))
            .or_else(|| ym(&json!(at)));
        let Some(at) = at else {
            continue;
        };
        let offset = crate::ahv::offset(*birth, at);
        let rate = crate::ahv::rate(offset);
        if rate == 0.0 {
            continue;
        }
        let new = reference_amount(old, offset);
        if let Some(m) = v.pointer_mut(&format!("{base}/monthly")) {
            *m = json!(new);
        }
        let who = if multi {
            crate::message::arg(&msg!(suffix_person, n = i + 1))
        } else {
            crate::message::Arg::Null
        };
        notes.push(if rate < 0.0 {
            msg!(note_ahv_early, who = who, rate = -rate, old = old, new = new)
        } else {
            msg!(note_ahv_deferred, who = who, rate = rate, old = old, new = new)
        });
    }
}

/// #191: Pension at 65 (to the centime) for the pension `paid` with a payout `offset` months from 65: of the amounts next
/// to the quotient, the one from which a single person's pension is exactly `paid` again, if there is one.
fn reference_amount(paid: f64, offset: i32) -> f64 {
    let base = crate::ahv::at_reference_age(paid, offset);
    [base, base - 0.01, base + 0.01]
        .into_iter()
        .map(|x| (x * 100.0).round() / 100.0)
        .find(|x| crate::ahv::adjusted(*x, offset) == paid)
        .unwrap_or(base)
}

/// #90: The index «Schweiz (Pictet)» is no longer bundled. Stocks «Schweiz (Pictet)» become
/// «Schweiz (JST)», bonds «Schweiz (Pictet)» become «Eidgenossenschaft 10 Jahre», with a note.
fn pictet(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(s) = v.pointer_mut("/returns/strategy").and_then(Value::as_object_mut) else {
        return;
    };
    let mut parts = vec![];
    if s.get("stocks").and_then(Value::as_str) == Some(PICTET_KEY) {
        s.insert("stocks".into(), json!("chJst"));
        parts.push(msg!(note_pictet_stocks));
    }
    if s.get("bonds").and_then(Value::as_str) == Some(PICTET_KEY) {
        s.insert("bonds".into(), json!("ch"));
        parts.push(msg!(note_pictet_bonds));
    }
    if !parts.is_empty() {
        notes.push(if parts.len() > 1 {
            msg!(note_pictet_both, first = parts[0], second = parts[1])
        } else {
            msg!(note_pictet, parts = parts[0])
        });
    }
}

/// #90: Key of the former index «Schweiz (Pictet)» in the plan file.
const PICTET_KEY: &str = "chPictet";

/// #69: The series of an older plan becomes the investment strategy with the same values. Series without
/// a matching strategy (in USD or own files) are replaced, with a note.
fn strategy(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(ret) = v.get_mut("returns").and_then(Value::as_object_mut) else {
        return;
    };
    if ret.contains_key("strategy") {
        return;
    }
    let series = ret.remove("series").and_then(|s| s.as_str().map(str::to_string));
    let (stocks, bonds) = match series.as_deref() {
        None | Some("library:Shiller CHF.csv") => ("sp500", "usa"),
        Some("library:Shiller CHF + CH-Obligationen.csv") => ("sp500", "ch"),
        // #90: replaced afterwards in `pictet` (with a note).
        Some("library:Pictet CH.csv") => (PICTET_KEY, PICTET_KEY),
        Some("library:Welt (JST).csv") => ("worldJst", "ch"),
        Some("library:Shiller USD.csv") => {
            notes.push(msg!(note_strategy_usd));
            ("sp500", "usa")
        }
        Some(other) => {
            let name = other.strip_prefix(crate::library::PREFIX).unwrap_or(other);
            notes.push(msg!(note_own_series, name = name));
            ("worldJst", "ch")
        }
    };
    ret.insert("strategy".into(), json!({ "stocks": stocks, "bonds": bonds }));
}

/// #69: Note if a plan used the series in USD.
pub const STRATEGY_USD_NOTE: &str = "The time series “Shiller USD” (in USD) is replaced by the investment strategy S&P 500 with US bonds in CHF; all strategies calculate in CHF. The result changes.";

/// #44: The old format identifier (legacy: RetirementPlanner) is replaced by the new one; the content stays the same,
/// hence without a note.
fn format(v: &mut Value) {
    if v.get("format").and_then(Value::as_str) == Some(crate::model::LEGACY_FORMAT) {
        v["format"] = Value::String(crate::model::FORMAT.into());
    }
}

/// #54: Note when opening an older plan; the result may change.
pub const CASH_NOTE: &str = "Cash is now kept at the amount entered until retirement (pension fund payout), adjusted for inflation; a surplus goes to the portfolio. The withdrawal strategy, including “Standard” with its cash reserve, only applies from retirement. The result may therefore change.";

/// #53: Older plans entered the living costs without housing costs. The housing share at the simulation start is added to
/// every value, so that the result stays the same.
fn housing(v: &mut Value, notes: &mut Vec<Message>) {
    if v.pointer("/flows/spendingIncludesHousing").and_then(Value::as_bool) == Some(true) || v.get("flows").is_none() {
        return;
    }
    let Ok(plan) = serde_json::from_value::<Plan>(v.clone()) else {
        return;
    };
    let Ok(r) = crate::resolve::Resolver::new(&plan) else {
        return;
    };
    let w = crate::housing::start_housing(&plan, &r);
    v["flows"]["spendingIncludesHousing"] = json!(true);
    // #264: the share added here already excludes the amortization.
    v["flows"]["amortExcluded"] = json!(true);
    // #54/AK8: same marking of an older plan (before #53/#54).
    notes.push(msg!(note_cash));
    if w <= 0.0 {
        return;
    }
    let add = |x: &mut Value| {
        if let Some(n) = x.as_f64() {
            *x = json!(n + w);
        }
    };
    let s = &mut v["flows"]["spending"];
    if s.is_number() {
        add(s);
    } else {
        if let Some(x) = s.get_mut("value") {
            add(x);
        }
        if let Some(rows) = s.get_mut("rows").and_then(Value::as_array_mut) {
            for row in rows {
                if let Some(x) = row.get_mut("value") {
                    add(x);
                }
            }
        }
    }
    notes.push(msg!(note_spending_includes_housing, housing = w));
}

/// #264: Marker `flows.amortExcluded`. If it is missing and the living costs include the housing costs, the plan
/// deducted the amortization of the start month as part of the housing share; every value of the living costs is
/// lowered by it, so that the living costs without housing stay the same. A plan without housing costs in the living
/// costs only gets the marker, so that switching them on later does not lower anything.
fn amort_excluded(v: &mut Value, notes: &mut Vec<Message>) {
    let Some(f) = v.get("flows").and_then(Value::as_object) else {
        return;
    };
    if f.get("amortExcluded").and_then(Value::as_bool) == Some(true) {
        return;
    }
    if f.get("spendingIncludesHousing").and_then(Value::as_bool) == Some(true) {
        // An unreadable plan stays unmarked; a later opening catches up on the adjustment.
        let Ok(plan) = serde_json::from_value::<Plan>(v.clone()) else {
            return;
        };
        let Ok(r) = crate::resolve::Resolver::new(&plan) else {
            return;
        };
        let a = crate::housing::start_amortization(&plan, &r);
        if a > 0.0 {
            map_series(&mut v["flows"]["spending"], 1.0, -a);
            notes.push(msg!(note_amort_excluded, amort = a));
        }
    }
    v["flows"]["amortExcluded"] = json!(true);
}

/// #264: Maps every value of a series (JSON) to `c · x + d`, so that the series follows the map at every point in
/// time (all forms of #217 interpolate linearly or in steps). A factor course keeps its form: the base becomes
/// `c · base + d` and the factors follow; with a base of 0 the factor course becomes the series itself. The 0 before
/// the first row of a series in steps stays.
fn map_series(s: &mut Value, c: f64, d: f64) {
    let map = |x: &mut Value| {
        if let Some(n) = x.as_f64() {
            *x = json!(c * n + d);
        }
    };
    if s.is_number() {
        map(s);
        return;
    }
    if s.get("mode").and_then(Value::as_str) == Some("factor") {
        let base = s.get("base").and_then(Value::as_f64).unwrap_or(0.0);
        let new = c * base + d;
        let Some(inner) = s.get_mut("factor") else {
            return;
        };
        if new.abs() > 1e-9 {
            map_series(inner, c * base / new, d / new);
            s["base"] = json!(new);
        } else {
            let mut inner = inner.take();
            map_series(&mut inner, c * base, d);
            *s = inner;
        }
        return;
    }
    if let Some(x) = s.get_mut("value") {
        map(x);
    }
    for key in ["start", "end"] {
        if let Some(x) = s.get_mut(key).and_then(|p| p.get_mut("value")) {
            map(x);
        }
    }
    for key in ["rows", "points"] {
        for row in s.get_mut(key).and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(x) = row.get_mut("value") {
                map(x);
            }
        }
    }
}

/// #51: fixed milestones per person, names and limits. #170: the fixed milestones store no name; the German
/// default names of `start` and `end` are removed, a name of its own stays.
#[allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    reason = "conversion of older plans: one step per earlier form of the milestones"
)]
fn milestones(v: &mut Value, births: &[(String, YearMonth)], limits: &Limits, notes: &mut Vec<Message>) {
    if !v.get("milestones").is_some_and(Value::is_array) {
        v["milestones"] = json!([]);
    }
    for ms in v["milestones"].as_array_mut().expect("Liste") {
        let id = ms.get("id").and_then(Value::as_str).unwrap_or("");
        if !matches!(id, "start" | "end") {
            continue;
        }
        let default = stored_milestone_name(id);
        if ms.get("name").and_then(Value::as_str) == default.as_deref() {
            if let Some(o) = ms.as_object_mut() {
                o.remove("name");
            }
        }
    }
    for (i, (pid, birth)) in births.iter().take(2).enumerate() {
        let (pk, ahv) = person_milestones(i);
        for (id, base, lo, hi) in [
            (pk, PK_NAME, limits.pk_min, limits.pk_max),
            (ahv, AHV_NAME, limits.ahv_min, limits.ahv_max),
        ] {
            let name = person_milestone_name(base, i);
            let name_msg = crate::model::fixed_milestone_message(id);
            let list = v["milestones"].as_array_mut().expect("Liste");
            let Some(ms) = list
                .iter_mut()
                .find(|m| m.get("id").and_then(Value::as_str) == Some(id))
            else {
                // Insert before the end of the simulation, otherwise at the end.
                let at = list
                    .iter()
                    .position(|m| m.get("id").and_then(Value::as_str) == Some("end"))
                    .unwrap_or(list.len());
                list.insert(
                    at,
                    json!({ "id": id, "kind": "age", "person": pid, "years": DEFAULT_AGE }),
                );
                notes.push(msg!(
                    note_milestone_added,
                    name = name_msg,
                    years = age_value(DEFAULT_AGE)
                ));
                continue;
            };
            // #170: no stored name; the name comes from the id (#51: an older name is replaced with a note)
            let old_name = ms.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            if !old_name.is_empty() && old_name != name {
                notes.push(msg!(note_milestone_renamed, old = old_name, name = name_msg));
            }
            if let Some(o) = ms.as_object_mut() {
                o.remove("name");
            }
            let other_person = ms.get("kind").and_then(Value::as_str) == Some("age")
                && ms.get("person").and_then(Value::as_str) != Some(pid.as_str());
            let age = if other_person {
                None
            } else {
                milestone_month(ms, births).map(|m| f64::from(birth.until(m)) / 12.0)
            };
            let fixed = match age {
                None => Some(DEFAULT_AGE),
                Some(a) if a < lo - 1e-9 => Some(lo),
                Some(a) if a > hi + 1e-9 => Some(hi),
                Some(_) => None,
            };
            if let Some(years) = fixed {
                let o = ms.as_object_mut().expect("Objekt");
                o.remove("date");
                o.insert("kind".into(), json!("age"));
                o.insert("person".into(), json!(pid));
                o.insert("years".into(), json!(years));
                notes.push(match age {
                    Some(a) => msg!(
                        note_milestone_age_limited,
                        name = name_msg,
                        age = age_value(a),
                        lo = age_value(lo),
                        hi = age_value(hi),
                        years = age_value(years)
                    ),
                    None => msg!(note_milestone_own_person, name = name_msg, years = age_value(years)),
                });
            }
        }
    }
}

/// #51: Pension fund and AHV pension refer to the fixed milestones of the person.
fn pension_refs(v: &mut Value, births: &[(String, YearMonth)], notes: &mut Vec<Message>) {
    for (i, base) in [(0usize, "/pension"), (1usize, "/partner")] {
        if i >= births.len() {
            continue;
        }
        let (pk, ahv) = person_milestones(i);
        for (key, id) in [("pk", pk), ("ahv", ahv)] {
            let Some(o) = v.pointer_mut(&format!("{base}/{key}")).and_then(Value::as_object_mut) else {
                continue;
            };
            let old = o.get("at").and_then(Value::as_str).unwrap_or("").to_string();
            if old != id {
                o.insert("at".into(), json!(id));
                let ms = crate::model::fixed_milestone_message(id);
                notes.push(if key == "pk" {
                    msg!(note_pk_reference, milestone = ms, old = old)
                } else {
                    msg!(note_ahv_reference, milestone = ms, old = old)
                });
            }
        }
    }
}

/// #52: Pillar 3a on a mortgage becomes a 3a account of its own of the first person.
#[allow(
    clippy::too_many_lines,
    reason = "conversion of older plans: the pillar 3a on a mortgage becomes an account of its own, field by field"
)]
fn pillar3a(v: &mut Value, births: &[(String, YearMonth)], notes: &mut Vec<Message>) {
    let Some((pid, _)) = births.first().cloned() else {
        return;
    };
    let month_of = |v: &Value, r: &str| -> Option<YearMonth> {
        if let Ok(m) = r.parse::<YearMonth>() {
            return Some(m);
        }
        let list = v.get("milestones").and_then(Value::as_array);
        match list.and_then(|l| l.iter().find(|m| m.get("id").and_then(Value::as_str) == Some(r))) {
            Some(ms) => milestone_month(ms, births),
            // Fixed milestone of the first person missing in the file: default age.
            None if r == person_milestones(0).0 || r == person_milestones(0).1 => {
                births.first().map(|b| b.1.plus((DEFAULT_AGE * 12.0) as i32))
            }
            None => None,
        }
    };
    let ahv_at = month_of(v, person_milestones(0).1);
    let mut found: Vec<(String, Map<String, Value>, bool)> = vec![];
    if let Some(props) = v.pointer_mut("/realestate/properties").and_then(Value::as_array_mut) {
        for p in props {
            let name = p.get("name").and_then(Value::as_str).unwrap_or("Immobilie").to_string();
            let Some(mg) = p.get_mut("mortgage").and_then(Value::as_object_mut) else {
                continue;
            };
            let indirect = mg.get("tranches").and_then(Value::as_array).is_some_and(|ts| {
                ts.iter()
                    .flat_map(|t| t.get("periods").and_then(Value::as_array).into_iter().flatten())
                    .any(|d| {
                        d.get("amortMode").and_then(Value::as_str) == Some("indirect")
                            && d.get("amort").and_then(Value::as_f64).unwrap_or(0.0) > 0.0
                    })
            });
            if let Some(Value::Object(pa)) = mg.remove("pillar3a") {
                // An empty account without indirect amortization contributes nothing (the user interface used to create it).
                if !indirect && pa.get("balance").and_then(Value::as_f64).unwrap_or(0.0) <= 0.0 {
                    continue;
                }
                found.push((name, pa, indirect));
            }
        }
    }
    if found.is_empty() {
        return;
    }
    if !v.get("pillar3a").is_some_and(Value::is_array) {
        v["pillar3a"] = json!([]);
    }
    for (name, pa, indirect) in found {
        let balance = pa.get("balance").and_then(Value::as_f64).unwrap_or(0.0);
        let rate = pa.get("rate").and_then(Value::as_f64).unwrap_or(0.0);
        let mut usage = pa.get("use").and_then(Value::as_str).unwrap_or("repay").to_string();
        if usage == "repay" && !indirect {
            usage = "wealth".into();
            notes.push(msg!(note_pillar3a_repay_to_wealth, name = name));
        }
        let payout = pa.get("payout").and_then(Value::as_str).unwrap_or("never").to_string();
        let mut entry = None;
        let text;
        match (month_of(v, &payout), ahv_at) {
            (Some(m), Some(a)) if m >= a => {
                text = msg!(note_pillar3a_account_rest_at_ahv, name = name);
            }
            (Some(m), Some(a)) => {
                let earliest = a.plus(-60);
                let date = m.max(earliest);
                if date > m {
                    text = msg!(note_pillar3a_account_moved, name = name, old = m, date = date);
                } else {
                    text = msg!(note_pillar3a_account_payout, name = name, date = date);
                }
                entry = Some(json!({ "date": date, "use": usage }));
            }
            _ => text = msg!(note_pillar3a_account_no_date, name = name),
        }
        notes.push(text);
        let list = v["pillar3a"].as_array_mut().expect("Liste");
        match list
            .iter_mut()
            .find(|a| a.get("person").and_then(Value::as_str) == Some(pid.as_str()))
        {
            Some(acc) => {
                let b = acc.get("balance").and_then(Value::as_f64).unwrap_or(0.0);
                acc["balance"] = json!(b + balance);
                if let Some(e) = entry {
                    if !acc.get("payouts").is_some_and(Value::is_array) {
                        acc["payouts"] = json!([]);
                    }
                    acc["payouts"].as_array_mut().expect("Liste").push(e);
                }
                notes.push(msg!(
                    note_pillar3a_merged,
                    rate = acc.get("rate").and_then(Value::as_f64).unwrap_or(0.0)
                ));
            }
            None => list.push(json!({
                "person": pid, "balance": balance, "rate": rate, "contribution": 0,
                "payouts": entry.map_or(vec![], |e| vec![e]), "use": usage
            })),
        }
    }
}

/// Plan with deprecated pillar 3a on the mortgage: taken over as when loading (for calls with finished plans,
/// e.g. from tests). Otherwise unchanged.
pub fn normalized(plan: &Plan) -> Cow<'_, Plan> {
    let legacy = plan
        .realestate
        .properties
        .iter()
        .any(|p| p.mortgage.as_ref().is_some_and(|m| m.pillar3a.is_some()));
    if !legacy {
        return Cow::Borrowed(plan);
    }
    let mut v = serde_json::to_value(plan).expect("serialisierbar");
    let births: Vec<(String, YearMonth)> = plan.household.persons.iter().map(|p| (p.id.clone(), p.birth)).collect();
    pillar3a(&mut v, &births, &mut vec![]);
    // Impossible values (such as an age of a billion years) cannot be taken over; the validation reports them.
    match serde_json::from_value::<Plan>(v) {
        Ok(mut p) => {
            p.limits = plan.limits;
            Cow::Owned(p)
        }
        Err(_) => Cow::Borrowed(plan),
    }
}

/// #306: Marker `indexedByDefault`. An older plan without it gets its earlier rules as explicit flags: an exception
/// «nominal» (`false`) for every amount of the plan that did not grow with inflation, `inflationRent: true` for a rent
/// that grew throughout; then the marker. Amounts the plan does not have (no one-off amounts, no contributions, …) get
/// no exception, they follow the new rules once entered. An unreadable plan stays unmarked (a later opening catches
/// up).
#[allow(
    clippy::too_many_lines,
    reason = "conversion of older plans: one rule per kind of amount that did not grow with inflation"
)]
pub fn indexation(v: &mut Value, notes: &mut Vec<Message>) {
    if v.get("indexedByDefault").and_then(Value::as_bool) == Some(true) || v.get("flows").is_none() {
        return;
    }
    let Ok(plan) = serde_json::from_value::<Plan>(v.clone()) else {
        return;
    };
    let ix = crate::indexation::Indexation::of(&plan);
    let mut flags: Vec<(String, &str, bool)> = vec![];
    let mut nominal = |cond: bool, ptr: &str, key: &'static str| {
        if cond {
            flags.push((ptr.to_string(), key, false));
        }
    };
    let partner = plan.partner.as_ref();
    nominal(!ix.spending, "/flows", "spendingIndexed");
    nominal(
        !ix.income[0] && !series_zero(&plan.flows.income),
        "/flows",
        "incomeIndexed",
    );
    nominal(!ix.extras && !plan.flows.extras.is_empty(), "/flows", "extrasIndexed");
    nominal(
        !ix.pk_contribution[0] && !series_zero(&plan.pension.pk.contribution),
        "/pension/pk",
        "contributionIndexed",
    );
    nominal(!ix.ahv[0] && plan.pension.ahv.monthly != 0.0, "/pension/ahv", "indexed");
    if let Some(q) = partner {
        nominal(!ix.income[1] && !series_zero(&q.income), "/partner", "incomeIndexed");
        nominal(
            !ix.pk_contribution[1] && !series_zero(&q.pk.contribution),
            "/partner/pk",
            "contributionIndexed",
        );
        nominal(!ix.ahv[1] && q.ahv.monthly != 0.0, "/partner/ahv", "indexed");
    }
    nominal(!ix.taxes, "/taxes", "indexed");
    let pillar3a = plan.taxes.deduct_pillar3a || plan.pillar3a.iter().any(|a| a.contribution > 0.0);
    nominal(!ix.pillar3a_max && pillar3a, "/taxes", "pillar3aMaxIndexed");
    nominal(
        !ix.one_off && !plan.taxes.one_off_deductions.is_empty(),
        "/taxes",
        "oneOffIndexed",
    );
    nominal(
        !ix.one_off_wealth && !plan.taxes.one_off_wealth_deductions.is_empty(),
        "/taxes",
        "oneOffWealthIndexed",
    );
    for (j, a) in plan.pillar3a.iter().enumerate() {
        nominal(
            !ix.pillar3a[j] && a.contribution > 0.0,
            &format!("/pillar3a/{j}"),
            "contributionIndexed",
        );
    }
    for (i, p) in plan.household.persons.iter().enumerate() {
        nominal(
            !ix.care[i] && p.care_home.is_some(),
            &format!("/household/persons/{i}/careHome"),
            "indexed",
        );
    }
    let mut always = vec![];
    for (i, (p, pi)) in plan.realestate.properties.iter().zip(&ix.properties).enumerate() {
        let ptr = format!("/realestate/properties/{i}");
        if p.status == crate::model::PropertyStatus::Rent {
            match pi.rent {
                crate::indexation::RentIndexation::Always => always.push(ptr),
                _ => nominal(true, &ptr, "inflationRent"),
            }
        } else {
            nominal(!pi.value, &ptr, "inflationValue");
            nominal(!pi.fix_costs, &ptr, "inflationFixCosts");
        }
    }
    // a rent that grows throughout is the earlier rule (`true`); only a flag that changes asks for the note
    flags.extend(always.into_iter().map(|ptr| (ptr, "inflationRent", true)));
    let mut changed = false;
    for (ptr, key, val) in flags {
        if let Some(o) = v.pointer_mut(&ptr).and_then(Value::as_object_mut) {
            if o.get(key).and_then(Value::as_bool) != Some(val) {
                changed = true;
            }
            o.insert(key.to_string(), json!(val));
        }
    }
    v["indexedByDefault"] = json!(true);
    if changed {
        notes.push(msg!(note_indexation));
    }
}

/// #306: A series (earned income, contributions) that is 0 throughout.
fn series_zero(s: &crate::model::Series) -> bool {
    use crate::model::{Series, SeriesDef};
    match s {
        Series::Number(x) => *x == 0.0,
        Series::Def(SeriesDef::Const { value }) => *value == 0.0,
        Series::Def(SeriesDef::Timed { rows }) => rows.iter().all(|r| r.value == 0.0),
        Series::Def(SeriesDef::Linear { start, end }) => start.value == 0.0 && end.value == 0.0,
        Series::Def(SeriesDef::Table { points, .. }) => points.iter().all(|p| p.value == 0.0),
        Series::Def(SeriesDef::Factor { base, .. }) => *base == 0.0,
    }
}

#[cfg(test)]
mod tests;
