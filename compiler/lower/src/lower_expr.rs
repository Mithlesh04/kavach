// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering expressions. Names, calls, data, `if`, `match`, errors and
//! lambdas each have their own `lower_*.rs` file.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, BinaryOp, ExprKind, StrPart, UnaryOp};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Shape, Stmt, Type, UnOp};

/// What a missing type from the checker is reported as.
pub(crate) const NO_TYPE: &str = "an expression the checker gave no type (a compiler bug)";

impl<'a> Lowerer<'a> {
    /// The KIR type of `e`, from the checker. The checker types every
    /// expression lowering reads, so a missing type is a compiler bug: it
    /// stops the build at its line instead of becoming `()` unnoticed.
    pub(crate) fn ty_of(&mut self, e: &ast::Expr) -> Lowered<Type> {
        match self.c.expr_types.get(&e.type_key()).cloned() {
            // `f(1)` with `f = (n: Int) => panic("…")`: it gives nothing.
            Some(kavach_checker::Ty::Error) if matches!(e.kind, ExprKind::Call { .. }) => {
                Ok(Type::Unit)
            }
            Some(ty) => self.kir_type(&ty, e.span),
            None => Err(self.unsupported(NO_TYPE, e.span)),
        }
    }

    pub(crate) fn expr(&mut self, e: &'a ast::Expr) -> Lowered<ir::Expr> {
        // What is noted at its span is its body's.
        if matches!(e.kind, ExprKind::DotLambda(_)) {
            let ty = self.ty_of(e)?;
            return self.expr_plain(e, ty);
        }
        let key = (e.span.start, e.span.end);
        if self.c.unhandled_memory.contains(&key) && self.failing_call != Some(key) {
            return self.memory_panic(e);
        }
        if self.c.caught_operands.contains(&key) && self.failing_call != Some(key) {
            return self.caught_operand(e);
        }
        let ty = self.ty_of(e)?;
        let value = self.expr_as(e, ty)?;
        let value = self.fit_text(value, e.span)?;
        let value = self.limited_iface(value, e.span)?;
        // Put into an `Unknown` here (spec 2.23).
        self.put_in_unknown(value, e.span)
    }

    /// Lowers `e`, whose type is `ty`.
    pub(crate) fn expr_as(&mut self, e: &'a ast::Expr, ty: Type) -> Lowered<ir::Expr> {
        if let Some(list) = self.range_read_as_list(e, ty) {
            return list;
        }
        // Made where its type has a `max` (spec 2.2): with that limit.
        if let Some(n) = self.limit_of(e) {
            let made = self.expr_plain(e, ty)?;
            return self.with_limit(made, &n, e.span);
        }
        self.expr_plain(e, ty)
    }

    /// `expr_as`, without a limit from the type.
    fn expr_plain(&mut self, e: &'a ast::Expr, ty: Type) -> Lowered<ir::Expr> {
        let line = self.line(e.span);
        // `return`, `break` or `continue` where a value is expected (a
        // `match` arm that gives one): the jump, in a block whose value
        // is never reached.
        if let Some((held, used)) = self.held_parts.get_mut(&(e.span.start, e.span.end)) {
            *used = true;
            let held = *held;
            return Ok(self.local_expr(held, line));
        }
        // `Order` compared with a `Type` (spec 14.32).
        if let Some(t) = self.c.unions.type_names.get(&(e.span.start, e.span.end)) {
            return self.type_value(t, ty, e.span);
        }
        if crate::lower_body::leaves(e) {
            let mut stmts = Vec::new();
            self.expr_stmt(e, &mut stmts)?;
            let kind = K::Block(Block { stmts, value: None });
            return Ok(ir::Expr { kind, ty, line });
        }
        if kavach_checker::json_literal_kind(e) && self.is_json_typed(e) {
            return self.json_literal(e, ty);
        }
        // `Decimal` and `BigInt` literals are made from their text; a
        // `BigInt` constant the checker worked out from its digits.
        let is_decimal = matches!(self.shapes.shape(ty), Some(Shape::Decimal | Shape::BigInt));
        if let (Some(f), Type::F64) = (self.c.float_constants.get(&(e.span.start, e.span.end)), ty)
        {
            return Ok(ir::Expr {
                kind: K::Float(*f),
                ty,
                line,
            });
        }
        // One that fits its type though a step of it doesn't (spec 2.1).
        if let Some((_, text)) = self.c.fitted_constants.get(&(e.span.start, e.span.end)) {
            let kind = match text.parse() {
                Ok(n) if ty.is_int() => K::Int(n),
                _ => K::Decimal(text.clone()),
            };
            return Ok(ir::Expr { kind, ty, line });
        }
        if let Some(digits) = self.c.big_constants.get(&(e.span.start, e.span.end)) {
            return Ok(ir::Expr {
                kind: K::Decimal(digits.clone()),
                ty,
                line,
            });
        }
        // `sql"…"` (spec 10.15): its tag's record, holding the text.
        if let ExprKind::Tagged { args, .. } = &e.kind {
            // A tag whose checker gave the value (decision 0163).
            if let Some(value) = self.literal_value(args, ty, line, e.span) {
                return value;
            }
            let def = self
                .shapes
                .def_of(ty)
                .ok_or_else(|| self.unsupported("this tagged literal", e.span))?;
            if let Some(value) = self.tagged_template(def, args, ty, line, e.span) {
                return value;
            }
            return self.construct(def, None, args, ty, line, e.span);
        }
        let kind = match &e.kind {
            ExprKind::BigInt(digits) if ty.is_float() => K::Float(digits.parse().unwrap_or(0.0)),
            ExprKind::BigInt(digits) => K::Decimal(digits.clone()),
            ExprKind::Int(n) if ty == Type::F64 => K::Float(*n as f64),
            ExprKind::Int(n) if ty == Type::F32 => K::Float(f64::from(*n as f32)),
            // Read straight as single precision: rounded once (spec 2.1).
            ExprKind::Float(text) if ty == Type::F32 => K::Float(f64::from(
                text.parse::<f32>()
                    .map_err(|_| self.unsupported("this number", e.span))?,
            )),
            ExprKind::Int(n) if is_decimal => K::Decimal(n.to_string()),
            ExprKind::Float(text) if is_decimal => K::Decimal(text.clone()),
            ExprKind::Int(n) => K::Int(*n as i128),
            ExprKind::Float(text) => K::Float(
                text.parse()
                    .map_err(|_| self.unsupported("this number", e.span))?,
            ),
            ExprKind::Bool(b) => K::Bool(*b),
            ExprKind::Char(c) => K::Char(*c),
            ExprKind::Str(parts) => self.string(parts)?,
            ExprKind::None => K::None,
            ExprKind::Infinity => K::Float(f64::INFINITY),
            ExprKind::SelfValue => K::Local(
                self.self_local
                    .ok_or_else(|| self.unsupported("`self` here", e.span))?,
            ),
            ExprKind::Name(id) => return self.name(id, ty, line),
            ExprKind::It => K::Local(
                *self
                    .its
                    .last()
                    .ok_or_else(|| self.unsupported("`.` outside a lambda", e.span))?,
            ),
            ExprKind::Try { expr, context } => {
                return self.try_expr(expr, context.as_deref(), line);
            }
            ExprKind::Catch {
                expr,
                binding,
                handler,
            } => return self.catch_expr(expr, binding.as_ref(), handler, ty, line),
            ExprKind::Fail(x) => return self.fail_expr(x, line),
            ExprKind::Spawn(kind, x, within) => {
                return self.spawn_within(*kind, x, within.as_deref(), ty, line);
            }
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => return self.closure(e, ty, line),
            // `*p` (spec 6.4).
            ExprKind::Unary(UnaryOp::Deref, x) => return self.ptr_load(x, None, line),
            // `-128` as an `Int8` is one literal: `128` alone doesn't fit.
            ExprKind::Unary(UnaryOp::Neg, x)
                if ty.is_int() && matches!(x.kind, ExprKind::Int(_)) =>
            {
                let ExprKind::Int(n) = x.kind else {
                    unreachable!("matched above")
                };
                K::Int(-(n as i128))
            }
            // The same in a type wider than 64 bits, held as a `BigInt`.
            ExprKind::Unary(UnaryOp::Neg, x)
                if is_decimal
                    && self.whole_of(e).is_some()
                    && matches!(x.kind, ExprKind::Int(_) | ExprKind::BigInt(_)) =>
            {
                match &x.kind {
                    ExprKind::Int(n) => K::Decimal(format!("-{n}")),
                    ExprKind::BigInt(digits) => K::Decimal(format!("-{digits}")),
                    _ => unreachable!("matched above"),
                }
            }
            // `-x` and `~x` of an `Int<bits: n>` or a range (spec 2.1).
            ExprKind::Unary(op @ (UnaryOp::Neg | UnaryOp::BitNot), x)
                if self.whole_of(e).is_some() =>
            {
                let p = self.whole_of(e).expect("checked above");
                let x = self.expr(x)?;
                let op = if *op == UnaryOp::Neg { "neg" } else { "~" };
                return Ok(self.whole_unary(op, x, p, line));
            }
            ExprKind::Unary(op, x) => {
                let op = match op {
                    UnaryOp::Neg => UnOp::Neg,
                    UnaryOp::Not => UnOp::Not,
                    UnaryOp::BitNot => UnOp::BitNot,
                    UnaryOp::Deref => unreachable!("lowered above"),
                };
                K::Unary(op, Box::new(self.expr(x)?))
            }
            ExprKind::Binary(BinaryOp::Default, l, r) => return self.default_value(l, r, ty, line),
            // `p + n`, `p - n` (spec 6.4).
            ExprKind::Binary(op @ (BinaryOp::Add | BinaryOp::Sub), l, r) if self.is_ptr(l) => {
                return self.ptr_moved(l, r, *op == BinaryOp::Sub, line);
            }
            // A range a list method reads (spec 2.2).
            ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), l, r)
                if self.is_list_type(ty) =>
            {
                return self.range_list(l, r, *op == BinaryOp::RangeInclusive, ty, line);
            }
            // A range held in a value (spec 2.2).
            ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), l, r)
                if self.range_item(ty).is_some() =>
            {
                return self.range_value(l, r, *op == BinaryOp::RangeInclusive, ty, line);
            }
            ExprKind::Binary(op, l, r) => {
                let (l, r) = (self.expr(l)?, self.expr(r)?);
                // `T` compared with `T?`: compare as optionals.
                let r = self.coerce(r, l.ty)?;
                let l = self.coerce(l, r.ty)?;
                let r = self.shift_amount(*op, r, l.ty);
                if *op == BinaryOp::Add && self.is_list_type(l.ty) {
                    return self.list_concat(l, r, line, false);
                }
                if *op == BinaryOp::Add && matches!(self.shapes.shape(l.ty), Some(Shape::Bytes)) {
                    return Ok(ir::Expr {
                        kind: K::Rt(RtOp::BytesConcat, vec![l, r]),
                        ty,
                        line,
                    });
                }
                if let Some(p) = self.whole_of(e)
                    && (binary_op(*op).is_some() || *op == BinaryOp::Pow)
                {
                    return Ok(self.whole_binary(*op, l, r, p, line));
                }
                if *op == BinaryOp::Pow {
                    return Ok(self.power(l, r, line));
                }
                // In a `Decimal<digits: …, places: …>` (spec 2.1).
                if let Some(p) = self.places_at(e.span)
                    && let Some(bin) = binary_op(*op)
                {
                    return Ok(self.places_binary(bin, l, r, p, line));
                }
                let (l, r) = (Box::new(l), Box::new(r));
                match op {
                    BinaryOp::And => K::And(l, r),
                    BinaryOp::Or => K::Or(l, r),
                    _ => K::Binary(
                        binary_op(*op).ok_or_else(|| {
                            self.unsupported(format!("`{}`", op.as_str()), e.span)
                        })?,
                        l,
                        r,
                    ),
                }
            }
            ExprKind::Compare(first, links) => return self.chain(first, links, e.span),
            ExprKind::Is(x, _) => {
                let x = self.expr(x)?;
                return self.is_test(x, e.span);
            }
            ExprKind::AnonRecord(fs) => self.anon_record(e, fs, ty)?,
            ExprKind::Call { callee, args, .. } => {
                let made = self.call(e, callee, args, ty)?;
                return Ok(self.places_call(e, callee, made));
            }
            ExprKind::Field {
                base,
                name,
                optional,
            } => return self.field(base, name, *optional, ty, line),
            ExprKind::TupleField { base, index } => {
                let base = self.expr(base)?;
                let index = ir::Expr {
                    kind: K::Int(*index as i128),
                    ty: Type::I64,
                    line,
                };
                K::Index(Box::new(base), Box::new(index))
            }
            ExprKind::Index { base, index } if self.is_ptr(base) => {
                return self.ptr_load(base, Some(index), line);
            }
            ExprKind::Index { base, index } => {
                // `x[#k]` and `x[a:b:step]` (spec 2.19).
                if let Some(e) = self.index_form(e, (base, index), ty, line) {
                    return e;
                }
                let base = self.expr(base)?;
                match self.shapes.shape(base.ty).cloned() {
                    Some(Shape::List(_)) => {
                        K::Index(Box::new(base), Box::new(self.list_key(index)?))
                    }
                    // A text's characters (spec 2.19).
                    Some(Shape::Str) => K::Rt(RtOp::StrAt, vec![base, self.expr(index)?]),
                    Some(Shape::Bytes) => K::Rt(RtOp::BytesAt, vec![base, self.expr(index)?]),
                    // `map[key]` is an optional (spec 2.2), or the value
                    // a changing method works on (`lower_optional.rs`).
                    Some(Shape::Map(k, _)) => {
                        let key = self.expr(index)?;
                        let get = K::Rt(RtOp::MapGet, vec![base, self.coerce(key, k)?]);
                        return Ok(self.dict_entry(ir::Expr {
                            kind: get,
                            ty,
                            line,
                        }));
                    }
                    // `j["key"]` and `j[i]` on a `Json` (spec 2.12).
                    Some(Shape::Union { .. }) => self.json_index(base, index, e.span)?,
                    _ => return Err(self.unsupported("indexing this", e.span)),
                }
            }
            ExprKind::With { base, fields } => {
                if let [(n, changes)] = &fields[..]
                    && n.name.is_empty()
                {
                    return self.with_changes(base, changes, line, e.span);
                }
                let mut value = self.expr(base)?;
                // A distinct type's `value` is itself (spec 2.21).
                if self.distinct_expr(base) {
                    for (_, v) in fields {
                        let v = self.expr(v)?;
                        value = self.coerce(v, ty)?;
                    }
                    return Ok(value);
                }
                value = self.kept_base(value);
                for (name, v) in fields {
                    let (index, field_ty) = self.field_index(value.ty, &name.name, name.span)?;
                    let v = self.expr(v)?;
                    let v = self.coerce(v, field_ty)?;
                    value = ir::Expr {
                        kind: K::SetField(Box::new(value), index, Box::new(v)),
                        ty,
                        line,
                    };
                    value = self.mark_given(value, index, line);
                }
                self.note_type_at(e.span);
                let value = self.base_first(value);
                return self.with_invariants(value);
            }
            ExprKind::List(items) => {
                let Some(Shape::List(item_ty)) = self.shapes.shape(ty).cloned() else {
                    return Err(self.unsupported("this list", e.span));
                };
                let mut values = Vec::new();
                for x in items {
                    let v = self.expr(x)?;
                    values.push(self.coerce(v, item_ty)?);
                }
                K::List(values)
            }
            ExprKind::ListOf(items) => self.list_of(items, ty, e.span)?,
            ExprKind::Map(entries) => {
                let Some(Shape::Map(k, v)) = self.shapes.shape(ty).cloned() else {
                    return Err(self.unsupported("this map", e.span));
                };
                let mut pairs = Vec::new();
                for (key, value) in entries {
                    let (key, value) = (self.expr(key)?, self.expr(value)?);
                    pairs.push((self.coerce(key, k)?, self.coerce(value, v)?));
                }
                K::Map(pairs)
            }
            // `()` where a `partial` type is wanted: no field given (2.24).
            ExprKind::Tuple(items) if items.is_empty() && self.given_index(ty).is_some() => {
                self.anon_record(e, &[], ty)?
            }
            ExprKind::Tuple(items) => {
                // Each part made its part's type, as a list's items are:
                // `(5, "five")` where `(Int?, String)` is wanted (2.7).
                let parts = match self.shapes.shape(ty).cloned() {
                    Some(Shape::Tuple(ts)) if ts.len() == items.len() => ts,
                    _ => Vec::new(),
                };
                let mut values = Vec::new();
                for (i, x) in items.iter().enumerate() {
                    let v = self.expr(x)?;
                    values.push(match parts.get(i) {
                        Some(t) => self.coerce(v, *t)?,
                        None => v,
                    });
                }
                K::Tuple(values)
            }
            ExprKind::If { .. }
            | ExprKind::IfLet { .. }
            | ExprKind::Match { .. }
            | ExprKind::Select(_)
            | ExprKind::Block(_)
            | ExprKind::Arena(_)
            | ExprKind::Unsafe(_) => {
                return self.branching(e, true);
            }
            ExprKind::Scoped { call, body } => return self.scoped(call, body, ty, line),
            ExprKind::Provide { value, body, .. } => return self.provide(e, value, body, ty, line),
            ExprKind::On { place, value } => return self.placed(place, value, ty, line),
            _ => {
                return Err(
                    self.unsupported(format!("`{}`", first_word(self.text(e.span))), e.span)
                );
            }
        };
        Ok(ir::Expr { kind, ty, line })
    }

    /// A string literal, or interpolation: the printed form of each part.
    pub(crate) fn string(&mut self, parts: &'a [StrPart]) -> Lowered<K> {
        match parts {
            [] => return Ok(K::Str(String::new())),
            [StrPart::Text(t)] => return Ok(K::Str(t.clone())),
            _ => {}
        }
        let str_ty = self.str_type();
        let mut values = Vec::new();
        for p in parts {
            values.push(match p {
                StrPart::Text(t) => ir::Expr {
                    kind: K::Str(t.clone()),
                    ty: str_ty,
                    line: 0,
                },
                StrPart::Expr(x) => self.shown_expr(x)?,
            });
        }
        Ok(K::Format(values))
    }
}

/// A block holding `e` as its value, or as its only statement.
pub(crate) fn wrap(e: ir::Expr, as_value: bool) -> Block {
    if as_value {
        Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        }
    } else {
        Block {
            stmts: vec![Stmt::Expr(e)],
            value: None,
        }
    }
}

pub(crate) fn binary_op(op: BinaryOp) -> Option<BinOp> {
    Some(match op {
        BinaryOp::Add => BinOp::Add,
        BinaryOp::Sub => BinOp::Sub,
        BinaryOp::Mul => BinOp::Mul,
        BinaryOp::Div => BinOp::Div,
        BinaryOp::Rem => BinOp::Rem,
        BinaryOp::Eq => BinOp::Eq,
        BinaryOp::NotEq => BinOp::Ne,
        BinaryOp::Lt => BinOp::Lt,
        BinaryOp::Le => BinOp::Le,
        BinaryOp::Gt => BinOp::Gt,
        BinaryOp::Ge => BinOp::Ge,
        BinaryOp::BitAnd => BinOp::BitAnd,
        BinaryOp::BitOr => BinOp::BitOr,
        BinaryOp::BitXor => BinOp::BitXor,
        BinaryOp::Shl => BinOp::Shl,
        BinaryOp::Shr => BinOp::Shr,
        _ => return None,
    })
}

pub(crate) fn first_word(text: &str) -> &str {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .find(|w| !w.is_empty())
        .unwrap_or(text)
}

#[cfg(test)]
mod tests;
