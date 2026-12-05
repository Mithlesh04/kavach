// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Indexing and slicing on a program's own types become the method calls
//! they stand for (spec 2.16), once the checker has typed them
//! (`compiler/checker/src/user_index.rs`): `x[k]` is `x.index(k)`,
//! `x[#k]` is `x.index(x.len() - k)`, `x[a:b:step]` is
//! `x.slice(Part(start: a, end: b, step: step))`, `x[k] = v` is
//! `x = x.index_set(k, v)`, and `x[#k] = v` is
//! `x = x.index_set(x.len() - k, v)`. A type with a key of any length
//! gets a list of `Part`s: `t[1, #1]` is `t.index([Part(start: 1,
//! single: true), Part(start: 1, start_from_end: true, single: true)])`.
//! A method written more than once is called by the name the checker
//! chose. So the interpreter and native code run them as any method
//! call. The nodes made here get their types too.
//!
//! An item set as one of several places, `(g[0], g[1]) = (b, a)` (spec
//! 1.14), becomes the place `g.index_set(0, ·)`: its last argument is a
//! stand-in, with the place's span the other way round, for the part of
//! the value the interpreter and native code give it when the place is
//! set, and `g` is set to what the call gives.

use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::*;
use kavach_checker::{Checked, Prim, Ty};
use kavach_resolver::{DefId, Resolution};
use std::collections::HashMap;

struct Calls<'c> {
    checked: &'c Checked,
    /// `Part` (`std.collections`).
    part: Option<DefId>,
    /// Types for the nodes made here, by span.
    made: HashMap<(u32, u32), Ty>,
    /// The name `Part` written here, by where it starts.
    uses: Vec<(u32, DefId)>,
}

fn key(span: Span) -> (u32, u32) {
    (span.start, span.end)
}

/// `base.method(args)`, at `span`.
fn method_call(base: Expr, method: &str, args: Vec<Expr>, span: Span) -> Expr {
    let at = base.span.end as usize;
    let callee = Expr {
        kind: ExprKind::Field {
            base: Box::new(base),
            name: Ident {
                name: method.to_string(),
                span: Span::new(at, at),
            },
            optional: false,
        },
        span,
    };
    Expr {
        kind: ExprKind::Call {
            callee: Box::new(callee),
            generics: Vec::new(),
            args: args
                .into_iter()
                .map(|value| Arg { name: None, value })
                .collect(),
        },
        span,
    }
}

/// An argument given by name.
fn named(name: &str, value: Expr) -> Arg {
    let at = value.span.start as usize;
    Arg {
        name: Some(Ident {
            name: name.to_string(),
            span: Span::new(at, at),
        }),
        value,
    }
}

impl Calls<'_> {
    /// The key a method is given: a `Part` for a slice, a tuple for
    /// parts separated by commas.
    fn key_of(&mut self, index: Expr) -> Expr {
        match index.kind {
            ExprKind::Part { .. } => self.part(index),
            ExprKind::Dims(parts) => Expr {
                kind: ExprKind::Tuple(parts.into_iter().map(|p| self.key_of(p)).collect()),
                span: index.span,
            },
            kind => Expr {
                kind,
                span: index.span,
            },
        }
    }

    /// The list of `Part`s a key of any length becomes: one for each place
    /// (`compiler/checker/src/list_keys.rs`). It has the span the checker
    /// gave its type.
    fn list_of(&mut self, index: Expr) -> Expr {
        let span = match index.kind {
            ExprKind::Dims(_) => index.span,
            _ => Span::new(index.span.start as usize, index.span.start as usize),
        };
        let places = match index.kind {
            ExprKind::Dims(parts) => parts,
            kind => vec![Expr {
                kind,
                span: index.span,
            }],
        };
        let items = places.into_iter().map(|p| self.place(p)).collect();
        Expr {
            kind: ExprKind::List(items),
            span,
        }
    }

    /// One place of a key of any length: a slice's `Part`, or a number's,
    /// with `single: true`. A number's `Part` call has its span the other
    /// way round, and its `true` one past it, as no other node has them.
    fn place(&mut self, p: Expr) -> Expr {
        if matches!(p.kind, ExprKind::Part { .. }) {
            return self.part(p);
        }
        let (s, e) = (p.span.start as usize, p.span.end as usize);
        let bool_at = |c: &mut Self, span: Span| {
            c.made.insert(key(span), Ty::Prim(Prim::Bool));
            Expr {
                kind: ExprKind::Bool(true),
                span,
            }
        };
        let mut args = Vec::new();
        match p.kind {
            ExprKind::FromEnd(k) => {
                args.push(named("start", *k));
                let yes = bool_at(self, p.span);
                args.push(named("start_from_end", yes));
            }
            kind => args.push(named("start", Expr { kind, span: p.span })),
        }
        let yes = bool_at(self, Span::new(e + 1, s));
        args.push(named("single", yes));
        let call = Span::new(e, s);
        if let Some(def) = self.part {
            self.uses.push((e as u32, def));
            self.made.insert(key(call), Ty::Adt(def, Vec::new()));
        }
        let callee = Expr {
            kind: ExprKind::Name(Ident {
                name: "Part".to_string(),
                span: Span::new(e, e),
            }),
            span: Span::new(e, e),
        };
        Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                generics: Vec::new(),
                args,
            },
            span: call,
        }
    }

    /// `x.len() - k`, the place `#k` names in `base` (spec 2.16): the
    /// subtraction has the span of `#k`, and `x.len()` that span the other
    /// way round.
    fn counted_from_end(&mut self, base: &Expr, k: Box<Expr>, at: Span) -> Expr {
        let back = Span::new(at.end as usize, at.start as usize);
        let int = Ty::Prim(Prim::Int);
        self.made.insert(key(back), int.clone());
        self.made.insert(key(at), int);
        let len = method_call(base.clone(), "len", Vec::new(), back);
        Expr {
            kind: ExprKind::Binary(BinaryOp::Sub, Box::new(len), k),
            span: at,
        }
    }

    /// The method a use calls: the one the checker chose, or `method`.
    fn name_at(&self, at: (u32, u32), method: &'static str) -> String {
        (self.checked.chosen.get(&at).cloned()).unwrap_or_else(|| method.to_string())
    }

    /// `Part(start: a, end: b, step: s)`, with `start_from_end: true` for
    /// an end written `#k`. The call has the slice's span, whose type the
    /// checker gave; the name starts where the slice ends, at `,` or `]`,
    /// where no other name starts.
    fn part(&mut self, p: Expr) -> Expr {
        let span = p.span;
        let ExprKind::Part { start, end, step } = p.kind else {
            return p;
        };
        let mut args = Vec::new();
        for (name, x) in [("start", start), ("end", end)] {
            let Some(x) = x else { continue };
            match x.kind {
                ExprKind::FromEnd(k) => {
                    args.push(named(name, *k));
                    let yes = Expr {
                        kind: ExprKind::Bool(true),
                        span: x.span,
                    };
                    self.made.insert(key(x.span), Ty::Prim(Prim::Bool));
                    args.push(named(&format!("{name}_from_end"), yes));
                }
                kind => args.push(named(name, Expr { kind, span: x.span })),
            }
        }
        if let Some(s) = step {
            args.push(named("step", *s));
        }
        let at = span.end as usize;
        if let Some(def) = self.part {
            self.uses.push((span.end, def));
        }
        let callee = Expr {
            kind: ExprKind::Name(Ident {
                name: "Part".to_string(),
                span: Span::new(at, at),
            }),
            span: Span::new(at, at),
        };
        Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                generics: Vec::new(),
                args,
            },
            span,
        }
    }
}

impl VisitMut for Calls<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let ExprKind::Index { base, index } = &e.kind else {
            return;
        };
        let at = (base.span.start, index.span.end);
        let note = match self.checked.user_index.get(&at) {
            Some(&n @ ("index" | "index#" | "slice" | "index[]" | "slice[]")) => n,
            _ => return,
        };
        let span = e.span;
        let ExprKind::Index { base, index } = std::mem::replace(&mut e.kind, ExprKind::None) else {
            return;
        };
        *e = match (note, index.kind) {
            // `x[#k]`: `x.index(x.len() - k)`.
            ("index#", ExprKind::FromEnd(k)) => {
                let at = self.counted_from_end(&base, k, index.span);
                method_call(*base, "index", vec![at], span)
            }
            (_, kind) => {
                let index = Expr {
                    kind,
                    span: index.span,
                };
                let method = if note.starts_with("slice") {
                    "slice"
                } else {
                    "index"
                };
                let method = self.name_at(at, method);
                let k = if note.ends_with("[]") {
                    self.list_of(index)
                } else {
                    self.key_of(index)
                };
                method_call(*base, &method, vec![k], span)
            }
        };
    }

    fn stmt(&mut self, s: &mut Stmt) {
        walk_stmt(self, s);
        let StmtKind::Assign { target, op, value } = &mut s.kind else {
            return;
        };
        if matches!(target.kind, ExprKind::Tuple(_)) {
            return self.tuple_places(target, Some(&*value), None);
        }
        let ExprKind::Index { base, index } = &target.kind else {
            return;
        };
        let at = (base.span.start, index.span.end);
        let note = match self.checked.user_index.get(&at) {
            Some(&n @ ("set" | "set#" | "set[]")) => n,
            _ => return,
        };
        // `x[k] = v` is `x = x.index_set(k, v)`, and `x[#k] = v` is
        // `x = x.index_set(x.len() - k, v)`.
        let span = Span::new(target.span.start as usize, value.span.end as usize);
        if let Some(t) = self
            .checked
            .expr_types
            .get(&(base.span.start, base.span.end))
        {
            self.made.insert(key(span), t.clone());
        }
        let old = std::mem::replace(
            target,
            Expr {
                kind: ExprKind::None,
                span,
            },
        );
        let ExprKind::Index { base, index } = old.kind else {
            return;
        };
        let v = std::mem::replace(
            value,
            Expr {
                kind: ExprKind::None,
                span,
            },
        );
        let k = self.set_key(note, &base, *index);
        let method = self.name_at(at, "index_set");
        *value = method_call((*base).clone(), &method, vec![k, v], span);
        *target = *base;
        *op = AssignOp::Set;
    }
}

impl Calls<'_> {
    /// The key `index_set` is given for `base[index]`, noted `note`.
    fn set_key(&mut self, note: &str, base: &Expr, index: Expr) -> Expr {
        match (note, index.kind) {
            ("set#", ExprKind::FromEnd(k)) => self.counted_from_end(base, k, index.span),
            ("set[]", kind) => self.list_of(Expr {
                kind,
                span: index.span,
            }),
            (_, kind) => self.key_of(Expr {
                kind,
                span: index.span,
            }),
        }
    }

    /// The places of a tuple assignment (spec 1.14): each item of a
    /// program's own type becomes `base.index_set(key, ·)`. `value` is
    /// the place's value when written out, `ty` its type otherwise.
    fn tuple_places(&mut self, target: &mut Expr, value: Option<&Expr>, ty: Option<Ty>) {
        let ty = (value.and_then(|v| self.checked.expr_types.get(&key(v.span)).cloned())).or(ty);
        match &mut target.kind {
            ExprKind::Tuple(places) => {
                let n = places.len();
                let values: Vec<Option<&Expr>> = match value.map(|v| &v.kind) {
                    Some(ExprKind::Tuple(vs)) if vs.len() == n => vs.iter().map(Some).collect(),
                    _ => vec![None; n],
                };
                let tys: Vec<Option<Ty>> = match ty {
                    Some(Ty::Tuple(ts)) if ts.len() == n => ts.into_iter().map(Some).collect(),
                    _ => vec![None; n],
                };
                for ((p, v), t) in places.iter_mut().zip(values).zip(tys) {
                    self.tuple_places(p, v, t);
                }
            }
            ExprKind::Index { .. } => self.set_place(target, ty),
            _ => {}
        }
    }

    /// `g[k]`, one of several places, set to a value of type `ty`.
    fn set_place(&mut self, target: &mut Expr, ty: Option<Ty>) {
        let ExprKind::Index { base, index } = &target.kind else {
            return;
        };
        let at = (base.span.start, index.span.end);
        let (Some(&note @ ("set" | "set#" | "set[]")), Some(ty)) =
            (self.checked.user_index.get(&at), ty)
        else {
            return;
        };
        let span = target.span;
        let given = Span::new(span.end as usize, span.start as usize);
        self.made.insert(key(given), ty);
        if let Some(t) = self.checked.expr_types.get(&key(base.span)) {
            self.made.insert(key(span), t.clone());
        }
        let ExprKind::Index { base, index } = std::mem::replace(&mut target.kind, ExprKind::None)
        else {
            return;
        };
        let k = self.set_key(note, &base, *index);
        let method = self.name_at(at, "index_set");
        let stand_in = Expr {
            kind: ExprKind::It,
            span: given,
        };
        *target = method_call(*base, &method, vec![k, stand_in], span);
    }
}

/// Turns the indexing the checker noted on a program's own types into
/// method calls, and gives the nodes it makes their types.
pub(crate) fn to_method_calls(file: &mut File, checked: &mut Checked, resolution: &mut Resolution) {
    if checked.user_index.is_empty() {
        return;
    }
    let mut calls = Calls {
        checked,
        part: resolution.std_type("Part"),
        made: HashMap::new(),
        uses: Vec::new(),
    };
    kavach_ast::visit::walk_file(&mut calls, file);
    let (made, uses) = (calls.made, calls.uses);
    checked.expr_types.extend(made);
    resolution.uses.extend(uses);
}
