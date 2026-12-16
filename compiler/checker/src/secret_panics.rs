// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Panics about a secret (spec 8.7): `Int8(pin)`, `xs[pin]` and
//! `pin * pin` panic with the number in the message, so each such place is
//! noted here, once every variable's secrecy is known, and the running
//! program writes `<secret>` for the values of a panic there.

use crate::checker::Checker;
use crate::secret_flow::made_of;
use crate::secret_methods::{Gets, SelfCall};
use crate::ty::Ty;
use crate::user_ops::method_of;
use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashSet;

impl Checker<'_> {
    /// Notes where a panic may be about a secret, for the running program,
    /// and gives what holds one in the methods called on a secret, `on`,
    /// and in those an operator calls with one.
    pub(crate) fn note_secret_panics(
        &mut self,
        file: &mut File,
        on: HashSet<DefId>,
        gets: &Gets,
        calls: &[SelfCall],
    ) -> HashSet<DefId> {
        // Most programs have no secrets, and need no walk.
        if self.secret.is_empty() && self.secret_defs.is_empty() {
            return on;
        }
        let methods = self.methods.values().chain(self.ext_methods.values());
        let mut fns: Vec<(u32, DefId)> = methods
            .flat_map(|ms| ms.values())
            .filter_map(|sig| sig.def)
            .filter_map(|def| Some((self.res.defs[def].span?.start, def)))
            .collect();
        fns.sort_unstable();
        let mut held = self.secrets_held(on, gets, calls);
        // An operator's method may use an operator on what it was given.
        loop {
            let before = held.len();
            let mut walk = Panics {
                c: &mut *self,
                fns: &fns,
                held: &held,
                operators: HashSet::new(),
            };
            kavach_ast::visit::walk_file(&mut walk, file);
            let more = walk.operators;
            let all = held.iter().copied().chain(more).collect();
            held = self.secrets_held(all, gets, calls);
            if held.len() == before {
                break;
            }
        }
        self.current_fn = None;
        held
    }
}

struct Panics<'c, 'r> {
    c: &'c mut Checker<'r>,
    /// Each method, by where its name starts: `self` is that of the last
    /// one before it.
    fns: &'c [(u32, DefId)],
    held: &'c HashSet<DefId>,
    /// The methods operators call on a secret, or with one, and their
    /// parameters.
    operators: HashSet<DefId>,
}

impl Panics<'_, '_> {
    fn is_secret(&mut self, e: &Expr) -> bool {
        let after = self.fns.partition_point(|(at, _)| *at <= e.span.start);
        self.c.current_fn = after.checked_sub(1).map(|i| self.fns[i].1);
        let (now, from) = made_of(&self.c.secrets_in(e));
        now || (from.iter()).any(|d| self.c.secret_defs.contains(d) || self.held.contains(d))
    }

    fn note(&mut self, spans: &[Span]) {
        let spans = spans.iter().map(|s| (s.start, s.end));
        self.c.made.facts.secret_panics.extend(spans);
    }

    /// `x` is the operand whose type has the operator's `methods` (spec
    /// 2.16), when a program's own type does.
    fn note_operator(&mut self, x: &Expr, methods: &[&str]) {
        let Some(Ty::Adt(def, _)) = self.c.type_at(x.span).map(|t| self.c.inf.resolve(&t)) else {
            return;
        };
        for method in methods {
            for name in self.c.variants(def, method) {
                let sig = self.c.methods.get(&def).and_then(|ms| ms.get(&name));
                let Some(m) = sig.and_then(|s| s.def) else {
                    continue;
                };
                let params = self.c.secret_flow.params.iter();
                let params = params.filter(|(of, _)| *of == m).map(|(_, p)| *p);
                self.operators.extend(params);
                self.operators.insert(m);
            }
        }
    }
}

impl VisitMut for Panics<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        // A statement's own checks: the count of `on cores(n)`, the size
        // of `const s: String<max: 5> = text`.
        let about = match &s.kind {
            StmtKind::Let { value, .. } => self.is_secret(value),
            StmtKind::For { place, iter, .. } => {
                let count = place.as_ref().and_then(|p| p.count.as_ref());
                self.is_secret(iter) || count.is_some_and(|n| self.is_secret(n))
            }
            _ => false,
        };
        if about {
            self.note(&[s.span]);
        }
        if let StmtKind::Assign { target, value, .. } = &s.kind
            && (self.is_secret(target) || self.is_secret(value))
        {
            self.note(&[s.span, target.span, value.span]);
            if let ExprKind::Index { base, .. } = &target.kind {
                self.note_operator(base, &["index_set"]);
            }
        }
        walk_stmt(self, s);
    }

    /// Where `e` is worked out from a secret, a panic there is about it.
    /// Some of its checks are placed at its parts, as an index's are, so
    /// they are noted too, but for those that can panic by themselves.
    fn expr(&mut self, e: &mut Expr) {
        let dot = matches!(e.kind, ExprKind::DotLambda(_));
        if dot {
            self.c.dot_lambda_secrets(e.span, true);
        }
        // `on cores(n) xs.sort()`: the count's check is the whole value's.
        if let ExprKind::On { place, .. } = &e.kind {
            let count = match place {
                ValuePlace::Cores(n) => n.as_deref(),
                ValuePlace::Gpu(n) => Some(&**n),
                ValuePlace::Cpu => None,
            };
            if count.is_some_and(|n| self.is_secret(n)) {
                self.note(&[e.span]);
            }
        }
        let spans = |xs: &[&Expr]| -> Vec<Span> {
            (xs.iter().filter(|x| quiet(x))).map(|x| x.span).collect()
        };
        let mut parts = match &e.kind {
            ExprKind::Unary(_, x) | ExprKind::FromEnd(x) => spans(&[x]),
            ExprKind::Binary(_, l, r) | ExprKind::Index { base: l, index: r } => spans(&[l, r]),
            ExprKind::Part { start, end, step } => {
                let all = [start, end, step].into_iter().flatten();
                spans(&all.map(|x| &**x).collect::<Vec<_>>())
            }
            ExprKind::Call { callee, args, .. } => {
                let mut at = spans(&args.iter().map(|a| &a.value).collect::<Vec<_>>());
                at.push(callee.span);
                if let ExprKind::Field { base, name, .. } = &callee.kind {
                    at.extend(spans(&[base]));
                    at.push(name.span);
                }
                at
            }
            ExprKind::Name(_) | ExprKind::Field { .. } | ExprKind::TupleField { .. } => Vec::new(),
            _ => {
                walk_expr(self, e);
                if dot {
                    self.c.dot_lambda_secrets(e.span, false);
                }
                return;
            }
        };
        if self.is_secret(e) {
            parts.push(e.span);
            self.note(&parts);
            match &e.kind {
                ExprKind::Binary(op, l, r) => {
                    for x in [l, r] {
                        self.note_operator(x, method_of(*op).as_slice());
                    }
                }
                ExprKind::Unary(_, x) => self.note_operator(x, &["neg", "bit_not"]),
                ExprKind::Index { base, .. } => self.note_operator(base, &["index", "slice"]),
                _ => {}
            }
        }
        walk_expr(self, e);
    }
}

/// Whether `x` never panics by itself: a name, a field or a literal.
fn quiet(x: &Expr) -> bool {
    !matches!(
        x.kind,
        ExprKind::Unary(..) | ExprKind::Binary(..) | ExprKind::Index { .. } | ExprKind::Call { .. }
    )
}
