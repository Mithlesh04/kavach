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
    /// Whether it changes its receiver in place (`inout` before its line),
    /// so the receiver must be a variable (spec 2.2).
    pub changes: bool,
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The op that carries out built-in `name` of a receiver whose type is
/// named `recv`, or function `name` of module `recv`.
pub fn op(recv: &str, name: &str) -> Option<RtOp> {
    builtin(recv, name)?.op
}

/// Whether built-in method `name` of a receiver whose type is named
/// `recv` changes the receiver in place. A method a program adds (spec
/// 2.5) is never one, whatever its name.
pub fn changes(recv: &str, name: &str) -> bool {
    builtin(recv, name).is_some_and(|b| b.changes)
}

/// Whether method `name` changes its receiver in place for some receiver
/// type: for code that sees a call before its types are known, as
/// lowering's scan of a lambda's body.
pub fn changes_some_receiver(name: &str) -> bool {
    BUILTINS.iter().any(|b| b.changes && b.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The methods that change their receiver, and no others: a line
    /// marked `inout` by mistake, or a mark lost, fails here.
    #[test]
    fn the_methods_that_change_their_receiver() {
        let mut found: Vec<(&str, &str)> = (BUILTINS.iter())
            .filter(|b| b.changes)
            .map(|b| (b.recv, b.name))
            .collect();
        found.sort_unstable();
        let mut want = vec![
            ("Bytes", "write"),
            ("List", "pop"),
            ("List", "push"),
            ("List", "swap"),
            ("Map", "remove"),
            ("Ring", "push"),
            ("Set", "add"),
            ("Set", "remove"),
            ("TextBuilder", "clear"),
            ("TextBuilder", "insert"),
            ("TextBuilder", "push"),
            ("TextBuilder", "push_char"),
            ("TextBuilder", "remove"),
            ("TextBuilder", "replace"),
        ];
        want.sort_unstable();
        assert_eq!(found, want);
        for (recv, name) in want {
            assert!(changes(recv, name) && changes_some_receiver(name));
            // Only `pop` gives a value back: the item it took.
            let b = builtin(recv, name).expect("in the catalog");
            assert_eq!(matches!(b.ret, Tpl::Unit), name != "pop", "{recv}.{name}");
        }
        assert!(!changes("String", "replace") && !changes("List", "len"));
        assert!(!changes_some_receiver("len") && !changes_some_receiver("upper"));
    }

    /// The methods of tasks and channels (spec 9.1, 9.4, 9.6) are the
    /// catalog's, each with its op: the checker, lowering and the
    /// interpreter have no other list of them.
    #[test]
    fn tasks_and_channels_are_in_the_catalog() {
        let want = [
            ("Task", "wait", RtOp::TaskWait),
            ("Task", "cancel", RtOp::TaskCancel),
            ("Sender", "put", RtOp::ChanPut),
            ("Sender", "try_put", RtOp::ChanTryPut),
            ("Sender", "close", RtOp::ChanClose),
            ("Receiver", "take", RtOp::ChanTake),
        ];
        for (recv, name, o) in want {
            assert_eq!(op(recv, name), Some(o), "{recv}.{name}");
        }
        let family = |r: &str| BUILTINS.iter().filter(|b| b.recv == r).count();
        assert_eq!(
            family("Task") + family("Sender") + family("Receiver"),
            want.len()
        );
        // `wait` can fail with the task's error.
        let wait = builtin("Task", "wait").expect("in the catalog");
        assert!(matches!(
            wait.ret,
            Tpl::Fails(Tpl::Arg(0), Tpl::Named("Error", []))
        ));
    }
}
