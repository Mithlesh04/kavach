// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a standard function whose `require` reads only arguments
//! known while compiling (spec 7.7). Whatever the `require` calls (`all`
//! over a list, `level_fits`, `patterns.fits`), the interpreter works it
//! out once the program is checked (`kavach_interp::check_literals`): the
//! checker only picks the calls and their known arguments. A `require`
//! that compares parameters with numbers is checked here already
//! (`contracts.rs`).

use super::Known;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// A call the interpreter checks against its function's `require`s.
#[derive(Clone, Debug)]
pub struct KnownCall {
    /// The whole call, where the error goes.
    pub span: Span,
    /// Where the called function's name is declared.
    pub callee: u32,
    /// The function as the call names it: `compress.encode`, `format`.
    pub name: String,
    /// Each argument the call gives, by name when given by name: the
    /// known value as written, or `none` for one no `require` reads.
    pub args: Vec<(Option<String>, Expr)>,
}

/// A standard function with a `require` the interpreter checks.
pub(super) struct StdContract {
    name: String,
    module: String,
    decl: u32,
    /// Its parameters' names in order (not `self`), and whether each has
    /// a default.
    params: Vec<(String, bool)>,
    /// The names its `require`s read: parameters, and `self`.
    reads: HashSet<String>,
}

/// Every function of the standard library with a `require`, methods
/// too, by definition.
pub(super) fn std_contracts(k: &Known<'_, '_>, file: &File) -> HashMap<DefId, StdContract> {
    let mut out = HashMap::new();
    let mut fns = Vec::new();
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
    for f in fns.into_iter().filter(|f| !f.requires.is_empty()) {
        let res = k.checker.res;
        let module = &res.modules[res.module_at(f.name.span.start)];
        if !(module.package == "std" || module.name.starts_with("std.")) {
            continue;
        }
        let Some(d) = k.checker.decl.get(&f.name.span.start) else {
            continue;
        };
        let mut reads = HashSet::new();
        for r in &f.requires {
            names(r, &mut reads);
        }
        let params = f.params.iter().filter(|p| p.name.name != "self");
        out.insert(
            *d,
            StdContract {
                name: f.name.name.clone(),
                // As a program names it: `time`, for `std.time.format`.
                module: (module.name.split('.').nth(1))
                    .unwrap_or(&module.name)
                    .to_string(),
                decl: f.name.span.start,
                params: params
                    .map(|p| (p.name.name.clone(), p.default.is_some()))
                    .collect(),
                reads,
            },
        );
    }
    out
}

fn methods(items: &[Item]) -> impl Iterator<Item = &FnDecl> {
    items.iter().filter_map(|i| match &i.kind {
        ItemKind::Fn(f) => Some(f),
        _ => None,
    })
}

/// The plain names `e` reads, and `self`; lambdas' own parameters too,
/// which only makes the set larger than it need be.
fn names(e: &Expr, out: &mut HashSet<String>) {
    struct Names<'o>(&'o mut HashSet<String>);
    impl kavach_ast::visit::VisitMut for Names<'_> {
        fn expr(&mut self, e: &mut Expr) {
            match &e.kind {
                ExprKind::Name(id) => {
                    self.0.insert(id.name.clone());
                }
                ExprKind::SelfValue => {
                    self.0.insert("self".to_string());
                }
                _ => {}
            }
            kavach_ast::visit::walk_expr(self, e);
        }
    }
    kavach_ast::visit::VisitMut::expr(&mut Names(out), &mut e.clone());
}

impl Known<'_, '_> {
    /// `e`, a call of a standard function whose `require`s read only
    /// known arguments: kept for the interpreter to check (spec 7.7).
    pub(super) fn std_call(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let def = match &callee.kind {
            ExprKind::Name(f) => self.checker.res.uses.get(&f.span.start),
            ExprKind::Field { name, .. } => self.checker.method_calls.get(&name.span.start),
            _ => None,
        };
        let Some(c) = def.and_then(|d| self.std_contracts.get(d)) else {
            return;
        };
        // The library's own calls pass on what they were given.
        let res = self.checker.res;
        if res.modules[res.module_at(e.span.start)]
            .name
            .starts_with("std.")
            || c.reads.contains("self")
        {
            return;
        }
        let mut given = Vec::new();
        let positional = args.iter().filter(|a| a.name.is_none());
        for ((name, _), a) in c.params.iter().zip(positional) {
            given.push((name.as_str(), None, &a.value));
        }
        for a in args {
            if let Some(n) = &a.name {
                given.push((n.name.as_str(), Some(n.name.clone()), &a.value));
            }
        }
        // Every parameter a `require` reads is given a known value, or
        // left to its default.
        let named: HashSet<&str> = given.iter().map(|(p, ..)| *p).collect();
        if c.params
            .iter()
            .any(|(p, default)| !default && !named.contains(p.as_str()))
        {
            return;
        }
        let mut out = Vec::new();
        for (param, named, value) in given {
            let read = c.reads.contains(param);
            let known = match read {
                true => match self.known_arg(value) {
                    Some(v) => v,
                    None => return,
                },
                false => Expr {
                    kind: ExprKind::None,
                    span: value.span,
                },
            };
            out.push((named, known));
        }
        let name = match &callee.kind {
            ExprKind::Name(_) => format!("{}.{}", c.module, c.name),
            _ => c.name.clone(),
        };
        self.known_calls.push(KnownCall {
            span: e.span,
            callee: c.decl,
            name,
            args: out,
        });
    }

    /// `e` as a value the compiler knows, written out: literals, lists and
    /// tuples of them, a variant, and a whole-number `const`.
    fn known_arg(&self, e: &Expr) -> Option<Expr> {
        let all = |items: &[Expr]| {
            items
                .iter()
                .map(|x| self.known_arg(x))
                .collect::<Option<Vec<_>>>()
        };
        let kind = match &e.kind {
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::None
            | ExprKind::Infinity => e.kind.clone(),
            ExprKind::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Text(_))) => {
                e.kind.clone()
            }
            ExprKind::List(items) => ExprKind::List(all(items)?),
            ExprKind::Tuple(items) => ExprKind::Tuple(all(items)?),
            ExprKind::Unary(UnaryOp::Neg, x) => {
                ExprKind::Unary(UnaryOp::Neg, Box::new(self.known_arg(x)?))
            }
            // `Format.Zstd`: a variant of a type.
            ExprKind::Field { base, .. } if matches!(&base.kind, ExprKind::Name(t) if self.is_type(t)) => {
                e.kind.clone()
            }
            ExprKind::Name(_) => {
                let n = self.value(e)?;
                let whole = ExprKind::Int(u64::try_from(n.magnitude()).ok()?);
                match n.sign() {
                    num_bigint::Sign::Minus => ExprKind::Unary(
                        UnaryOp::Neg,
                        Box::new(Expr {
                            kind: whole,
                            span: e.span,
                        }),
                    ),
                    _ => whole,
                }
            }
            _ => return None,
        };
        Some(Expr { kind, span: e.span })
    }

    fn is_type(&self, t: &Ident) -> bool {
        let res = self.checker.res;
        let def = res.uses.get(&t.span.start);
        def.is_some_and(|d| matches!(res.defs[*d].kind, kavach_resolver::DefKind::Type))
    }
}
