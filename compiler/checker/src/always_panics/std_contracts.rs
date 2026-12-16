// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a function, the standard library's or the program's own,
//! whose `require` reads only arguments known while compiling (spec 7.7). Whatever the `require` calls (`all`
//! over a list, `level_fits`, `patterns.fits`), the interpreter works it
//! out once the program is checked (`kavach_interp::check_literals`): the
//! checker only picks the calls and their known arguments. A `require`
//! that compares parameters with numbers is checked here already
//! (`contracts.rs`). The built-ins whose `require` the runtime keeps,
//! with no Kavach code to work out (`Decimal.round`, `crypto.random_bytes`),
//! are `builtin_requires.rs`'s.

use super::{Holds, Known, KnownCheck};
use crate::ty::{Prim, Ty};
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
    /// The known value a method is called on, for a `require` that
    /// reads `self`: `1.seconds` in `1.seconds * n`.
    pub receiver: Option<Expr>,
}

/// A function with a `require` the interpreter checks.
#[derive(Clone)]
pub(super) struct StdContract {
    name: String,
    /// The standard module it is in; `None` for the program's own.
    module: Option<String>,
    decl: u32,
    /// The type a method is declared in.
    owner: Option<DefId>,
    /// Its parameters' names in order (not `self`), and whether each has
    /// a default.
    params: Vec<(String, bool)>,
    /// The names its `require`s read: parameters, and `self`.
    reads: HashSet<String>,
}

/// Every function with a `require`, methods too, by definition: the
/// standard library's, and the program's own that aren't generic, whose
/// `require` may read a type only a call knows.
pub(super) fn std_contracts(k: &Known<'_, '_>, file: &File) -> HashMap<DefId, StdContract> {
    let mut out = HashMap::new();
    let mut fns = Vec::new();
    for item in &file.items {
        match &item.kind {
            ItemKind::Fn(f) => fns.push((f, None)),
            ItemKind::Extend(e) => fns.extend(methods(&e.methods).map(|f| (f, None))),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    let owner = k.checker.decl.get(&t.name.span.start).copied();
                    fns.extend(methods(&r.methods).map(|f| (f, owner)));
                }
            }
            _ => {}
        }
    }
    for (f, owner) in fns.into_iter().filter(|(f, _)| !f.requires.is_empty()) {
        let res = k.checker.res;
        let module = &res.modules[res.module_at(f.name.span.start)];
        let std = module.package == "std" || module.name.starts_with("std.");
        if !std && !f.generics.is_empty() {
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
                module: std.then(|| {
                    (module.name.split('.').nth(1))
                        .unwrap_or(&module.name)
                        .to_string()
                }),
                decl: f.name.span.start,
                owner,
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
pub(super) fn names(e: &Expr, out: &mut HashSet<String>) {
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
        let Some(c) = def.and_then(|d| self.std_contracts.get(d)).cloned() else {
            return;
        };
        let receiver = match &callee.kind {
            ExprKind::Field { base, .. } => Some(&**base),
            _ => None,
        };
        let name = match &callee.kind {
            ExprKind::Name(_) => match &c.module {
                Some(module) => format!("{module}.{}", c.name),
                None => c.name.clone(),
            },
            _ => c.name.clone(),
        };
        self.known_std_call(e, &c, name, receiver, args);
    }

    /// `l op r` where `l`'s type is a standard type whose method for the
    /// operator has a `require` (spec 2.16, 7.7): `1.seconds * n`.
    pub(super) fn std_operator(&mut self, e: &Expr, op: BinaryOp, l: &Expr, r: &Expr) {
        let Some(Ty::Adt(owner, _)) = self.types.get(&(l.span.start, l.span.end)) else {
            return;
        };
        let owner = *owner;
        if !self.ranges.is_empty() {
            return;
        }
        let Some(method) = crate::user_ops::method_of(op) else {
            return;
        };
        let found = self
            .std_contracts
            .values()
            .find(|c| c.owner == Some(owner) && c.name == method);
        let Some(c) = found.cloned() else { return };
        let res = self.checker.res;
        let name = format!("{}.{}", res.defs[owner].name, c.name);
        let args = [Arg {
            name: None,
            value: r.clone(),
        }];
        self.known_std_call(e, &c, name, Some(l), &args);
    }

    /// The call `e` of `c`, named `name`, on `receiver` with `args`, kept
    /// for the interpreter when every value its `require`s read is known.
    fn known_std_call(
        &mut self,
        e: &Expr,
        c: &StdContract,
        name: String,
        receiver: Option<&Expr>,
        args: &[Arg],
    ) {
        // The library's own calls pass on what they were given.
        let res = self.checker.res;
        if res.modules[res.module_at(e.span.start)]
            .name
            .starts_with("std.")
        {
            return;
        }
        let receiver = match (c.reads.contains("self"), receiver) {
            (false, _) => None,
            (true, Some(r)) => match self.known_arg(r) {
                Some(r) => Some(r),
                None => return,
            },
            (true, None) => return,
        };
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
        self.known_calls.push(KnownCheck::Call(KnownCall {
            span: e.span,
            callee: c.decl,
            name,
            args: out,
            receiver,
        }));
    }

    /// `e` as a value the compiler knows, written out: literals, lists and
    /// tuples of them, a variant, a number converted to a type it fits, and
    /// a variable that holds a known number or text.
    pub(super) fn known_arg(&self, e: &Expr) -> Option<Expr> {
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
            // `1.seconds`: a known length of time (spec 14.4).
            ExprKind::Field { base, name, .. }
                if crate::DURATION_UNITS.iter().any(|(u, _)| *u == name.name)
                    && self.whole(base) == Some(Prim::Int) =>
            {
                let base = self.known_arg(base)?;
                ExprKind::Field {
                    base: Box::new(base),
                    name: name.clone(),
                    optional: false,
                }
            }
            // `Format.Zstd`: a variant of a type.
            ExprKind::Field { base, .. } if matches!(&base.kind, ExprKind::Name(t) if self.is_type(t)) => {
                e.kind.clone()
            }
            // `Float32(0.5)`: a conversion that doesn't fit is an error of
            // its own (`numbers.rs`).
            ExprKind::Call {
                callee,
                args,
                generics,
            } if generics.is_empty() && args.len() == 1 && self.converts(callee) => {
                let value = self.known_arg(&args[0].value)?;
                let args = vec![Arg {
                    name: args[0].name.clone(),
                    value,
                }];
                ExprKind::Call {
                    callee: callee.clone(),
                    generics: Vec::new(),
                    args,
                }
            }
            ExprKind::Str(_) | ExprKind::Binary(BinaryOp::Add, ..) if self.text(e).is_some() => {
                ExprKind::Str(vec![StrPart::Text(self.text(e)?)])
            }
            ExprKind::Name(id) if self.value(e).is_none() => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                match self.consts.get(d).or_else(|| self.lets.get(d))? {
                    Holds::Text(t) => ExprKind::Str(vec![StrPart::Text(t.clone())]),
                    Holds::Exact(x) => {
                        self.keeps_its_type(e);
                        return Some(super::numbers::written(x, e.span));
                    }
                    Holds::Nothing => ExprKind::None,
                    _ => return None,
                }
            }
            ExprKind::Name(_) => {
                let n = self.value(e)?;
                self.keeps_its_type(e);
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

    /// Notes the number type of `e`, a variable about to be written out as
    /// its value: a `Float32` or a `Decimal` compares with its own kind.
    fn keeps_its_type(&self, e: &Expr) {
        let mut ty = self.types.get(&(e.span.start, e.span.end));
        while let Some(Ty::Optional(inner)) = ty {
            ty = Some(inner);
        }
        if let Some(t @ Ty::Prim(_)) = ty {
            self.written.borrow_mut().push((e.span.start, t.clone()));
        }
    }

    /// Whether `callee` is a number type that converts: `Float32`.
    fn converts(&self, callee: &Expr) -> bool {
        let ExprKind::Name(id) = &callee.kind else {
            return false;
        };
        let res = self.checker.res;
        let def = res.uses.get(&id.span.start).map(|d| &res.defs[*d]);
        def.is_some_and(|d| {
            matches!(d.kind, kavach_resolver::DefKind::Builtin)
                && Prim::from_name(&d.name).is_some_and(|p| p.is_numeric())
        })
    }

    fn is_type(&self, t: &Ident) -> bool {
        let res = self.checker.res;
        let def = res.uses.get(&t.span.start);
        def.is_some_and(|d| matches!(res.defs[*d].kind, kavach_resolver::DefKind::Type))
    }
}
