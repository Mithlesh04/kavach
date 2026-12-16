// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code that always breaks a contract (spec 7.7): a call's arguments are
//! known, and a `require` that compares a parameter with a number is false
//! for them; or a value a function returns is known, and an `ensure` that
//! compares `result` with a number is false for it.

use super::Known;
use super::numbers::{Exact, compare, parse, show as show_exact};
use crate::number_mismatch::{Kind, kind};
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::*;
use num_bigint::BigInt;
use std::collections::HashMap;

/// A number the compiler knows, exactly as written. A `float` one is held
/// as the nearest float, and what it is compared with is one too. A
/// `fraction` one is of a type that may have one, so the `18 / 100` beside
/// it isn't 0.
#[derive(Clone)]
struct Number {
    exact: Exact,
    float: bool,
    fraction: bool,
}

impl Number {
    fn whole(n: BigInt) -> Number {
        Number {
            exact: (n, 0),
            float: false,
            fraction: false,
        }
    }

    fn near(&self) -> f64 {
        show_exact(&self.exact).parse().unwrap_or(f64::NAN)
    }

    /// `a op b`, exact unless one is a float.
    fn compare(&self, other: &Number) -> std::cmp::Ordering {
        if self.float || other.float {
            let order = self.near().partial_cmp(&other.near());
            return order.unwrap_or(std::cmp::Ordering::Equal);
        }
        compare(&self.exact, &other.exact)
    }
}

impl std::fmt::Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.float {
            true => write!(f, "{:?}", self.near()),
            false => f.write_str(&show_exact(&self.exact)),
        }
    }
}

/// A number literal, or a minus and one: also a whole number given where
/// a float goes (spec 2.1), as `Known::value` doesn't know that one.
fn literal(e: &Expr) -> Option<Number> {
    let exact = match &e.kind {
        ExprKind::Int(n) => parse(&n.to_string())?,
        ExprKind::BigInt(text) | ExprKind::Float(text) => parse(text)?,
        ExprKind::Unary(UnaryOp::Neg, x) => {
            let (n, scale) = literal(x)?.exact;
            (-n, scale)
        }
        _ => return None,
    };
    Some(Number {
        exact,
        float: false,
        fraction: false,
    })
}

/// What a function's calls are checked against: its name, the module it
/// is in, its parameters' names in order, and its `require`s.
pub(super) struct Contract {
    name: String,
    module: usize,
    params: Vec<String>,
    /// Each parameter's default, as written.
    defaults: Vec<Option<Expr>>,
    requires: Vec<Expr>,
}

/// The contracts of the file's functions and methods with a `require`, by
/// definition. One that isn't a comparison with numbers is checked by the
/// interpreter instead (`std_contracts`).
pub(super) fn contracts(
    k: &Known<'_, '_>,
    file: &File,
) -> HashMap<kavach_resolver::DefId, Contract> {
    let res = k.checker.res;
    let mut fns: Vec<&FnDecl> = Vec::new();
    for item in &file.items {
        match &item.kind {
            ItemKind::Fn(f) => fns.push(f),
            ItemKind::Extend(e) => fns.extend(methods(&e.methods)),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    fns.extend(methods(&r.methods));
                }
            }
            _ => {}
        }
    }
    let mut out = HashMap::new();
    for f in fns.into_iter().filter(|f| !f.requires.is_empty()) {
        if let Some(d) = k.checker.decl.get(&f.name.span.start) {
            // A method's `self` is its receiver, not an argument.
            let params = f.params.iter().filter(|p| p.name.name != "self");
            out.insert(
                *d,
                Contract {
                    name: f.name.name.clone(),
                    module: res.module_at(f.name.span.start),
                    params: params.clone().map(|p| p.name.name.clone()).collect(),
                    defaults: params.map(|p| p.default.clone()).collect(),
                    requires: f.requires.clone(),
                },
            );
        }
    }
    out
}

fn methods(items: &[Item]) -> impl Iterator<Item = &FnDecl> {
    items.iter().filter_map(|i| match &i.kind {
        ItemKind::Fn(f) => Some(f),
        _ => None,
    })
}

/// The file's functions and methods with an `inout` parameter, by definition.
pub(super) fn inout_fns(
    k: &Known<'_, '_>,
    file: &File,
) -> std::collections::HashSet<kavach_resolver::DefId> {
    let mut fns: Vec<&FnDecl> = Vec::new();
    for item in &file.items {
        match &item.kind {
            ItemKind::Fn(f) => fns.push(f),
            ItemKind::Extend(e) => fns.extend(methods(&e.methods)),
            ItemKind::Interface(i) => fns.extend(methods(&i.methods)),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    fns.extend(methods(&r.methods));
                }
            }
            _ => {}
        }
    }
    let changes = fns.iter().filter(|f| f.params.iter().any(|p| p.is_inout));
    (changes.filter_map(|f| k.checker.decl.get(&f.name.span.start).copied())).collect()
}

/// A known number: a whole number's value, or a literal, of the type the
/// checker gave it.
fn number(k: &Known<'_, '_>, e: &Expr) -> Option<Number> {
    let known = (k.value(e).map(Number::whole)).or_else(|| literal(e))?;
    let t = k
        .checker
        .type_at(e.type_span())
        .map(|t| k.checker.defaulted(&t));
    let float = matches!(t, Some(Ty::Prim(Prim::Float | Prim::Float32)));
    let fraction = !matches!(t, Some(Ty::Prim(p)) if kind(p) == Kind::Whole);
    Some(Number {
        float,
        fraction,
        ..known
    })
}

/// The values of `return`s in what it visits, not of lambdas.
struct Returns(Vec<Expr>);

impl VisitMut for Returns {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => {}
            ExprKind::Return(Some(v)) => {
                self.0.push((**v).clone());
                walk_expr(self, e);
            }
            _ => walk_expr(self, e),
        }
    }
}

/// What `e`, at the end of a function, gives: each branch's last value.
fn last_values(e: &Expr, out: &mut Vec<Expr>) {
    match &e.kind {
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => {
            last_of_block(then, out);
            if let Some(o) = otherwise {
                last_values(o, out);
            }
        }
        ExprKind::Block(b) => last_of_block(b, out),
        ExprKind::Match { arms, .. } => arms.iter().for_each(|a| last_values(&a.body, out)),
        _ => out.push(e.clone()),
    }
}

fn last_of_block(b: &Block, out: &mut Vec<Expr>) {
    if let Some(Stmt {
        kind: StmtKind::Expr(e),
        ..
    }) = b.stmts.last()
    {
        last_values(e, out);
    }
}

/// Every value a function with `body` gives: each `return`'s, and each
/// branch's last one.
pub fn results(body: &Block) -> Vec<Expr> {
    let mut returns = Returns(Vec::new());
    for s in &mut body.clone().stmts {
        returns.stmt(s);
    }
    let mut results = returns.0;
    last_of_block(body, &mut results);
    results
}

impl Known<'_, '_> {
    /// Each known value a function returns, against its `ensure`s. The
    /// `const`s it reads are known by now; a `let` isn't.
    pub(super) fn results_against_ensures(&mut self, file: &File) {
        for item in &file.items {
            let ItemKind::Fn(f) = &item.kind else {
                continue;
            };
            let (false, Some(body)) = (f.ensures.is_empty(), &f.body) else {
                continue;
            };
            let mut parts = Vec::new();
            for e in &f.ensures {
                conjuncts(e, &mut parts);
            }
            for r in &results(body) {
                let Some(v) = number(self, r) else { continue };
                let known = HashMap::from([("result", v.clone())]);
                if let Some(part) = parts
                    .iter()
                    .find(|p| matches!(holds(p, &known), Some((false, _))))
                {
                    self.errors.push((
                        r.span,
                        format!(
                            "this always breaks `ensure {}` of `{}`: `result` is {v} (spec 7.7)",
                            show(part),
                            f.name.name
                        ),
                    ));
                }
            }
        }
    }

    pub(super) fn call(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        // A function by its name, or a method of the program's own
        // (`x.method(-4)`), as the checker resolved it.
        let def = match &callee.kind {
            ExprKind::Name(f) => self.checker.res.uses.get(&f.span.start),
            ExprKind::Field { name, .. } => self.checker.method_calls.get(&name.span.start),
            _ => None,
        };
        let Some(c) = def.and_then(|d| self.contracts.get(d)) else {
            return;
        };
        let method = matches!(callee.kind, ExprKind::Field { .. });
        // Each parameter's known value: positional arguments in order,
        // then named ones by name.
        let mut known: HashMap<&str, Number> = HashMap::new();
        let mut given = std::collections::HashSet::new();
        let positional = args.iter().filter(|a| a.name.is_none());
        for (name, a) in c.params.iter().zip(positional) {
            given.insert(name.as_str());
            if let Some(v) = number(self, &a.value) {
                known.insert(name, v);
            }
        }
        for a in args {
            if let Some(n) = &a.name {
                given.insert(n.name.as_str());
            }
            if let (Some(n), Some(v)) = (&a.name, number(self, &a.value)) {
                known.insert(n.name.as_str(), v);
            }
        }
        // A literal default the call leaves out is known too.
        for (name, default) in c.params.iter().zip(&c.defaults) {
            if let Some(d) = default.as_ref().filter(|_| !given.contains(name.as_str()))
                && let Some(v) = number(self, d)
            {
                known.insert(name, v);
            }
        }
        let mut parts = Vec::new();
        for r in &c.requires {
            conjuncts(r, &mut parts);
        }
        for part in parts {
            if let Some((false, names)) = holds(part, &known) {
                let shown: Vec<String> = names
                    .iter()
                    .map(|n| format!("`{n}` is {}", known[n.as_str()]))
                    .collect();
                // Another module's function, as it is called: `audio.sound`.
                let res = self.checker.res;
                let name = match method || res.module_at(e.span.start) == c.module {
                    true => c.name.clone(),
                    false => {
                        let module = &res.modules[c.module].name;
                        let last = module.rsplit('.').next().unwrap_or(module);
                        format!("{last}.{}", c.name)
                    }
                };
                let message = format!(
                    "this call always breaks `require {}` of `{name}`: {} (spec 7.7)",
                    show(part),
                    shown.join(", ")
                );
                self.errors.push((e.span, message));
                return;
            }
        }
    }
}

/// A comparison of names and numbers, as written.
fn show(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Name(id) => id.name.clone(),
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Float(text) => text.clone(),
        ExprKind::Unary(UnaryOp::Neg, x) => format!("-{}", show(x)),
        ExprKind::Call { callee, args, .. } if converted(e).is_some() => {
            format!("{}({})", show(callee), show(&args[0].value))
        }
        ExprKind::Binary(BinaryOp::Default, l, r) => format!("({} ?? {})", show(l), show(r)),
        ExprKind::Binary(op, l, r) => {
            let op = op.as_str();
            format!("{} {op} {}", show(l), show(r))
        }
        _ => "…".to_string(),
    }
}

/// The parts of `e` joined with `and`.
pub(super) fn conjuncts<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match &e.kind {
        ExprKind::Binary(BinaryOp::And, l, r) => {
            conjuncts(l, out);
            conjuncts(r, out);
        }
        _ => out.push(e),
    }
}

/// The whole literal in `T(0)`, which is that number in any type `T`.
fn converted(e: &Expr) -> Option<&Expr> {
    let ExprKind::Call { callee, args, .. } = &e.kind else {
        return None;
    };
    match (&callee.kind, args.as_slice()) {
        (ExprKind::Name(t), [a])
            if t.name.starts_with(char::is_uppercase)
                && matches!(a.value.kind, ExprKind::Int(_)) =>
        {
            Some(&a.value)
        }
        _ => None,
    }
}

/// Whether comparison `e` holds for the known parameters, with the ones it
/// read; `None` when it isn't a comparison of known numbers.
fn holds(e: &Expr, known: &HashMap<&str, Number>) -> Option<(bool, Vec<String>)> {
    let ExprKind::Binary(op, l, r) = &e.kind else {
        return None;
    };
    let mut names = Vec::new();
    let mut side = |x: &Expr| -> Option<Number> {
        // `top_k ?? 1` with a number given is that number.
        let x = match &x.kind {
            ExprKind::Binary(BinaryOp::Default, given, _) => given,
            _ => x,
        };
        match &x.kind {
            ExprKind::Name(id) => {
                let v = known.get(id.name.as_str())?.clone();
                names.push(id.name.clone());
                Some(v)
            }
            _ => crate::constants::const_int(converted(x).unwrap_or(x))
                .map(Number::whole)
                .or_else(|| literal(x)),
        }
    };
    let (a, b) = (side(l)?, side(r)?);
    if names.is_empty() {
        return None;
    }
    let divides = |x: &Expr| crate::number_advice::division(x).is_some();
    if (a.fraction || b.fraction) && (divides(l) || divides(r)) {
        return None;
    }
    use std::cmp::Ordering::*;
    let order = a.compare(&b);
    let ok = match op {
        BinaryOp::Lt => order == Less,
        BinaryOp::Le => order != Greater,
        BinaryOp::Gt => order == Greater,
        BinaryOp::Ge => order != Less,
        BinaryOp::Eq => order == Equal,
        BinaryOp::NotEq => order != Equal,
        _ => return None,
    };
    Some((ok, names))
}
