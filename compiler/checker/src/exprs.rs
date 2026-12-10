// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions.

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

const BOOL: Ty = Ty::Prim(Prim::Bool);
const STRING: Ty = Ty::Prim(Prim::String);

impl Checker<'_> {
    /// The type of `e`, which must not be an unhandled failure (spec 5).
    pub(crate) fn value(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        let t = self.infer(e, expected);
        self.handled(e, t)
    }

    /// Type `t` of `e`, which must not be an unhandled failure (spec 5).
    pub(crate) fn handled(&mut self, e: &Expr, t: Ty) -> Ty {
        match t {
            Ty::Result(ok, _) if self.in_example => *ok,
            // `Int(text) + 1 catch 0`: the `catch` handles it (spec 1.8).
            Ty::Result(ok, err) if self.catching.takes(e.span, &err) => *ok,
            // The one error a call may leave unhandled: a failure there
            // is a panic with its message (spec 5.10).
            Ty::Result(ok, err) if matches!(*err, Ty::Builtin("MemoryError", _)) => {
                self.unhandled_memory.insert((e.span.start, e.span.end));
                *ok
            }
            Ty::Result(ok, _) => {
                let what = self.describe(e);
                // `xs.filter(x => valid(x))`: a lambda fails only through
                // its own `try` (spec 3.3).
                let in_lambda = self.ctx.as_ref().is_some_and(|c| c.name == "this lambda");
                let checked = self.sizes.checks.get(&(e.span.start, e.span.end));
                let message = if let Some((_, n, shown)) = checked {
                    let n = match self.inf.resolve_keep(n) {
                        Ty::Num(v) => v.to_string(),
                        other => self.show(&other),
                    };
                    let shown = shown.replace("{n}", &n);
                    format!(
                        "a value may not fit `{shown}`, so making one can fail: write `try {shown}(…)`, or handle the `SizeError` with `catch` (spec 2.9)"
                    )
                } else if in_lambda {
                    format!(
                        "{what} can fail: write `try` before it to pass the error on from this lambda, which the call that takes the lambda then passes on (spec 3.3), or handle it here with `catch` or `match`"
                    )
                } else {
                    format!("{what} can fail: handle the error with `try`, `catch` or `match`")
                };
                self.error(e.span, Code::CanFail, message);
                *ok
            }
            t => t,
        }
    }

    /// The type of `e`; a call that can fail gives `Ty::Result`.
    pub(crate) fn infer(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        let t = self.infer_kind(e, expected);
        let t = self.size_literal(e, expected, t);
        self.expr_types.push((e.span, t.clone()));
        t
    }

    fn infer_kind(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        // Where a `Json` is expected, a literal becomes one (spec 2.12).
        if let Some(json) = expected.filter(|t| self.is_json(t))
            && crate::json::json_literal_kind(e)
        {
            let json = self.inf.resolve(json);
            return self.json_literal(e, &json);
        }
        if let Some(t) = self.big_constant(e, expected) {
            return t;
        }
        self.note_exact_constant(e);
        match &e.kind {
            ExprKind::Tagged { tag, args } => self.tagged(tag, args),
            ExprKind::BigInt(_) => Ty::Prim(Prim::BigInt),
            ExprKind::Int(_) | ExprKind::Float(_) => {
                let kind = if matches!(e.kind, ExprKind::Int(_)) {
                    VarKind::IntLiteral
                } else {
                    VarKind::FloatLiteral
                };
                let t = self.inf.fresh(kind);
                self.literals.push((e.span.start, t.clone()));
                let text = match &e.kind {
                    ExprKind::Float(text) => text.clone(),
                    ExprKind::Int(n) => n.to_string(),
                    _ => unreachable!("matched above"),
                };
                self.float_texts.push((e.span, text));
                t
            }
            ExprKind::Char(_) => Ty::Prim(Prim::Char),
            ExprKind::Bool(_) => BOOL,
            ExprKind::Infinity => self.infinity(e, expected),
            ExprKind::Str(parts) => {
                for part in parts {
                    if let StrPart::Expr(x) = part {
                        // `` `{" or "}` `` reads as one template holding a
                        // string: say what was meant (spec 1.7).
                        // A `{` the line ends before closing (`` `{` ``)
                        // already has its error: both strings end there.
                        if x.span.end != e.span.end
                            && matches!(&x.kind, ExprKind::Str(inner) if inner.iter().all(|p| matches!(p, StrPart::Text(_))))
                        {
                            self.warn(
                                x.span,
                                Code::Check, "this `{…}` holds only text, so the template goes on past it: write `\\{` for a brace, or the text in quotes (spec 1.7)",
                            );
                        }
                        self.value(x, None);
                        self.check_secret(x, "text");
                    }
                }
                STRING
            }
            ExprKind::None => match expected.map(|t| self.inf.shallow(t)) {
                Some(t @ Ty::Optional(_)) => t,
                _ => Ty::Optional(Box::new(self.fresh())),
            },
            ExprKind::Name(id) => {
                let t = self.name(id, expected);
                self.note_narrowed(id, e.span, &t);
                t
            }
            ExprKind::Is(x, t) => self.is_check(x, t, e.span),
            ExprKind::SelfValue => self
                .ctx
                .as_ref()
                .and_then(|c| c.self_ty.clone())
                .unwrap_or(Ty::Error),
            ExprKind::It => self.its.last().cloned().unwrap_or(Ty::Error),
            ExprKind::List(items) | ExprKind::ListOf(items) => self.list_literal(items, expected),
            ExprKind::ItemsFor { .. } => self.items_for(e, expected),
            ExprKind::NoItem => Ty::Never,
            ExprKind::Map(entries) => self.dict_literal(entries, expected),
            ExprKind::Tuple(items) => self.tuple_literal(items, expected),
            ExprKind::AnonRecord(fields) => self.record_literal(fields, expected),
            ExprKind::Unary(op, x) => self.unary(*op, x, expected),
            ExprKind::Binary(op, l, r) => self.binary(*op, l, r),
            ExprKind::Compare(first, links) => self.chain(first, links),
            ExprKind::Call {
                callee,
                generics,
                args,
            } => {
                self.note_dot_receivers(callee, args);
                let t = self.call(e, callee, generics, args, expected);
                self.flow_call(callee, args);
                self.note_type_of(e, callee, args);
                t
            }
            // A part of a value frozen all the way down is frozen (2.20).
            ExprKind::Field {
                base,
                name,
                optional,
            } => {
                let t = self.field(e, base, name, *optional);
                self.part_of(base, t)
            }
            ExprKind::TupleField { base, index } => {
                let t = self.value(base, None);
                match self.inf.resolve(&t) {
                    Ty::Tuple(ts) if (*index as usize) < ts.len() => {
                        self.part_of(base, ts[*index as usize].clone())
                    }
                    Ty::Error | Ty::Var(_) => Ty::Error,
                    other => {
                        let shown = self.show(&other);
                        self.error(
                            e.span,
                            Code::TypeMismatch,
                            format!("`{shown}` has no element {index}"),
                        );
                        Ty::Error
                    }
                }
            }
            ExprKind::Index { base, index } => {
                let t = self.index(base, index);
                self.check_fixed_index(base, index);
                self.part_of(base, t)
            }
            // Only inside `[ ]`, where `index` types them (spec 2.19).
            ExprKind::FromEnd(_) | ExprKind::Part { .. } | ExprKind::Dims(_) => Ty::Error,
            ExprKind::With { base, fields } => self.with(e.span, base, fields),
            ExprKind::If { .. }
            | ExprKind::IfLet { .. }
            | ExprKind::Match { .. }
            | ExprKind::Select(_) => {
                let t = self.branching(e, expected);
                self.flow_branches(e);
                t
            }
            ExprKind::Block(b) => self.block_value(b, expected),
            ExprKind::Lambda { params, body } => self.lambda(params, body, expected),
            ExprKind::DotLambda(body) => {
                let (param, ret) = match expected.map(|t| self.inf.shallow(t)) {
                    Some(Ty::Fn(ps, r, _)) if ps.len() == 1 => (ps[0].clone(), Some(*r)),
                    _ => (self.fresh(), None),
                };
                // `.amount` can't fail, whatever the wanted type allows.
                let ret = ret.map(|r| match self.inf.shallow(&r) {
                    Ty::Result(ok, _) => *ok,
                    r => r,
                });
                self.its.push(param.clone());
                self.lambdas.push(body.span);
                self.dot_lambda_secrets(e.span, true);
                let t = match &ret {
                    Some(r) => self.check_expect(body, r),
                    None => self.value(body, None),
                };
                // A lambda can't return a secret but its value's (8.7).
                self.check_secret_return(body, "this lambda");
                self.dot_lambda_secrets(e.span, false);
                self.lambdas.pop();
                self.its.pop();
                Ty::Fn(vec![param], Box::new(t), None)
            }
            ExprKind::Try { expr, context } => self.try_expr(expr, context.as_deref()),
            ExprKind::Catch {
                expr,
                binding,
                handler,
            } => self.catch_expr(expr, binding.as_ref(), handler, expected),
            ExprKind::Fail(x) => self.fail(e, x),
            ExprKind::Return(value) => self.return_expr(e, value.as_deref()),
            ExprKind::Break(label) => {
                self.check_jump(label, "break", e.span);
                Ty::Never
            }
            ExprKind::Continue(label) => {
                self.check_jump(label, "continue", e.span);
                Ty::Never
            }
            // The spawned code may fail: its error comes out of `.wait()`
            // (spec 9.1).
            ExprKind::Spawn(kind, x, within) => {
                if let Some(d) = within {
                    let duration = self.builtin_ty("Duration");
                    self.check_expect(d, &duration);
                }
                self.note_loud();
                self.copies.push((x.span.start, "task"));
                self.own_thread.push(*kind == kavach_ast::SpawnKind::Thread);
                let outer_loops = std::mem::take(&mut self.loops);
                let t = self.infer(x, None);
                self.loops = outer_loops;
                self.copies.pop();
                self.own_thread.pop();
                if *kind == kavach_ast::SpawnKind::Process {
                    self.check_process_call(x, &t);
                } else {
                    self.note_spawn_parts(x);
                }
                let t = match t {
                    Ty::Result(ok, _) => *ok,
                    t => t,
                };
                Ty::Builtin("Task", vec![t])
            }
            ExprKind::Arena(b) => {
                self.arenas.push(b.span);
                let t = self.block_value(b, expected);
                self.arenas.pop();
                t
            }
            ExprKind::Unsafe(b) => {
                self.check_unsafe(e.span);
                self.in_unsafe += 1;
                let t = self.block_value(b, expected);
                self.in_unsafe -= 1;
                t
            }
            ExprKind::Scoped { call, body } => self.scoped(call, body, expected),
            ExprKind::Provide { name, value, body } => {
                self.provide(e, (name, value, body), expected, false)
            }
            ExprKind::On { place, value } => self.placed_value(place, value, expected),
            ExprKind::Error => Ty::Error,
        }
    }

    /// A variant written without its union's name: always an error, which
    /// says what to write (decision 0070).
    pub(crate) fn bare_variant(&mut self, id: &Ident, of: kavach_resolver::DefId) {
        let union = self.def_name(of).to_string();
        self.error(
            id.span,
            Code::Variant,
            format!(
                "`{}` is a variant of `{union}`: write `{union}.{}` (decision 0070)",
                id.name, id.name
            ),
        );
    }

    fn unary(&mut self, op: UnaryOp, x: &Expr, expected: Option<&Ty>) -> Ty {
        match op {
            UnaryOp::Not => self.check_expect(x, &BOOL),
            UnaryOp::Deref => self.deref(x),
            UnaryOp::Neg | UnaryOp::BitNot => {
                // `-infinity` is a `Float32` where one is expected (spec 1.7).
                let infinity = matches!(x.kind, ExprKind::Infinity);
                let t = self.value(x, expected.filter(|_| infinity));
                let method = if op == UnaryOp::Neg { "neg" } else { "bit_not" };
                if let Some(out) = self.user_unary(method, x, &t) {
                    return out;
                }
                if op == UnaryOp::BitNot
                    && (self.bits_on_bool(x, &t, "~") || self.no_bits_on_range(x, &t, "~"))
                {
                    Ty::Error
                } else if self.require_number(x, &t, op == UnaryOp::BitNot) {
                    self.signed_for_minus(op, x, &t)
                } else {
                    Ty::Error
                }
            }
        }
    }

    /// Whether `t`, an operator's operand, is a number (a whole one when
    /// `int_only`): an operator the type doesn't have is `operators`.
    pub(crate) fn require_number(&mut self, e: &Expr, t: &Ty, int_only: bool) -> bool {
        self.number_or(e, t, int_only, Code::Operators)
    }

    pub(crate) fn number_or(&mut self, e: &Expr, t: &Ty, int_only: bool, code: Code) -> bool {
        let ok = match self.inf.resolve(t) {
            Ty::Prim(p) => {
                if int_only {
                    p.is_int()
                } else {
                    p.is_numeric()
                }
            }
            Ty::Var(v) => !int_only || self.inf.kind(v) != VarKind::FloatLiteral,
            Ty::Error | Ty::Never => true,
            // A type parameter with a number bound (spec 2.9).
            Ty::Param(_) => !int_only && self.number_param(t, false),
            _ => false,
        };
        if !ok && let Ty::Param(_) = self.inf.resolve(t) {
            let name = self.show(t);
            self.error(e.span, code, format!("`{name}` isn't known to be a number: write `{name}: Number` (spec 2.9), or an operator's bound, as `{name}: Add` (spec 2.16)"));
            return ok;
        }
        if !ok {
            let shown = self.show(t);
            let what = if int_only { "an integer" } else { "a number" };
            // A value that may be missing: say how to get the number out.
            // It is a number's optional, not an operator it lacks (13.6).
            let (hint, code) = match self.inf.resolve(t) {
                Ty::Optional(_) => (
                    ": it may be `none`, so give a default with `?? 0`, or check it with `if let` (spec 2.7)",
                    Code::TypeMismatch,
                ),
                _ => ("", code),
            };
            let help = self.unknown_help(t, e, "Int", "…");
            self.error(
                e.span,
                code,
                format!("expected {what}, found `{shown}`{hint}{help}"),
            );
        }
        ok
    }

    fn binary(&mut self, op: BinaryOp, l: &Expr, r: &Expr) -> Ty {
        use BinaryOp::*;
        match op {
            And | Or => {
                self.check_expect(l, &BOOL);
                // `x is String and x.len() > 2` (spec 2.15).
                let narrowed = match op {
                    And => self.narrowings(l, &|n| crate::is_checks::assigns(r, n)),
                    _ => Vec::new(),
                };
                let saved = self.narrow(&narrowed, false);
                self.check_expect(r, &BOOL);
                self.unnarrow(saved);
                BOOL
            }
            // A collection's number doesn't matter to an operator (2.9).
            Eq | NotEq | Lt | Le | Gt | Ge => {
                let lt = self.plain_value(l);
                if !matches!(op, Eq | NotEq) && self.refuse_unknown_operand(op, l, r, &lt) {
                    return BOOL;
                }
                // `reflect.type_of(a) == Order` (spec 14.32).
                if matches!(op, Eq | NotEq)
                    && let Some(t) = self.type_compare(&lt, r)
                {
                    return t;
                }
                if !matches!(op, Eq | NotEq)
                    && let Some(t) = self.user_binary(op, l, r, &lt)
                {
                    return t;
                }
                // A view and a `String` compare by their text (spec 2.18).
                if !self.compare_text(&lt, r) {
                    self.expect_read(r, &lt);
                    self.check_compare(op, l, r, &lt);
                }
                if !matches!(op, Eq | NotEq) {
                    let what = format!("`{}`", op.as_str());
                    self.require_order(&lt, l.span, &what);
                }
                BOOL
            }
            // `0..xs.max() ?? 0` is `(0..xs.max()) ?? 0` (spec 1.8).
            Default if matches!(l.kind, ExprKind::Binary(Range | RangeInclusive, ..)) => {
                self.error(
                    l.span,
                    Code::Check, "`??` binds looser than `..`, so this range is on its left: put the `??` in parentheses, as in `0..(xs.max() ?? 0)`",
                );
                Ty::Error
            }
            Default => self.check_default(l, r),
            // `0..infinity` (spec 1.8).
            Range | RangeInclusive if matches!(r.kind, ExprKind::Infinity) => {
                self.endless_range(op, l, r)
            }
            Range | RangeInclusive => {
                let lt = self.value(l, None);
                if !self.require_number(l, &lt, true) {
                    self.value(r, None);
                    return Ty::Error;
                }
                self.check_expect(r, &lt);
                Ty::Range(Box::new(lt))
            }
            _ => {
                let lt = self.plain_value(l);
                if self.refuse_unknown_operand(op, l, r, &lt) {
                    return Ty::Error;
                }
                if let Some(t) = self.ptr_offset(op, &lt, r, l.span) {
                    return t;
                }
                // `a + b` on a program's own type (spec 2.16).
                if let Some(t) = self.user_binary(op, l, r, &lt) {
                    return t;
                }
                if op == MatMul {
                    self.value(r, None);
                    if !matches!(self.inf.resolve(&lt), Ty::Error) {
                        let shown = self.show(&lt);
                        self.error(l.span, Code::TypeMismatch, format!("`@` is the matrix product, for a `Tensor` (spec 14.33) or a type with `MatMul` (2.16), and this is `{shown}`: multiply numbers with `*`"));
                    }
                    return Ty::Error;
                }
                if op == Add && matches!(self.inf.resolve(&lt), Ty::Prim(Prim::Bytes)) {
                    let bytes = Ty::Prim(Prim::Bytes);
                    self.check_expect(r, &bytes);
                    return bytes;
                }
                // `xs + ys`: a new list (spec 2.2).
                if op == Add && matches!(self.inf.resolve(&lt), Ty::List(_)) {
                    self.check_expect(r, &lt);
                    return lt;
                }
                if op == Add && matches!(self.inf.resolve(&lt), Ty::Prim(Prim::String)) {
                    self.check_expect(r, &STRING);
                    return STRING;
                }
                let int_only = matches!(op, BitAnd | BitOr | BitXor | Shl | Shr);
                if int_only && self.bits_on_bool(l, &lt, op.as_str()) {
                    self.value(r, None);
                    return Ty::Error;
                }
                let number = self.require_number(l, &lt, int_only)
                    && !(int_only && self.no_bits_on_range(l, &lt, op.as_str()));
                if !number || (op == Pow && !self.check_power(l, &lt)) {
                    self.value(r, None);
                    return Ty::Error;
                }
                if self.fraction_for_number(&lt, r) {
                    return lt;
                }
                self.right_operand(op, r, &lt);
                lt
            }
        }
    }
}
