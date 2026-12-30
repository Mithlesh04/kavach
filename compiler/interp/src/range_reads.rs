// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a range answers from its ends, with no list made (spec 2.2), as
//! compiled code does (`compiler/lower/src/lower_range_reads.rs`).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_checker::Prim;

impl<'a> Interp<'a> {
    /// Method `name` of the range `a..b` of `k`s, or `None` for one that
    /// reads the list of its numbers.
    pub(crate) fn range_read(
        &self,
        (a, b, k): (i128, i128, Prim),
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Option<Eval<'a>> {
        let number = |n| if a < b { Value::Int(n, k) } else { Value::None };
        Some(Ok(match (name, args) {
            ("contains", [Value::Int(x, _)]) => Value::Bool(a <= *x && *x < b),
            ("index_of", [Value::Int(x, _)]) if a <= *x && *x < b => {
                if x - a > i64::MAX.into() {
                    let message = "overflow: a place in a range past what an `Int` counts";
                    return Some(Err(self.panic(message, span)));
                }
                Value::Int(x - a, Prim::Int)
            }
            ("index_of", [Value::Int(..)]) => Value::None,
            ("get", [Value::Int(i, _)]) if *i >= 0 && *i < b - a => Value::Int(a + i, k),
            ("get", [Value::Int(..)]) => Value::None,
            ("is_empty", []) => Value::Bool(a >= b),
            ("first" | "min", []) => number(a),
            ("last" | "max", []) => number(b - 1),
            ("len", []) => {
                let n = (b - a).max(0);
                if n > i64::MAX.into() {
                    let message = "overflow: a range of more numbers than an `Int` counts";
                    return Some(Err(self.panic(message, span)));
                }
                Value::Int(n, Prim::Int)
            }
            _ => return None,
        }))
    }
}
