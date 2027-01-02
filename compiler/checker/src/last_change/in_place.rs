// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A record made again with one of its collections grown, written as the
//! change it is, so that both engines make it in place (spec 6.1):
//!
//! | Written | Run as |
//! |---|---|
//! | `c.items = c.items + [x]` | `c.items += [x]` |
//! | `c = c with { items: c.items + [x], n: e }` | `c = c with { n: e }`, then `c.items += [x]` |
//! | `c = c with { items: c.items + [f(c.n)], n: e }` | `const i = f(c.n)`, `c = c with { n: e }`, then `c.items += [i]` |
//! | `c => c with { items: c.items + [x], n: e }` | `let m = c with { n: e }`, `m.items += [x]`, `m` |
//!
//! Only a program about to run is rewritten, once every check is done: its
//! messages, and the tools that read a program, show it as written. What is
//! moved keeps its span, by which the other tables know it.

use super::calls::leaves_alone;
use super::ends::{each_end, each_end_in};
use super::names::{Renamed, Var};
use super::reads::{paths, variable};
use super::{plain, works_out_a_number};
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_file, walk_fn, walk_stmt};
use kavach_ast::{AssignOp, BinaryOp, Block, Expr, ExprKind, File, FnDecl, Ident, Item};
use kavach_ast::{ItemKind, Pattern, PatternKind, Span, Stmt, StmtKind};
use kavach_resolver::{DefId, DefKind, Resolution};
use std::collections::{HashMap, HashSet};

/// What is known of a checked program, for `grow_in_place`.
pub struct Known<'a> {
    pub src: &'a str,
    pub resolution: &'a mut Resolution,
    pub expr_types: &'a mut HashMap<(u32, u32), Ty>,
    pub local_types: &'a mut HashMap<DefId, Ty>,
    /// The records whose `invariant` each change to a field checks.
    pub invariants: &'a HashSet<DefId>,
    /// The program's own method each call reached, and what calls may
    /// change (`Checked`).
    pub method_calls: &'a HashMap<u32, DefId>,
    pub inout_args: &'a HashSet<(u32, u32)>,
    /// Where text with a limit is made (spec 2.1).
    pub texts: &'a dyn Fn(Span) -> bool,
}

/// Rewrites `file`, a program with no `Drop` types: a `drop` could tell a
/// value changed from a value made again.
pub fn grow_in_place(file: &mut File, known: Known) {
    let mut rewrite = Rewrite { known };
    walk_file(&mut rewrite, file);
    // The statements of a file in no function.
    for item in std::mem::take(&mut file.items) {
        let Item { kind, .. } = &item;
        match kind {
            ItemKind::Stmt(s) => match rewrite.made_again(s) {
                Some(stmts) => file.items.extend(stmts.into_iter().map(|s| Item {
                    span: s.span,
                    kind: ItemKind::Stmt(s),
                    ..item.clone()
                })),
                None => file.items.push(item),
            },
            _ => file.items.push(item),
        }
    }
}

/// `c with { … }`, its fields told apart.
struct Parts {
    /// What is worked out before the rest and given names, in turn.
    first: Vec<Stmt>,
    /// `c with { … }` of the fields that don't grow; `None` without any.
    rest: Option<Expr>,
    /// Each field that grows: where it is, `c.items`, and what is added.
    grown: Vec<(Expr, Expr)>,
}

struct Rewrite<'a> {
    known: Known<'a>,
}

impl VisitMut for Rewrite<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        walk_stmt(self, s);
        if let StmtKind::Assign { target, op, value } = &mut s.kind
            && *op == AssignOp::Set
            && let Some(x) = self.added_to_field(target, value)
        {
            (*op, *value) = (AssignOp::Add, x);
        }
    }

    fn block(&mut self, b: &mut Block) {
        walk_block(self, b);
        let mut stmts = Vec::with_capacity(b.stmts.len());
        for s in std::mem::take(&mut b.stmts) {
            match self.made_again(&s) {
                Some(changes) => stmts.extend(changes),
                None => stmts.push(s),
            }
        }
        b.stmts = stmts;
    }

    fn fn_decl(&mut self, f: &mut FnDecl) {
        walk_fn(self, f);
        if let Some(b) = &mut f.body {
            each_end(b, &mut |e| {
                (self.given_back(e)).or_else(|| self.sum_given_back(e))
            });
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let ExprKind::Lambda { body, .. } = &mut e.kind else {
            return;
        };
        if let Some(stmts) = self.given_back(body) {
            let span = body.span;
            body.kind = ExprKind::Block(Block { stmts, span });
        } else {
            each_end_in(body, &mut |e| {
                (self.given_back(e)).or_else(|| self.sum_given_back(e))
            });
        }
    }
}

impl Rewrite<'_> {
    /// The `x` of `c.items = c.items + x`.
    fn added_to_field(&self, target: &Expr, value: &Expr) -> Option<Expr> {
        let ExprKind::Binary(BinaryOp::Add, l, x) = &value.kind else {
            return None;
        };
        (self.same_field(target, l) && self.grows(l, x, value)).then(|| (**x).clone())
    }

    /// Whether `a` and `b` are the same field of the same variable.
    fn same_field(&self, a: &Expr, b: &Expr) -> bool {
        match (&a.kind, &b.kind) {
            (
                ExprKind::Field {
                    base: a,
                    name: x,
                    optional: false,
                },
                ExprKind::Field {
                    base: b,
                    name: y,
                    optional: false,
                },
            ) => x.name == y.name && (self.same_name(a, b) || self.same_field(a, b)),
            _ => false,
        }
    }

    fn same_name(&self, a: &Expr, b: &Expr) -> bool {
        self.local(a).is_some() && self.local(a) == self.local(b)
    }

    /// The variable or parameter that `e` names.
    fn local(&self, e: &Expr) -> Option<Var> {
        let id = match &e.kind {
            ExprKind::Name(id) => id,
            ExprKind::SelfValue => return Some(Var::Myself),
            _ => return None,
        };
        let def = *self.known.resolution.uses.get(&id.span.start)?;
        let kind = self.known.resolution.defs[def].kind;
        matches!(kind, DefKind::Local { .. } | DefKind::Param).then_some(Var::Named(def))
    }

    /// Whether `sum`, `l + x`, makes text, bytes or a list longer, and
    /// working `x` out leaves the variable that `l` is, or is in, alone.
    fn grows(&self, l: &Expr, x: &Expr, sum: &Expr) -> bool {
        let types = &*self.known.expr_types;
        let of = |e: &Expr| types.get(&e.type_key());
        let grown = match of(l) {
            Some(Ty::Prim(p)) => matches!(p, Prim::String | Prim::Bytes),
            Some(t @ Ty::List(_)) => of(x) == Some(t),
            _ => false,
        };
        let limited = |e: &Expr| (self.known.texts)(e.span);
        let alone = || {
            let mut root = l;
            while let ExprKind::Field { base, .. } = &root.kind {
                root = base;
            }
            variable(root).is_some_and(|v| leaves_alone(x, v, &self.known))
        };
        let fits = grown && of(sum) == of(l) && !limited(l) && !limited(sum);
        fits && (plain(x, types) || alone())
    }

    /// `value`, `c with { … }` that makes a field of `c` longer, told apart.
    fn parts(&mut self, value: &Expr) -> Option<Parts> {
        let types = &*self.known.expr_types;
        let ExprKind::With { base, fields } = &value.kind else {
            return None;
        };
        self.local(base)?;
        let c = variable(base)?;
        match types.get(&base.type_key())? {
            Ty::Adt(d, _) if !self.known.invariants.contains(d) => {}
            _ => return None,
        }
        // What is added to field `name` by `name: c.name + x`.
        let added = |name: &Ident, new: &Expr| {
            if let ExprKind::Binary(BinaryOp::Add, l, x) = &new.kind
                && let ExprKind::Field {
                    base: from,
                    name: field,
                    optional: false,
                } = &l.kind
                && field.name == name.name
                && self.same_name(base, from)
                && self.grows(l, x, new)
            {
                return Some(((**l).clone(), (**x).clone()));
            }
            None
        };
        // Working `e` out at another time doesn't show: it can't panic.
        let quiet = |e: &Expr| plain(e, types) && !works_out_a_number(e, types);
        // Whether `e` reads `c` as a whole, or a field of it but `own`.
        let reads = |e: &Expr, own: &str| {
            let mut read = Vec::new();
            paths(e, c, &mut read);
            let set = |f: &str| f != own && fields.iter().any(|(n, _)| n.name == f);
            (read.iter()).any(|way| way.first().is_none_or(|f| set(f)))
        };
        // Each field, what is added to it, and whether that, or its value, is
        // worked out first, under a name.
        let adds: Vec<_> = fields.iter().map(|(n, new)| added(n, new)).collect();
        let loud = (adds.iter()).rposition(|a| a.as_ref().is_some_and(|(_, x)| !quiet(x)));
        let mut told = Vec::new();
        for (i, ((name, new), add)) in fields.iter().zip(adds).enumerate() {
            let first = match &add {
                // Nothing else is set: `c.items += x` works `x` out first.
                Some(_) if fields.len() == 1 => false,
                Some((_, x)) => !quiet(x) || reads(x, &name.name),
                None if name.name.is_empty() => return None,
                None if !plain(new, types) && !leaves_alone(new, c, &self.known) => return None,
                // What may be seen stays before what is added after it.
                None if loud.is_some_and(|last| i < last) && !quiet(new) => {
                    matches!(types.get(&new.type_key()), Some(Ty::Prim(_))).then_some(true)?
                }
                None => false,
            };
            told.push((name.clone(), new.clone(), add, first));
        }
        if told.iter().all(|(_, _, add, _)| add.is_none()) {
            return None;
        }
        let (mut first, mut others, mut grown) = (Vec::new(), Vec::new(), Vec::new());
        for (name, mut new, add, named) in told {
            match add {
                Some((l, mut x)) => {
                    if named {
                        first.push(self.known.added_first(&l, &mut x)?);
                    }
                    grown.push((l, x));
                }
                None => {
                    if named {
                        first.push(self.known.named_first(name.span.end, ": ", &mut new)?);
                    }
                    others.push((name, new));
                }
            }
        }
        let rest = (!others.is_empty()).then(|| Expr {
            kind: ExprKind::With {
                base: base.clone(),
                fields: others,
            },
            ..value.clone()
        });
        Some(Parts { first, rest, grown })
    }

    /// `c = c with { … }` as the changes it is.
    fn made_again(&mut self, s: &Stmt) -> Option<Vec<Stmt>> {
        let StmtKind::Assign {
            target,
            op: AssignOp::Set,
            value,
        } = &s.kind
        else {
            return None;
        };
        let ExprKind::With { base, .. } = &value.kind else {
            return None;
        };
        if !self.same_name(target, base) {
            return None;
        }
        let parts = self.parts(value)?;
        let rest = parts.rest.map(|rest| Stmt {
            kind: StmtKind::Assign {
                target: target.clone(),
                op: AssignOp::Set,
                value: rest,
            },
            span: s.span,
        });
        let mut stmts = parts.first;
        stmts.extend(rest);
        stmts.extend(parts.grown.into_iter().map(add));
        Some(stmts)
    }

    /// `c with { … }`, what a function gives back, as the changes to a
    /// variable of its own it is.
    fn given_back(&mut self, e: &Expr) -> Option<Vec<Stmt>> {
        let ExprKind::With { base, .. } = &e.kind else {
            return None;
        };
        let parts = self.parts(e)?;
        self.through_new(e, base, parts)
    }

    /// `c + x`, what a function gives back, in the same way.
    fn sum_given_back(&mut self, e: &Expr) -> Option<Vec<Stmt>> {
        let ExprKind::Binary(BinaryOp::Add, l, x) = &e.kind else {
            return None;
        };
        self.local(l)?;
        self.grows(l, x, e).then_some(())?;
        let parts = Parts {
            first: Vec::new(),
            rest: None,
            grown: vec![((**l).clone(), (**x).clone())],
        };
        self.through_new(e, l, parts)
    }

    /// The changes `parts` made to a new variable, which starts as `base`,
    /// a variable, and is what `e` gives.
    fn through_new(&mut self, e: &Expr, base: &Expr, parts: Parts) -> Option<Vec<Stmt>> {
        let old = self.local(base)?;
        let c = variable(base)?.unwrap_or("self");
        // Places no name starts at, by which a name is known: in the word
        // `with`, or in the ` + ` of a sum.
        let after = base.span.end as usize;
        let between = self.known.src.get(after..e.span.end as usize)?;
        let word = after
            + match e.kind {
                ExprKind::With { .. } => between.find("with")?,
                _ => between.starts_with(" + ").then_some(0)?,
            };
        let at = |k: usize| Span {
            start: (word + k) as u32,
            end: (word + k + 1) as u32,
        };
        let id = |k: usize| Ident {
            // No name of the program's: it has a space.
            name: format!("new {c}"),
            span: at(k),
        };
        let ty = self.known.expr_types.get(&base.type_key())?.clone();
        let def = (self.known).new_variable(&id(0), true, ty, &[at(1), at(2)]);
        let named = |k: usize| Expr {
            kind: ExprKind::Name(id(k)),
            span: at(k),
        };
        let mut stmts = parts.first;
        stmts.push(Stmt {
            kind: StmtKind::Let {
                mutable: true,
                pattern: Pattern {
                    kind: PatternKind::Binding(id(0)),
                    span: at(0),
                },
                ty: None,
                value: parts.rest.unwrap_or_else(|| base.clone()),
            },
            span: e.span,
        });
        let mut renamed = Renamed {
            old,
            new: (def, id(0).name),
            uses: &mut self.known.resolution.uses,
        };
        for (mut place, mut x) in parts.grown {
            // `c + x`: its `c` is what the variable starts as.
            match place.kind {
                ExprKind::Name(_) | ExprKind::SelfValue => place = named(2),
                _ => renamed.expr(&mut place),
            }
            renamed.expr(&mut x);
            stmts.push(add((place, x)));
        }
        stmts.push(Stmt {
            kind: StmtKind::Expr(named(1)),
            span: at(1),
        });
        Some(stmts)
    }
}

/// `place += x`.
fn add((target, value): (Expr, Expr)) -> Stmt {
    let span = Span {
        start: target.span.start,
        end: value.span.end,
    };
    Stmt {
        kind: StmtKind::Assign {
            target,
            op: AssignOp::Add,
            value,
        },
        span,
    }
}
