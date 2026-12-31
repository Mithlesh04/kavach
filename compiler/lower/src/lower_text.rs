// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods the catalog gives an op (decision 0168,
//! `kavach_kir::catalog`): one op each, with the few operands the
//! catalog doesn't spell out. `pad_left` and `pad_right` fill with a
//! space when `fill:` isn't given; a `Char`'s kind check passes which
//! check; `s.contains(c)` with a `Char` passes its text, as the other
//! text methods that take a `Char` do; a set's `add`
//! passes nothing as the value; a list's `push` and a channel's `put`
//! and `try_put` give their item the shape the list or channel holds; a
//! float's `near` passes `Float`s and which tolerance; a `Decimal`'s
//! `round_even` says so.

use crate::lower::{Lowered, Lowerer};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};
use kavach_runtime_core::text_methods::CHAR_CHECKS;

impl Lowerer<'_> {
    /// The op the catalog has for built-in `name` of a receiver of type
    /// `recv`, if it has one.
    pub(crate) fn catalog_op(&self, recv: Type, name: &str) -> Option<RtOp> {
        let recv = match (self.shapes.shape(recv), recv) {
            (Some(Shape::Str), _) => "String",
            (None, Type::Char) => "Char",
            (None, Type::F64) => "Float",
            (None, Type::F32) => "Float32",
            (Some(Shape::Decimal), _) => "Decimal",
            (Some(Shape::Bytes), _) => "Bytes",
            (Some(Shape::Map(..)), _) => "Map",
            (Some(Shape::Set(_)), _) => "Set",
            // A ring is a list with a limit (spec 2.2).
            (Some(Shape::List(_)), _) => {
                return kavach_kir::catalog::op("List", name)
                    .or_else(|| kavach_kir::catalog::op("Ring", name));
            }
            // A `Weak` has the shape of its `Shared` (spec 6.2).
            (Some(Shape::Shared(_)), _) => {
                return kavach_kir::catalog::op("Shared", name)
                    .or_else(|| kavach_kir::catalog::op("Weak", name));
            }
            (Some(Shape::Task(_)), _) => "Task",
            // A `Tasks` has a socket's shape: only its `spawn` is the
            // catalog's (spec 9.2).
            (Some(Shape::Socket), _) => "Tasks",
            // Both ends of a channel have its shape (spec 9.4).
            (Some(Shape::Channel(_)), _) => {
                return kavach_kir::catalog::op("Sender", name)
                    .or_else(|| kavach_kir::catalog::op("Receiver", name));
            }
            _ => return None,
        };
        kavach_kir::catalog::op(recv, name)
    }

    /// `name(…)` carried out by `op`, with `values` the receiver then
    /// the arguments.
    pub(crate) fn catalog_call(
        &mut self,
        op: RtOp,
        name: &str,
        mut values: Vec<ir::Expr>,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        match op {
            RtOp::StrContains
            | RtOp::StrStartsWith
            | RtOp::StrEndsWith
            | RtOp::StrSplit
            | RtOp::StrIndexOf
            | RtOp::TextLastIndexOf
            | RtOp::TextCount
            | RtOp::TextRemovePrefix
            | RtOp::TextRemoveSuffix
                if values.len() == 2 && values[1].ty == Type::Char =>
            {
                let part = values.pop().expect("a part");
                let text = self.str_type();
                values.push(self.at(K::Format(vec![part]), text, line));
            }
            RtOp::TextPadLeft | RtOp::TextPadRight if values.len() == 2 => {
                values.push(self.at(K::Char(' '), Type::Char, line));
            }
            RtOp::TextCharIs => {
                let check = CHAR_CHECKS.iter().position(|n| *n == name).unwrap_or(0);
                values.push(self.at(K::Int(check as i128), Type::I64, line));
            }
            // A dict's key, or a set's item, as it holds it: `s.add(1)` of
            // a `Set<Int?>`.
            RtOp::MapGet | RtOp::MapContains | RtOp::MapRemove | RtOp::MapInsert => {
                if let Some(Shape::Map(k, _) | Shape::Set(k)) =
                    self.shapes.shape(values[0].ty).cloned()
                {
                    let key = values.pop().expect("a key");
                    values.push(self.coerce(key, k)?);
                }
                // A set is a dict whose values are nothing.
                if op == RtOp::MapInsert {
                    values.push(self.nothing(line));
                }
            }
            // Passed as `Float`s (a `Float32` widens exactly), with a third
            // operand saying which tolerance (spec 14.2).
            RtOp::FloatNear => {
                let narrow = values[0].ty == Type::F32;
                values = (values.into_iter())
                    .map(|v| self.at(K::Convert(Box::new(v), false), Type::F64, line))
                    .collect();
                values.push(self.at(K::Int(i128::from(narrow)), Type::I64, line));
            }
            RtOp::DecRound => {
                let even = name == "round_even";
                values.push(self.at(K::Int(i128::from(even)), Type::I64, line));
            }
            // An item as the list, or the channel, holds it.
            RtOp::ListPush
            | RtOp::ListInsert
            | RtOp::ListContains
            | RtOp::ListIndexOf
            | RtOp::ChanPut
            | RtOp::ChanTryPut => {
                if let Some(Shape::List(item) | Shape::Channel(item)) =
                    self.shapes.shape(values[0].ty).cloned()
                {
                    let v = values.pop().expect("an item");
                    values.push(self.coerce(v, item)?);
                }
            }
            _ => {}
        }
        // A method that changes its receiver gives back the changed value,
        // which the caller stores (`lower_stmt.rs`).
        let ty = if op.changes_receiver() {
            values[0].ty
        } else {
            ty
        };
        Ok(self.at(K::Rt(op, values), ty, line))
    }
}
