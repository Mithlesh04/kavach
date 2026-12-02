// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The built-in catalog (decision 0168): the built-in methods and
//! standard library functions, each with its receiver or module, its
//! signature and the op that carries it out, written
//! once in the op lists (`rt_op/ops/*.ops`) and made into a table by
//! `build.rs`. The checker types calls from it; lowering and the
//! interpreter find a call's op in it.

use crate::RtOp;

/// A type in a built-in's signature, made into the checker's type for a
/// receiver (`kavach_checker`'s `catalog.rs`).
#[derive(Debug)]
pub enum Tpl {
    /// `Int`, `Bytes`, `Shared<T>`: a type by its name, with arguments.
    Named(&'static str, &'static [Tpl]),
    /// `T`, `K`, `V`: the receiver's type arguments, by place.
    Arg(usize),
    /// `U`: a type the call settles, one for each letter, new each call.
    Fresh(usize),
    List(&'static Tpl),
    Map(&'static Tpl, &'static Tpl),
    Optional(&'static Tpl),
    Tuple(&'static [Tpl]),
    Fn(&'static [Tpl], &'static Tpl),
    /// `X ! E`: a value that can fail with `E`.
    Fails(&'static Tpl, &'static Tpl),
    /// No `->`: nothing.
    Unit,
}

/// One built-in method, `recv.name(params, named…) -> ret`, or one
/// function of a standard library module, `fs.read_text(path) -> ret`.
#[derive(Debug)]
pub struct Builtin {
    /// The receiver's type by name (`String`, `List`, `Map`, `Optional`,
    /// `Shared`…), or the module's name (`fs`).
    pub recv: &'static str,
    pub name: &'static str,
    /// A method's parameters given by place.
    pub params: &'static [Tpl],
    /// The parameters with names, and whether each has a default: all of
    /// a function's, and a method's given by name (each with a default).
    pub named: &'static [(&'static str, Tpl, bool)],
    pub ret: Tpl,
    /// The letters of the signature's `Fresh` types, in order: `F` is a
    /// float's type, `Float` or `Float32`; any other, any type.
    pub fresh: &'static str,
    /// The op that carries it out; `None` for one lowered by hand.
    pub op: Option<RtOp>,
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The op that carries out built-in `name` of a receiver whose type is
/// named `recv`, or function `name` of module `recv`.
pub fn op(recv: &str, name: &str) -> Option<RtOp> {
    builtin(recv, name)?.op
}
