// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where random numbers come from (spec 14.15): `random_bits` for
//! `std.random`, and `random_ints` for `tensor.random_int` (14.33).

use crate::calls::Args;
use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_net::random;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// 64 random bits: a `random.seeded` block's first, then the `Random`
    /// fake's under `kavach test` (11.5), else the system's, recorded or
    /// replayed (spec 10.18).
    pub(crate) fn random_bits(&mut self, span: Span) -> Result<u64, Flow<'a>> {
        if let Some(bits) = self.drawn_bits() {
            return Ok(bits);
        }
        let live = || i128::from(system_bits() as i64);
        Ok(self.recorded_int("random.bits()", live, span)? as i64 as u64)
    }

    /// The bits of a `random.seeded` block or of the `Random` fake, which
    /// the outside world doesn't give.
    fn drawn_bits(&mut self) -> Option<u64> {
        let seeded = kavach_runtime_core::fs_scope::seeded_bits(&self.fs_scopes);
        match (seeded, &mut self.random) {
            (Some(bits), _) => Some(bits),
            (None, Some(fake)) => Some(fake.next()),
            (None, None) => None,
        }
    }

    /// `random_ints(n, from, until)`: `n` whole numbers, each drawn as
    /// `random.int(from, until)` draws it, from the same bits.
    pub(crate) fn random_ints(&mut self, args: &Args<'a>, span: Span) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some((_, Value::Int(v, _))) => *v as i64,
            _ => 0,
        };
        let (n, from, until) = (int(0).max(0) as usize, int(1), int(2));
        let seeded = self
            .fs_scopes
            .iter()
            .any(|s| matches!(s, kavach_runtime_core::fs_scope::Scope::Seeded(_)));
        let drawn = if seeded || self.random.is_some() {
            random::ints(n, from, until, || self.drawn_bits().unwrap_or_default())
        } else if crate::recorded::on() {
            // One answer for them all (spec 10.18).
            let call = format!("random_ints({n}, {from}, {until})");
            let live = || random::ints(n, from, until, many_system_bits());
            self.recorded_ints(&call, live, span)?
        } else {
            random::ints(n, from, until, many_system_bits())
        };
        let items = drawn
            .into_iter()
            .map(|v| Value::Int(i128::from(v), Prim::Int))
            .collect();
        Ok(Value::List(Rc::new(items)))
    }
}

/// The system generator's bits. A build without it (decision 0170)
/// refused the call already (`Interp::refuse_random`).
#[cfg(feature = "crypto")]
fn system_bits() -> u64 {
    random::bits()
}

#[cfg(feature = "crypto")]
fn many_system_bits() -> impl FnMut() -> u64 {
    random::many_bits()
}

#[cfg(not(feature = "crypto"))]
fn system_bits() -> u64 {
    unreachable!("`std.random` is refused in a build with no generator")
}

#[cfg(not(feature = "crypto"))]
fn many_system_bits() -> impl FnMut() -> u64 {
    system_bits
}
