// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whether a value may be or hold a `Drop` value (spec 6.1), in the copy
//! of a generic function being made: the checker's answer
//! (`kavach_checker::DropHolders`), which `kavach run` asks too.

use crate::lower::Lowerer;
use kavach_checker::Ty;
use kavach_kir::{Shape, Type};

impl Lowerer<'_> {
    /// Whether a value of type `t` may be or hold a `Drop` value.
    pub(crate) fn may_hold_drop(&self, t: &Ty) -> bool {
        let given = |t: &Type| self.kept_may_hold_drop(*t);
        (self.c.drop_holders).may_hold(t, &|d| self.subst.get(&d).is_none_or(given))
    }

    /// The same for a value kept as `t`, a type parameter's here.
    pub(crate) fn kept_may_hold_drop(&self, t: Type) -> bool {
        let Type::Ref(id) = t else { return false };
        let any = |ts: &[Type]| ts.iter().any(|t| self.kept_may_hold_drop(*t));
        match &self.shapes.list[id as usize] {
            Shape::Str | Shape::Bytes | Shape::Decimal | Shape::BigInt | Shape::Regex => false,
            Shape::List(x) | Shape::Set(x) | Shape::Optional(x) => self.kept_may_hold_drop(*x),
            Shape::Map(k, v) => any(&[*k, *v]),
            Shape::Tuple(ts) => any(ts),
            Shape::Func(..) => self.c.drop_holders.functions,
            Shape::Record { .. } | Shape::Union { .. } => {
                let def = self.shapes.def_of(t);
                def.is_none_or(|d| self.c.drop_holders.holds(d))
                    || self.shapes.args_of(t).is_none_or(any)
            }
            _ => true,
        }
    }
}
