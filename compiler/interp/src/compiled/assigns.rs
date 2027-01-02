// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Assignments to a variable, `x op= v`, and to an item of a list in a
//! variable, `xs[i] = v` and `xs[i] op= v`, compiled: the place worked
//! out as `place` works it out, its key by compiled code, the rest as
//! `assign_with` does it. A number changed by a number, `sum += x`, is
//! stored where it is. Any other assignment is `assign_with`'s.

use super::Code;
use super::exprs::quick;
use crate::interp::Interp;
use crate::places::{Place, Step};
use crate::value::Value;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};

impl<'a> Interp<'a> {
    /// `target op= value`, as `assign_with` works it out.
    pub(super) fn assign_code(
        &self,
        target: &'a Expr,
        op: AssignOp,
        value: &'a Expr,
        span: Span,
    ) -> Code<'a> {
        // `xs = add(xs, x)`: `xs` lets go of its value for the call.
        if let ExprKind::Name(id) = &target.kind
            && op.binary().is_none()
            && self.c.drop_types.is_empty()
            && let Some(def) = self.local(id)
            && let Some(read) = kavach_checker::given_once(id, value)
            && self.lets_go_for(def, value)
        {
            self.tables.last_reads.borrow_mut().insert(read);
        }
        let code = match (&target.kind, &value.kind) {
            // `s = match s { … }`: `s` lets go of its value (spec 6.1).
            (ExprKind::Name(id), ExprKind::Match { scrutinee, arms })
                if op.binary().is_none()
                    && self.c.drop_types.is_empty()
                    && kavach_checker::rebuilds_itself(id, value) =>
            {
                self.match_code(value, scrutinee, arms, self.local(id))
            }
            _ => self.expr_code(value),
        };
        match self.place_kind(target, op, value) {
            Some(Some(def)) => self.var_assign(target, (op, def), value, code, span),
            Some(None) => self.item_assign(target, op, value, code, span),
            None => Box::new(move |i| i.assign_with(target, op, (value, &*code), span).map(unit)),
        }
    }

    /// Whether `target` is compiled here: `Some(Some(def))` for variable
    /// `def` changed by an operator, `Some(None)` for an item of a list.
    fn place_kind(&self, target: &'a Expr, op: AssignOp, value: &'a Expr) -> Option<Option<DefId>> {
        // An operator of a program's own type, or text with a limit.
        let at = (target.span.start, target.span.end);
        let own = (target.span.start, value.span.end);
        if self.c.chain_ops.contains_key(&own) || self.c.numbers.texts.contains_key(&at) {
            return None;
        }
        match &target.kind {
            ExprKind::Name(id) => {
                if op.binary().is_none() {
                    kavach_checker::grows_itself(id, value, &self.c.expr_types)?;
                }
                Some(Some(self.local(id)?))
            }
            ExprKind::Index { base, index } => {
                let ExprKind::Name(id) = &base.kind else {
                    return None;
                };
                if matches!(index.kind, ExprKind::FromEnd(_) | ExprKind::Part { .. }) {
                    return None;
                }
                // `xs[i] = xs[i].f()`: the receiver is held (`receivers.rs`).
                if let ExprKind::Call { callee, .. } = &value.kind
                    && let ExprKind::Field { base, .. } = &callee.kind
                    && base.span == target.span
                {
                    return None;
                }
                self.local(id)?;
                Some(None)
            }
            _ => None,
        }
    }

    /// `x op= v`: a number changed by a number is stored where it is.
    fn var_assign(
        &self,
        target: &'a Expr,
        (op, def): (AssignOp, DefId),
        value: &'a Expr,
        code: Code<'a>,
        span: Span,
    ) -> Code<'a> {
        // `xs = xs + [x]`, which `place_kind` looked at: the variable lets
        // go of its list, so it grows in place (spec 6.1).
        if let (None, ExprKind::Binary(bin, _, x)) = (op.binary(), &value.kind) {
            let right = self.expr_code(x);
            return Box::new(move |i| {
                if !i.held.is_empty() {
                    return i.assign_with(target, op, (value, &*code), span).map(unit);
                }
                let x = right(i)?;
                let Some(old) = i.frame().vars.remove(&def) else {
                    return i.assign_with(target, op, (value, &*code), span).map(unit);
                };
                let made = i.arith(*bin, old, x, value.span)?;
                i.frame().vars.insert(def, made);
                Ok(Value::Unit)
            });
        }
        Box::new(move |i| {
            let Some(bin) = op.binary() else {
                return i.assign_with(target, op, (value, &*code), span).map(unit);
            };
            let current = match i.frame().vars.get(&def) {
                Some(v @ (Value::Float(_) | Value::Int(..))) => v.copied(),
                _ => return i.assign_with(target, op, (value, &*code), span).map(unit),
            };
            let v = match code(i) {
                Ok(v) => v,
                Err(stop) => return Err(stop),
            };
            if let Some(made) = quick(bin, &current, &v) {
                current.let_go();
                v.let_go();
                if let Some(old) = i.frame().vars.insert(def, made) {
                    old.let_go();
                }
                return Ok(Value::Unit);
            }
            let place = Place::new(Some(def), Vec::new());
            (i.assign_op(target, value, (&place, bin), (current, v), span)).map(unit)
        })
    }

    /// `xs[k] = v` and `xs[k] op= v`, `k` worked out by its code.
    fn item_assign(
        &self,
        target: &'a Expr,
        op: AssignOp,
        value: &'a Expr,
        code: Code<'a>,
        span: Span,
    ) -> Code<'a> {
        let ExprKind::Index { base, index } = &target.kind else {
            unreachable!("an item");
        };
        let ExprKind::Name(id) = &base.kind else {
            unreachable!("an item of a variable");
        };
        let (def, key) = (self.use_at(id.span.start), self.expr_code(index));
        Box::new(move |i| {
            let key = match key(i) {
                Ok(k) => k,
                Err(stop) => return Err(stop),
            };
            let place = Place::new(def, vec![Step::Index(key)]);
            let Some(bin) = op.binary() else {
                let made = code(i);
                i.held_receiver = None;
                return match made {
                    Ok(v) => i.store(&place, v, span).map(unit),
                    Err(stop) => Err(stop),
                };
            };
            let current = match i.read_place(&place, target) {
                Ok(v) => v,
                Err(stop) => return Err(stop),
            };
            match code(i) {
                Ok(v) => (i.assign_op(target, value, (&place, bin), (current, v), span)).map(unit),
                Err(stop) => Err(stop),
            }
        })
    }

    /// Whether variable `def` may let go of its value for `value`, a call
    /// or `try` of one: of a function of the program's own, by its name,
    /// that gives no argument back (`inout`), or of a method, whose receiver
    /// is read as a value when the method doesn't change it in place.
    fn lets_go_for(&self, def: DefId, value: &Expr) -> bool {
        let tried = kavach_checker::tried_call(value);
        if tried.is_some() && self.c.resolution.defs[def].kind == DefKind::Param {
            return false;
        }
        let call = tried.unwrap_or(value);
        let ExprKind::Call { callee, .. } = &call.kind else {
            return false;
        };
        let ExprKind::Name(f) = &callee.kind else {
            return matches!(callee.kind, ExprKind::Field { .. });
        };
        (self.use_at(f.span.start).and_then(|d| self.fns.get(&d)))
            .is_some_and(|f| f.params.iter().all(|p| !p.is_inout))
    }

    /// The variable or parameter `id` names, where it is used.
    fn local(&self, id: &Ident) -> Option<DefId> {
        let def = self.use_at(id.span.start)?;
        match self.c.resolution.defs[def].kind {
            DefKind::Local { .. } | DefKind::Param => Some(def),
            _ => None,
        }
    }
}

fn unit<'a>((): ()) -> Value<'a> {
    Value::Unit
}

#[cfg(test)]
mod tests {
    /// Assignments compiled give what `assign_with` gave: items changed in
    /// place, text added to, `inf`, and an overflow's panic and line.
    #[test]
    fn assignments_give_what_they_gave() {
        let src = "fn grow(start: Int8) {\n    let big = start\n    for _ in 0..3 {\n        big += 10\n        print(big)\n    }\n}\n\nfn main() {\n    let xs = [1.0, 2.0, 3.0]\n    let total = 0.0\n    let n = 0\n    for i in 0..3 {\n        xs[i] *= 2.0\n        xs[i] = xs[i] + 0.5\n        total += xs[i]\n        n += 1\n    }\n    let s = \"Anna\"\n    s += \" and Liam\"\n    let half = 1.0\n    half /= 0.0\n    print(`{xs} {total} {n} {s} {half}`)\n    grow(Int8(100))\n}\n";
        let program = kavach_driver::compile(src, "assigns.kav", Default::default());
        let out = crate::run(&program);
        let want = "[2.5, 4.5, 6.5] 13.5 3 Anna and Liam inf\n110\n120\n";
        assert_eq!(out.stdout, want);
        let panic = "panic: integer overflow: 120 + 10 doesn't fit in Int8\n  at assigns.kav:4";
        assert!(out.stderr.contains(panic), "{}", out.stderr);
    }
}
