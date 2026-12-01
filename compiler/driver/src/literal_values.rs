// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The values tagged literals' checkers gave while the program was
//! compiled (spec 10.15, decision 0163), kept for the interpreter and
//! native code, which make each literal's value from them.

use kavach_checker::Prim;
use kavach_resolver::DefId;

/// A value made only of what a constant can hold: numbers, `Bool`,
/// `Char`, text, lists, and records and union variants of these.
#[derive(Clone, Debug, PartialEq)]
pub enum Constant {
    Int(i128, Prim),
    Float(f64),
    Float32(f32),
    Bool(bool),
    Char(char),
    Str(String),
    List(Vec<Constant>),
    /// A record of type `def`, or its variant `variant` when `def` is a
    /// union; every field, in the order the type declares them.
    Record {
        def: DefId,
        variant: Option<String>,
        fields: Vec<Constant>,
    },
}
