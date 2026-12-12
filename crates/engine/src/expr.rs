//! #323: Expression trees in JSON: rules of the plan as structured data, never formulas as text or scripts. A node is
//! a number, a variable (a text such as `"liquid"`), a parameter (`"$rate"`) or an operator: an object with exactly
//! one key and the list of its arguments, for example `{"max": [0, {"mul": ["$rate", "liquid"]}]}`. The argument `i`
//! of an operator `op` at the path `p` has the path `p.op[i]`.
//!
//! [`compile`] checks a tree against the variables and parameters of its context (the spending rule of #323, later
//! the investment of #324) and translates it into the form that [`Expr::eval`] computes: parameters become numbers,
//! variables indices into the values the caller passes. Comparisons give 1 or 0, every number other than 0 counts as
//! true; `if` computes only the chosen branch. A NaN in a comparison or condition gives NaN, so that the caller sees
//! a result that is not finite.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::message::Message;

/// At most this many levels (the root is level 1).
pub const MAX_DEPTH: usize = 32;
/// At most this many nodes in all trees of a rule together.
pub const MAX_NODES: usize = 500;
/// At most this many named parameters.
pub const MAX_PARAMS: usize = 20;

/// Operators of a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Min,
    Max,
    Clamp,
    Neg,
    Abs,
    Gt,
    Ge,
    Lt,
    Le,
    And,
    Or,
    Not,
    If,
}

impl Op {
    pub const ALL: [Op; 18] = [
        Op::Add,
        Op::Sub,
        Op::Mul,
        Op::Div,
        Op::Pow,
        Op::Min,
        Op::Max,
        Op::Clamp,
        Op::Neg,
        Op::Abs,
        Op::Gt,
        Op::Ge,
        Op::Lt,
        Op::Le,
        Op::And,
        Op::Or,
        Op::Not,
        Op::If,
    ];

    /// The key of the operator in JSON.
    pub fn name(self) -> &'static str {
        match self {
            Op::Add => "add",
            Op::Sub => "sub",
            Op::Mul => "mul",
            Op::Div => "div",
            Op::Pow => "pow",
            Op::Min => "min",
            Op::Max => "max",
            Op::Clamp => "clamp",
            Op::Neg => "neg",
            Op::Abs => "abs",
            Op::Gt => "gt",
            Op::Ge => "ge",
            Op::Lt => "lt",
            Op::Le => "le",
            Op::And => "and",
            Op::Or => "or",
            Op::Not => "not",
            Op::If => "if",
        }
    }

    pub fn parse(name: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|o| o.name() == name)
    }

    /// Number of arguments: at least, at most.
    pub fn arity(self) -> (usize, usize) {
        match self {
            Op::Add | Op::Mul | Op::Min | Op::Max | Op::And | Op::Or => (2, usize::MAX),
            Op::Sub | Op::Div | Op::Pow | Op::Gt | Op::Ge | Op::Lt | Op::Le => (2, 2),
            Op::Neg | Op::Abs | Op::Not => (1, 1),
            Op::Clamp | Op::If => (3, 3),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Num(f64),
    Var(usize),
    Op(Op, Box<[Node]>),
}

/// A compiled tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    root: Node,
    /// Bit `i`: the tree reads the variable `i` (the caller computes only those).
    used: u64,
}

impl Expr {
    /// Whether the tree reads the variable with index `i`.
    pub fn uses(&self, i: usize) -> bool {
        i < 64 && self.used & (1 << i) != 0
    }

    /// Value of the tree for the values `vars` of the variables (in the order of [`Scope::vars`]).
    pub fn eval(&self, vars: &[f64]) -> f64 {
        eval(&self.root, vars)
    }
}

fn eval(n: &Node, vars: &[f64]) -> f64 {
    match n {
        Node::Num(x) => *x,
        Node::Var(i) => vars[*i],
        Node::Op(op, args) => apply(*op, args, vars),
    }
}

fn truth(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// `f(a, b)` as 1 or 0; NaN if one of them is NaN.
fn test(a: f64, b: f64, f: fn(f64, f64) -> bool) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        truth(f(a, b))
    }
}

/// `f(a, b)` as a number; NaN if one of them is NaN (unlike `f64::min`, which ignores it).
fn pick(a: f64, b: f64, f: fn(f64, f64) -> f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        f(a, b)
    }
}

fn apply(op: Op, a: &[Node], v: &[f64]) -> f64 {
    let x = |i: usize| eval(&a[i], v);
    let fold = |f: fn(f64, f64) -> f64| a[1..].iter().fold(x(0), |acc, n| f(acc, eval(n, v)));
    match op {
        Op::Add => fold(|p, q| p + q),
        Op::Mul => fold(|p, q| p * q),
        Op::Min => fold(|p, q| pick(p, q, f64::min)),
        Op::Max => fold(|p, q| pick(p, q, f64::max)),
        Op::And => fold(|p, q| test(p, q, |p, q| p != 0.0 && q != 0.0)),
        Op::Or => fold(|p, q| test(p, q, |p, q| p != 0.0 || q != 0.0)),
        Op::Sub => x(0) - x(1),
        Op::Div => x(0) / x(1),
        Op::Pow => x(0).powf(x(1)),
        // the upper bound wins if the bounds are crossed (`f64::clamp` would panic)
        Op::Clamp => pick(pick(x(0), x(1), f64::max), x(2), f64::min),
        Op::Neg => -x(0),
        Op::Abs => x(0).abs(),
        Op::Gt => test(x(0), x(1), |p, q| p > q),
        Op::Ge => test(x(0), x(1), |p, q| p >= q),
        Op::Lt => test(x(0), x(1), |p, q| p < q),
        Op::Le => test(x(0), x(1), |p, q| p <= q),
        Op::Not => test(x(0), 0.0, |p, _| p == 0.0),
        Op::If => match x(0) {
            c if c.is_nan() => f64::NAN,
            c if c != 0.0 => x(1),
            _ => x(2),
        },
    }
}

/// What a tree may name: its variables (index = position) and the parameters with their values.
pub struct Scope<'a> {
    pub vars: &'a [&'a str],
    pub params: &'a BTreeMap<String, f64>,
}

/// A problem of a tree: path of the node and message.
#[derive(Clone, Debug)]
pub struct Problem {
    pub path: String,
    pub message: Message,
}

/// Translates the tree `tree` at the path `path`; problems go to `problems`, the nodes are added to `nodes` (for the
/// limit over all trees of a rule, see [`check_size`]). `None` if the tree has a problem.
pub fn compile(
    tree: &Value,
    path: &str,
    scope: &Scope,
    nodes: &mut usize,
    problems: &mut Vec<Problem>,
) -> Option<Expr> {
    let before = problems.len();
    let mut used = 0u64;
    let mut c = Compiler {
        scope,
        nodes,
        problems,
        used: &mut used,
        too_deep: false,
    };
    let root = c.node(tree, path, 1);
    (problems.len() == before).then_some(Expr { root: root?, used })
}

/// Checks the number of nodes and parameters of a rule at the path `path`.
pub fn check_size(path: &str, nodes: usize, params: &BTreeMap<String, f64>, problems: &mut Vec<Problem>) {
    if nodes > MAX_NODES {
        problems.push(Problem {
            path: path.into(),
            message: msg!(expr_too_many_nodes, path = path, count = nodes, max = MAX_NODES),
        });
    }
    if params.len() > MAX_PARAMS {
        let at = format!("{path}.params");
        problems.push(Problem {
            message: msg!(expr_too_many_params, path = at, count = params.len(), max = MAX_PARAMS),
            path: at,
        });
    }
    for name in params.keys().filter(|n| !param_name_ok(n)) {
        let at = format!("{path}.params.{name}");
        problems.push(Problem {
            message: msg!(expr_param_name, path = at, name = name),
            path: at,
        });
    }
}

/// A parameter name: letters, digits and `_`, starting with a letter.
fn param_name_ok(name: &str) -> bool {
    let mut c = name.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic()) && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

struct Compiler<'a, 'b> {
    scope: &'a Scope<'a>,
    nodes: &'b mut usize,
    problems: &'b mut Vec<Problem>,
    used: &'b mut u64,
    too_deep: bool,
}

impl Compiler<'_, '_> {
    fn problem(&mut self, path: &str, message: Message) -> Option<Node> {
        self.problems.push(Problem {
            path: path.into(),
            message,
        });
        None
    }

    fn node(&mut self, v: &Value, path: &str, depth: usize) -> Option<Node> {
        if depth > MAX_DEPTH {
            if !self.too_deep {
                self.too_deep = true;
                return self.problem(path, msg!(expr_too_deep, path = path, max = MAX_DEPTH));
            }
            return None;
        }
        *self.nodes += 1;
        match v {
            Value::Number(n) => n.as_f64().map(Node::Num),
            Value::String(s) => match s.strip_prefix('$') {
                Some(name) => self.param(name, path),
                None => self.var(s, path),
            },
            Value::Object(o) if o.len() == 1 => {
                let (key, args) = o.iter().next()?;
                self.op(key, args, path, depth)
            }
            _ => self.problem(path, msg!(expr_invalid_node, path = path, valid = op_names())),
        }
    }

    fn var(&mut self, name: &str, path: &str) -> Option<Node> {
        match self.scope.vars.iter().position(|v| *v == name) {
            Some(i) => {
                if i < 64 {
                    *self.used |= 1 << i;
                }
                Some(Node::Var(i))
            }
            None => {
                let valid: Vec<&str> = self.scope.vars.to_vec();
                self.problem(path, unknown(path, msg!(expr_kind_variable), name, &valid))
            }
        }
    }

    fn param(&mut self, name: &str, path: &str) -> Option<Node> {
        if let Some(x) = self.scope.params.get(name) {
            return Some(Node::Num(*x));
        }
        let valid: Vec<String> = self.scope.params.keys().map(|k| format!("${k}")).collect();
        let valid: Vec<&str> = valid.iter().map(String::as_str).collect();
        self.problem(
            path,
            unknown(path, msg!(expr_kind_parameter), &format!("${name}"), &valid),
        )
    }

    fn op(&mut self, key: &str, args: &Value, path: &str, depth: usize) -> Option<Node> {
        let Some(op) = Op::parse(key) else {
            let valid: Vec<&str> = Op::ALL.iter().map(|o| o.name()).collect();
            return self.problem(path, unknown(path, msg!(expr_kind_operator), key, &valid));
        };
        let Value::Array(args) = args else {
            return self.problem(path, msg!(expr_invalid_node, path = path, valid = op_names()));
        };
        let (lo, hi) = op.arity();
        if args.len() < lo || args.len() > hi {
            let m = if lo == hi {
                msg!(expr_arity, path = path, op = key, expected = lo, count = args.len())
            } else {
                msg!(expr_arity_min, path = path, op = key, expected = lo, count = args.len())
            };
            return self.problem(path, m);
        }
        let mut out = Vec::with_capacity(args.len());
        let mut ok = true;
        for (i, a) in args.iter().enumerate() {
            match self.node(a, &format!("{path}.{key}[{i}]"), depth + 1) {
                Some(n) => out.push(n),
                None => ok = false,
            }
        }
        ok.then(|| Node::Op(op, out.into_boxed_slice()))
    }
}

fn op_names() -> Vec<&'static str> {
    Op::ALL.iter().map(|o| o.name()).collect()
}

/// Message for an unknown name with the valid names and, for a typing error, the most similar one.
fn unknown(path: &str, kind: Message, name: &str, valid: &[&str]) -> Message {
    match similar(name, valid) {
        Some(s) => msg!(
            expr_unknown_name_similar,
            path = path,
            kind = kind,
            name = name,
            similar = s,
            valid = valid
        ),
        None => msg!(expr_unknown_name, path = path, kind = kind, name = name, valid = valid),
    }
}

/// The most similar of `valid` to `name` (edit distance without regard to case), if close enough to be a typing
/// error: at most 2 edits or a third of the length.
pub fn similar<'a>(name: &str, valid: &[&'a str]) -> Option<&'a str> {
    let limit = (name.chars().count() / 3).max(2);
    valid
        .iter()
        .map(|v| (distance(&name.to_lowercase(), &v.to_lowercase()), *v))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, v)| v)
}

/// Edit distance (Levenshtein) of two texts.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (diag + usize::from(ca != *cb)).min(row[j] + 1).min(row[j + 1] + 1);
            diag = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests;
