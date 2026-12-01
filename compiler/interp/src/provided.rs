// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Provided values (spec 3.12): `provide Theme = value { … }` puts the
//! value on the task's stack while its block runs, however the block
//! ends; `Theme.current()` reads the innermost one of its type.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Block, Expr};

impl<'a> Interp<'a> {
    /// `provide Name = value { body }`.
    pub(crate) fn provide(&mut self, e: &'a Expr, value: &'a Expr, body: &'a Block) -> Eval<'a> {
        let key = (self.c.provided)
            .get(&(e.span.start, e.span.end))
            .copied()
            .unwrap_or(-1);
        let value = self.eval(value)?;
        let depth = self.provided.len();
        self.provided.push((key, value));
        let result = self.block(body);
        self.provided.truncate(depth);
        result
    }

    /// `Name.current()`: the innermost value of type `key`, or `none`.
    pub(crate) fn provided_value(&self, key: i64) -> Value<'a> {
        (self.provided.iter().rev())
            .find(|(k, _)| *k == key)
            .map_or(Value::None, |(_, v)| v.clone())
    }
}
