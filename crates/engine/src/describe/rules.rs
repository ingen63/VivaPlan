//! #327: Section `rules` of the catalog: the own withdrawal rule as an expression tree (#323): its shape, the nodes,
//! the variables, the limits and the fixed strategies as trees (the templates in `assets/rules/`).

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::answer::{item, Item, Rules};
use crate::expr::{self, Op};

/// The fixed strategies as trees with their default parameters (#323/AK4: they give the values of the strategies).
pub const TEMPLATES: [(&str, &str); 4] = [
    ("fixed_rate", include_str!("../../assets/rules/fixed_rate.json")),
    ("vpw", include_str!("../../assets/rules/vpw.json")),
    ("endowment", include_str!("../../assets/rules/endowment.json")),
    ("guardrails", include_str!("../../assets/rules/guardrails.json")),
];

/// Meaning of an operator.
fn op_meaning(op: Op) -> &'static str {
    match op {
        Op::Add => "sum",
        Op::Sub => "a − b",
        Op::Mul => "product",
        Op::Div => "a / b",
        Op::Pow => "a to the power of b",
        Op::Min => "smallest argument",
        Op::Max => "largest argument",
        Op::Clamp => "[x, lo, hi]: x limited to lo..hi",
        Op::Neg => "−a",
        Op::Abs => "absolute value",
        Op::Gt => "a > b: 1 or 0",
        Op::Ge => "a ≥ b: 1 or 0",
        Op::Lt => "a < b: 1 or 0",
        Op::Le => "a ≤ b: 1 or 0",
        Op::And => "all arguments true: 1 or 0",
        Op::Or => "one argument true: 1 or 0",
        Op::Not => "1 if a is 0, else 0",
        Op::If => "[condition, then, else]: computes only the chosen branch",
    }
}

/// The section `rules`.
pub(super) fn rules() -> Rules {
    let nodes: Vec<Item> = Op::ALL
        .iter()
        .map(|&o| {
            let args = match o.arity() {
                (lo, hi) if lo == hi => format!("{lo}"),
                (lo, _) => format!("≥{lo}"),
            };
            item(o.name(), format!("({args}) {}", op_meaning(o)))
        })
        .collect();
    let variables = crate::custom::VARS
        .iter()
        .map(|&(n, m)| item(n, m.trim_end_matches(" (#218).").trim_end_matches('.')))
        .collect();
    let strategies: BTreeMap<&'static str, Value> = TEMPLATES
        .iter()
        .map(|&(n, t)| (n, serde_json::from_str(t).expect("template of a rule")))
        .collect();
    Rules {
        notes: vec![
            "Own withdrawal rule: withdrawal.strategy custom with withdrawal.custom {params, budget, memory}; set it \
             with plan_set or in an experiment (set), vary its parameters as withdrawal.custom.params.<name>.",
            "budget: the annual withdrawal (nominal), computed at the start of the withdrawal and every January; floor \
             and ceiling apply afterwards. Below 0 counts as 0; a result that is not finite keeps the previous one.",
            "memory (optional): its value is the variable memory next time (0 at first), e.g. a counter or a peak.",
            "A node is a number, a variable, a parameter \"$name\" of params or {\"<node>\": [arguments]}. Every \
             number other than 0 counts as true.",
            "plan_validate checks a rule and names the path of a wrong node with the valid names.",
            "strategies: the fixed strategies as trees with their defaults; start from one and change it.",
            "Rules decide the withdrawal only; the investment stays the field wealth.stockShare.",
        ],
        shape: json!({ "withdrawal.strategy": "custom", "withdrawal.custom": {
            "params": { "rate": 0.04, "least": 0.8 },
            "budget": { "max": [ { "mul": ["$least", "planned"] }, { "mul": ["$rate", "liquid"] } ] } } }),
        nodes,
        variables,
        limits: json!({ "maxDepth": expr::MAX_DEPTH, "maxNodes": expr::MAX_NODES, "maxParams": expr::MAX_PARAMS }),
        strategies,
    }
}
