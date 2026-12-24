// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Operators on variables and literals worked out where the values are,
//! with no copies made: `i * 4`, `x + 0.5`, `a <= 0.0`. Reading either
//! changes nothing, so reading them in place gives what reading them in
//! turn gives.

use super::exprs::quick;
use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{BinaryOp, Expr, ExprKind};
use kavach_resolver::DefId;

/// An operand read in place: a variable, or a literal's value.
pub(super) enum Operand<'a> {
    Local(DefId),
    Literal(Value<'a>),
}

/// Both operands of an operator, when both are read in place.
pub(super) type Operands<'a> = Option<(Operand<'a>, Operand<'a>)>;

impl<'a> Interp<'a> {
    /// The operands `l` and `r`, if both are read in place.
    pub(super) fn operands(&self, l: &'a Expr, r: &'a Expr) -> Operands<'a> {
        Some((self.operand(l)?, self.operand(r)?))
    }

    fn operand(&self, e: &'a Expr) -> Option<Operand<'a>> {
        if self.tables.noted(e.span) {
            return None;
        }
        match &e.kind {
            ExprKind::Name(id) => self.local_def(id).map(Operand::Local),
            _ => self.literal(e).map(Operand::Literal),
        }
    }
}

/// `a op b` worked out in place, when `quick` gives it: two `Float`s or
/// two integers, nothing to report. `None` sends it the usual way.
#[inline(always)]
pub(super) fn in_place<'a>(i: &Interp<'a>, op: BinaryOp, ops: &Operands<'a>) -> Option<Value<'a>> {
    let (a, b) = ops.as_ref()?;
    let vars = &i.frames.last()?.vars;
    quick(op, read(vars, a)?, read(vars, b)?)
}

fn read<'v, 'a>(vars: &'v crate::vars::Vars<'a>, o: &'v Operand<'a>) -> Option<&'v Value<'a>> {
    match o {
        Operand::Local(def) => vars.get(def),
        Operand::Literal(v) => Some(v),
    }
}
