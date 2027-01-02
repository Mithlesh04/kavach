// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `s.update(f)` and `s.update_with(f)` on a `Shared` (spec 6.2): `f`
//! runs while the value is held, and may not wait. An `update` of the
//! same value inside `f` panics, as its change would be lost.

use crate::compiled::Code;
use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_ast::{BinaryOp, Block, Expr, ExprKind, FnDecl, Ident, Stmt, StmtKind};
use kavach_checker::{LastChange, OwnCode};
use kavach_resolver::DefId;
use std::cell::RefCell;
use std::rc::Rc;

/// A `Shared` value whose `update` runs a function that ends with one
/// change to it (spec 6.2): the cell, and how deep that function's frame
/// is, so the change is known when it comes. `going` is the variable whose
/// next change the `Shared` lets go of the value for (`let_go_of`).
pub(crate) struct Lent<'a> {
    cell: Rc<RefCell<Value<'a>>>,
    depth: usize,
    going: Option<DefId>,
}

/// The last change of an `update`'s function: the parameter, and the
/// variable changed, or `None` for `p + x`.
#[derive(Clone, Copy)]
pub(crate) struct Change {
    /// `None` is `self`.
    param: Option<DefId>,
    var: Option<DefId>,
    /// Working out what it is given calls nothing (`LastChange::plain`).
    plain: bool,
}

thread_local! {
    /// The `Shared` values whose `update` this thread's task is running,
    /// innermost last. Each task has its own thread, and nothing inside
    /// an `update` waits, so no other task's `update` comes between.
    static UPDATING: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

impl<'a> Interp<'a> {
    /// `cell.update(f)`, or `cell.update_with(f)` when `with`.
    pub(crate) fn shared_update(
        &mut self,
        cell: &Rc<RefCell<Value<'a>>>,
        f: Value<'a>,
        with: bool,
        span: Span,
    ) -> Eval<'a> {
        let at = Rc::as_ptr(cell) as usize;
        if UPDATING.with(|u| u.borrow().contains(&at)) {
            return Err(self.panic("`update` was called inside its own `update`", span));
        }
        let lends = matches!(&f, Value::Closure(c) if self.ends_with_change(&c.params, c.body));
        if lends {
            self.lent.push(Lent {
                cell: Rc::clone(cell),
                depth: self.frames.len() + 1,
                going: None,
            });
        }
        let current = cell.borrow().clone();
        // Held while the function runs: it may not wait (6.2).
        UPDATING.with(|u| u.borrow_mut().push(at));
        kavach_runtime_core::tasks::hold(true);
        let next = self.call_value(f, vec![current], span);
        kavach_runtime_core::tasks::hold(false);
        if lends {
            self.lent.pop();
        }
        UPDATING.with(|u| u.borrow_mut().pop());
        // `update` gives the new value; `update_with` the second of the
        // pair its function gives.
        let (next, result) = match (with, next?) {
            (false, next) => (next.clone(), next),
            (true, Value::Tuple(pair)) if pair.len() == 2 => (pair[0].clone(), pair[1].clone()),
            (true, other) => (other, Value::Unit),
        };
        *cell.borrow_mut() = next;
        Ok(result)
    }

    /// Whether the lambda with `params` and `body` ends with one change to
    /// its parameter. Looked at before its first run, so
    /// its code (`lent_code`) is made knowing it.
    pub(crate) fn ends_with_change(&mut self, params: &[Option<DefId>], body: &'a Expr) -> bool {
        let key = body as *const Expr as usize;
        if let Some(&known) = self.tables.lending.borrow().get(&key) {
            return known;
        }
        let types = &self.c.expr_types;
        let mut known = self.note_change(params, false, |given, own| {
            kavach_checker::last_change(body, given, types, own)
        });
        if !known {
            for end in kavach_checker::lambda_ends(body) {
                known |= self.note_change(params, false, |given, own| {
                    kavach_checker::last_change_of(end, given, types, own)
                });
            }
        }
        self.tables.lending.borrow_mut().insert(key, known);
        known
    }

    /// Notes the change that `b`, the body of `f`, ends with, if any, before
    /// its code is made: the parameter lets go of its value for it. Not when
    /// something reads the parameters after the body.
    pub(crate) fn lets_go_at_its_end(&mut self, f: &'a FnDecl, b: &'a Block) {
        if !f.ensures.is_empty() {
            return;
        }
        let params: Vec<Option<DefId>> = (f.params.iter())
            .filter(|p| !p.is_inout)
            .map(|p| self.decl.get(&p.name.span.start).copied())
            .collect();
        let method = f
            .params
            .first()
            .is_some_and(|p| p.name.name == "self" && !p.is_inout);
        for end in kavach_checker::ends(&b.stmts) {
            self.note_change(&params, method, |given, own| {
                kavach_checker::last_change_of(end, given, &self.c.expr_types, own)
            });
        }
        self.hand_on(&params, kavach_checker::given_at_ends(&b.stmts));
    }

    /// Notes the last reads of `params` in `ends`, what a function gives:
    /// one read once there hands its value on, as in
    /// `fn add(log: Log, x: Int) -> Log { added(log, x) }`, so what `added`
    /// does may change it in place (spec 6.1).
    pub(crate) fn hand_on(&self, params: &[Option<DefId>], ends: Vec<&Expr>) {
        if !self.c.drop_types.is_empty() {
            return;
        }
        let mut reads = self.tables.last_reads.borrow_mut();
        for (_, at) in ends.into_iter().flat_map(kavach_checker::read_once) {
            if self.use_at(at).is_some_and(|d| params.contains(&Some(d))) {
                reads.insert(at);
            }
        }
    }

    /// Keeps the change `find` finds to one of `params`, for `lent_code`.
    fn note_change(
        &self,
        params: &[Option<DefId>],
        method: bool,
        find: impl Fn(&dyn Fn(&Ident) -> bool, &OwnCode) -> Option<LastChange<'a>>,
    ) -> bool {
        let param_at =
            |id: &Ident| (self.use_at(id.span.start)).filter(|d| params.contains(&Some(*d)));
        let given = |id: &Ident| param_at(id).is_some();
        let own = OwnCode {
            drops: !self.c.drop_types.is_empty(),
            invariants: &self.c.invariant_records,
            method,
        };
        let change = find(&given, &own).and_then(|l| {
            let var = match l.var {
                Some(id) => Some(self.use_at(id.span.start)?),
                None => None,
            };
            let param = match l.param {
                Some(id) => Some(param_at(id)?),
                None => None,
            };
            let plain = l.plain;
            if !l.tried.is_empty() {
                let mut tried = self.tables.tried.borrow_mut();
                tried.insert((l.at.start, l.at.end), l.tried);
            }
            Some((l.at, Change { param, var, plain }))
        });
        let known = change.is_some();
        if let Some((at, change)) = change {
            let mut changes = self.tables.changes.borrow_mut();
            changes.insert((at.start, at.end), change);
        }
        known
    }

    /// `code`, statement `s`'s, when `s` is the change a lambda ends with:
    /// the parameter lets go of the value first, so it is changed in place
    /// when nothing else holds it, as in `fold`. In an `update`'s function
    /// the `Shared` lets go of it too: at once, or, when the change is given
    /// something that may call `get`, once that is worked out. A panic leaves the value as it was,
    /// and the `Shared` takes it back.
    pub(crate) fn lent_code(&self, s: &'a Stmt, code: Code<'a>) -> Code<'a> {
        let at = (s.span.start, s.span.end);
        let change = self.tables.changes.borrow().get(&at).copied();
        let Some(Change {
            param,
            var: Some(var),
            plain,
        }) = change
        else {
            return code;
        };
        let tried = self.tables.tried.borrow_mut().remove(&at);
        let tried: Vec<Code<'a>> = (tried.iter().flatten())
            .filter_map(|s| self.tried_code(s))
            .collect();
        Box::new(move |i| {
            for new_number in &tried {
                new_number(i)?;
            }
            match param {
                Some(param) => drop(i.frame().vars.remove(&param)),
                None => i.frame().self_value = None,
            }
            let Some(lent) = i.lent_here() else {
                return code(i);
            };
            let cell = Rc::clone(&lent.cell);
            match plain {
                true => *cell.borrow_mut() = Value::Unit,
                false => lent.going = Some(var),
            }
            let done = code(i);
            if done.is_err()
                && let Some(v) = i.frame().vars.get(&var)
            {
                *cell.borrow_mut() = v.clone();
            }
            done
        })
    }

    /// The new number `s`, a change to a number field, gives it, for the
    /// panic it may end with (`LastChange::tried`).
    fn tried_code(&self, s: &'a Stmt) -> Option<Code<'a>> {
        let StmtKind::Assign { target, op, value } = &s.kind else {
            return None;
        };
        let new = self.expr_code(value);
        let Some(bin) = op.binary() else {
            return Some(new);
        };
        let (old, span) = (self.expr_code(target), s.span);
        Some(Box::new(move |i| {
            let (a, b) = (old(i)?, new(i)?);
            i.arith(bin, a, b, span)
        }))
    }

    /// The code of lambda body `body`, `p + x`: `p` lets go of its value,
    /// as in `lent_code`.
    pub(crate) fn lent_sum(&self, body: &'a Expr) -> Option<Code<'a>> {
        let at = (body.span.start, body.span.end);
        let change = self.tables.changes.borrow().get(&at).copied()?;
        let (
            Change {
                param: Some(param),
                var: None,
                ..
            },
            ExprKind::Binary(BinaryOp::Add, _, r),
        ) = (change, &body.kind)
        else {
            return None;
        };
        let (whole, right) = (self.expr_code(body), self.expr_code(r));
        Some(Box::new(move |i| {
            if !i.held.is_empty() {
                return whole(i);
            }
            let x = right(i)?;
            let Some(p) = i.frame().vars.remove(&param) else {
                return whole(i);
            };
            if let Some(lent) = i.lent_here() {
                *lent.cell.borrow_mut() = Value::Unit;
            }
            i.arith(BinaryOp::Add, p, x, body.span)
        }))
    }

    /// The `Shared` lent to the function running now.
    fn lent_here(&mut self) -> Option<&mut Lent<'a>> {
        let depth = self.frames.len();
        self.lent.last_mut().filter(|l| l.depth == depth)
    }

    /// Variable `def` is about to change: when it holds what a `Shared`
    /// lent for this change, the `Shared` lets go of it.
    pub(crate) fn let_go_of(&mut self, def: DefId) {
        if let Some(lent) = self.lent_here()
            && lent.going == Some(def)
        {
            lent.going = None;
            *lent.cell.borrow_mut() = Value::Unit;
        }
    }
}
