//! #323: The withdrawal strategy «Eigene Regel» (`custom`): the variables its trees may read, the check and the
//! translation of `withdrawal.custom` (trees in [`crate::expr`]) and the schema of a tree.

use schemars::gen::SchemaGenerator;
use schemars::schema::Schema;
use serde_json::{json, Value};

use crate::expr::{self, Expr, Op, Problem, Scope};
use crate::model::CustomRule;

/// The variables of a spending rule with their meaning (index = position, see [`Var`]).
pub const VARS: [(&str, &str); 15] = [
    ("age", "Age of the first person in years (#218)."),
    ("liquidReal", "Liquid wealth (cash, bonds, stocks) in prices of the start month (#218)."),
    (
        "withdrawalRate",
        "Withdrawal of the last 12 months / liquid wealth; in the first year the months so far extrapolated to 12 (#218).",
    ),
    (
        "fundedRatio",
        "Liquid wealth / remaining gap until the end of the plan (spending minus earned income and pensions, in prices of the start month, without discounting) (#218).",
    ),
    ("stockReturn12m", "Stock return of the last 12 months (0.1 = 10 %); in January the return of the previous year (#218)."),
    ("drawdown", "Distance of the stock index below its highest level so far (0.3 = 30 % below it) (#218)."),
    (
        "liquid",
        "Liquid wealth, nominal, as for the other strategies: cash, bonds and stocks without sale proceeds reserved for a purchase, never below 0.",
    ),
    ("planned", "Planned living costs per year, nominal (planned spending of the month × 12)."),
    ("prevBudget", "Annual withdrawal computed last time (nominal); 0 at the start of the withdrawal."),
    ("initialBudget", "Annual withdrawal at the start of the withdrawal (nominal); 0 at the start itself."),
    ("initialRate", "Initial withdrawal / liquid wealth at the start of the withdrawal; 0 at the start itself."),
    (
        "inflation",
        "Inflation since the withdrawal was last set (0.02 = 2 %): in January the last 12 months, the first January since the start of the withdrawal, 0 when applied during the year.",
    ),
    ("yearsLeft", "Years until the end of the plan (with fractions of months)."),
    ("yearsSinceStart", "Years since the start of the withdrawal (with fractions of months); 0 at the start."),
    ("memory", "Value of the tree `memory` computed last time; 0 at first."),
];

/// Indices of the variables in [`VARS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Var {
    Age,
    LiquidReal,
    WithdrawalRate,
    FundedRatio,
    StockReturn12m,
    Drawdown,
    Liquid,
    Planned,
    PrevBudget,
    InitialBudget,
    InitialRate,
    Inflation,
    YearsLeft,
    YearsSinceStart,
    Memory,
}

/// The names of the variables.
pub fn var_names() -> [&'static str; 15] {
    VARS.map(|(n, _)| n)
}

/// A translated rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub budget: Expr,
    pub memory: Option<Expr>,
}

impl Rule {
    /// Whether one of the trees reads the variable `v`.
    pub fn uses(&self, v: Var) -> bool {
        self.budget.uses(v as usize) || self.memory.as_ref().is_some_and(|m| m.uses(v as usize))
    }
}

/// Checks and translates the rule `r` at the path `path` (`withdrawal.custom`); all problems with the path of the node.
pub fn compile(r: &CustomRule, path: &str) -> Result<Rule, Vec<Problem>> {
    let names = var_names();
    let scope = Scope {
        vars: &names,
        params: &r.params,
    };
    let mut problems = vec![];
    let mut nodes = 0;
    let budget = expr::compile(&r.budget, &format!("{path}.budget"), &scope, &mut nodes, &mut problems);
    let memory = r
        .memory
        .as_ref()
        .map(|m| expr::compile(m, &format!("{path}.memory"), &scope, &mut nodes, &mut problems));
    expr::check_size(path, nodes, &r.params, &mut problems);
    match (budget, memory) {
        (Some(budget), None) if problems.is_empty() => Ok(Rule { budget, memory: None }),
        (Some(budget), Some(Some(m))) if problems.is_empty() => Ok(Rule {
            budget,
            memory: Some(m),
        }),
        _ => Err(problems),
    }
}

const EXPR_DEF: &str = "WithdrawalExpr";

/// Schema of a tree (`withdrawal.custom.budget`): definitions `WithdrawalExpr` (the tree, recursive) and
/// `WithdrawalVariable` (the variables with their meaning).
pub fn schema(gen: &mut SchemaGenerator) -> Schema {
    let defs = gen.definitions_mut();
    if !defs.contains_key(EXPR_DEF) {
        defs.insert(EXPR_DEF.into(), from_json(expr_schema()));
        defs.insert("WithdrawalVariable".into(), from_json(variable_schema()));
    }
    from_json(json!({ "$ref": format!("#/definitions/{EXPR_DEF}") }))
}

/// Like [`schema`] for the optional tree `memory`.
pub fn schema_opt(gen: &mut SchemaGenerator) -> Schema {
    schema(gen)
}

fn from_json(v: Value) -> Schema {
    serde_json::from_value(v).expect("schema of the expression tree")
}

fn expr_schema() -> Value {
    let ops: Vec<String> = Op::ALL
        .iter()
        .map(|o| match o.arity() {
            (lo, hi) if lo == hi => format!("{} ({lo})", o.name()),
            (lo, _) => format!("{} (≥{lo})", o.name()),
        })
        .collect();
    let vars: Vec<&str> = var_names().to_vec();
    json!({
        "description": format!(
            "Expression tree (#323): a number, a variable ({}; see WithdrawalVariable), a parameter \"$name\" from params, or an object with exactly one operator and the list of its arguments: {}. Comparisons give 1 or 0, every number other than 0 counts as true; if = [condition, then, else]. At most {} levels, {} nodes and {} parameters. A result below 0 counts as 0; a result that is not finite keeps the previous withdrawal.",
            vars.join(", "),
            ops.join(", "),
            expr::MAX_DEPTH,
            expr::MAX_NODES,
            expr::MAX_PARAMS
        ),
        "anyOf": [
            { "type": "number" },
            { "type": "string", "pattern": format!("^({})$|^\\$[A-Za-z][A-Za-z0-9_]*$", vars.join("|")) },
            {
                "type": "object",
                "minProperties": 1,
                "maxProperties": 1,
                "propertyNames": { "enum": Op::ALL.iter().map(|o| o.name()).collect::<Vec<_>>() },
                "additionalProperties": {
                    "type": "array",
                    "items": { "$ref": format!("#/definitions/{EXPR_DEF}") }
                }
            }
        ]
    })
}

fn variable_schema() -> Value {
    let alts: Vec<Value> = VARS
        .iter()
        .map(|(n, d)| json!({ "type": "string", "enum": [n], "description": d }))
        .collect();
    json!({ "description": "Variables of a spending rule (#323).", "oneOf": alts })
}

#[cfg(test)]
mod tests;
