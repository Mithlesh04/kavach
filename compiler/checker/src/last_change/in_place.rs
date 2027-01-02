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
//! | `c => c with { items: c.items + [x], n: e }` | `let m = c with { n: e }`, `m.items += [x]`, `m` |
//!
//! Only a program about to run is rewritten, once every check is done: its
//! messages, and the tools that read a program, show it as written. What is
//! moved keeps its span, by which the other tables know it.

use super::calls::leaves_alone;
use super::ends::{each_end, each_end_in};
use super::reads::{paths, variable};
use super::{plain, works_out_a_number};
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_file, walk_fn, walk_stmt};
use kavach_ast::{AssignOp, BinaryOp, Block, Expr, ExprKind, File, FnDecl, Ident, Item};
use kavach_ast::{ItemKind, Pattern, PatternKind, Span, Stmt, StmtKind};
use kavach_resolver::{Def, DefId, DefKind, Resolution};
use std::collections::{HashMap, HashSet};

/// What is known of a checked program, for `grow_in_place`.
pub struct Known<'a> {
    pub src: &'a str,
    pub resolution: &'a mut Resolution,
    pub expr_types: &'a mut HashMap<(u32, u32), Ty>,
    pub local_types: &'a mut HashMap<DefId, Ty>,
    /// The records whose `invariant` each change to a field checks.
    pub invariants: &'a HashSet<DefId>,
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
    /// `c with { … }` of the fields that don't grow; `None` without any.
    rest: Option<Expr>,
    /// Each field that grows: where it is, `c.items`, and what is added.
    grown: Vec<(Expr, Expr)>,
    /// What is added reads a field of `rest`, so it is added before.
    grown_first: bool,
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
            variable(root).is_some_and(|v| leaves_alone(x, v))
        };
        let fits = grown && of(sum) == of(l) && !limited(l) && !limited(sum);
        fits && (plain(x, types) || alone())
    }

    /// `value`, `c with { … }` that makes a field of `c` longer, told apart.
    fn parts(&self, value: &Expr) -> Option<Parts> {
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
        let (mut others, mut grown) = (Vec::new(), Vec::new());
        for (name, new) in fields {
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
                grown.push(((**l).clone(), (**x).clone()));
            } else {
                others.push((name.clone(), new.clone()));
            }
        }
        if grown.is_empty() || others.iter().any(|(name, _)| name.name.is_empty()) {
            return None;
        }
        // Whether `e` reads `c` as a whole, or its field called one of `names`.
        let reads = |e: &Expr, names: &[&str]| {
            let mut read = Vec::new();
            paths(e, c, &mut read);
            (read.iter()).any(|way| way.first().is_none_or(|f| names.contains(&f.as_str())))
        };
        let longer: Vec<&str> = (grown.iter())
            .filter_map(|(l, _)| match &l.kind {
                ExprKind::Field { name, .. } => Some(name.name.as_str()),
                _ => None,
            })
            .collect();
        // What calls something keeps its turn among the fields.
        if fields.len() > 1 && grown.iter().any(|(_, x)| !plain(x, types)) {
            return None;
        }
        let set: Vec<&str> = others.iter().map(|(n, _)| n.name.as_str()).collect();
        // One is changed after another, so none may read what another changed.
        let several = longer.len() > 1;
        if several && grown.iter().any(|(_, x)| reads(x, &longer)) {
            return None;
        }
        // Working what is added out at another time must not show: it can't
        // panic then.
        if !others.is_empty() && grown.iter().any(|(_, x)| works_out_a_number(x, types)) {
            return None;
        }
        let grown_first = !others.is_empty() && grown.iter().any(|(_, x)| reads(x, &set));
        if grown_first && (others.iter()).any(|(_, e)| !plain(e, types) || reads(e, &longer)) {
            return None;
        }
        let rest = (!others.is_empty()).then(|| Expr {
            kind: ExprKind::With {
                base: base.clone(),
                fields: others,
            },
            ..value.clone()
        });
        Some(Parts {
            rest,
            grown,
            grown_first,
        })
    }

    /// `c = c with { … }` as the changes it is.
    fn made_again(&self, s: &Stmt) -> Option<Vec<Stmt>> {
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
        let mut stmts: Vec<Stmt> = parts.grown.into_iter().map(add).collect();
        match parts.grown_first {
            true => stmts.extend(rest),
            false => stmts.splice(..0, rest).for_each(drop),
        }
        Some(stmts)
    }

    /// `c with { … }`, what a function gives back, as the changes to a
    /// variable of its own it is.
    fn given_back(&mut self, e: &Expr) -> Option<Vec<Stmt>> {
        let ExprKind::With { base, .. } = &e.kind else {
            return None;
        };
        let parts = self.parts(e)?;
        if parts.grown_first {
            return None;
        }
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
            rest: None,
            grown: vec![((**l).clone(), (**x).clone())],
            grown_first: false,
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
        let def = self.known.resolution.defs.len();
        self.known.resolution.defs.push(Def {
            name: id(0).name,
            kind: DefKind::Local { mutable: true },
            span: Some(at(0)),
        });
        self.known.local_types.insert(def, ty.clone());
        for k in [1, 2] {
            self.known.resolution.uses.insert(at(k).start, def);
            (self.known.expr_types).insert((at(k).start, at(k).end), ty.clone());
        }
        let named = |k: usize| Expr {
            kind: ExprKind::Name(id(k)),
            span: at(k),
        };
        let mut stmts = vec![Stmt {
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
        }];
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

/// A variable or a parameter, or `self`.
#[derive(Clone, Copy, PartialEq)]
enum Var {
    Named(DefId),
    Myself,
}

/// Makes each name of variable `old` one of `new`.
struct Renamed<'a> {
    old: Var,
    new: (DefId, String),
    uses: &'a mut HashMap<u32, DefId>,
}

impl VisitMut for Renamed<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let at = e.span.start;
        let is_old = match (&e.kind, self.old) {
            (ExprKind::Name(_), Var::Named(old)) => self.uses.get(&at) == Some(&old),
            (ExprKind::SelfValue, Var::Myself) => true,
            _ => false,
        };
        if is_old {
            self.uses.insert(at, self.new.0);
            e.kind = ExprKind::Name(Ident {
                name: self.new.1.clone(),
                span: e.span,
            });
        }
    }
}
