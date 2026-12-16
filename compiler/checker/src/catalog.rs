// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods and standard library functions from the catalog
//! (decision 0168, `kavach_kir::catalog`): a signature written once, in
//! the op lists, made into types for one receiver.

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_kir::catalog::{self, Builtin, Tpl};

/// A function's parameters (name, type, whether it has a default) and
/// result.
type Signature = (Vec<(String, Ty, bool)>, Ty);

/// The catalog's name for a receiver of type `recv` (`String`, `List`,
/// `TextBuilder`…), if it can have built-in methods there.
fn head(recv: &Ty) -> Option<&'static str> {
    Some(match recv {
        Ty::Prim(p) => p.name(),
        Ty::List(_) => "List",
        Ty::Map(..) => "Map",
        Ty::Set(_) => "Set",
        Ty::Optional(_) => "Optional",
        Ty::Builtin(n, _) => *n,
        _ => return None,
    })
}

/// Whether built-in method `name` changes a receiver of type `recv` in
/// place, so the receiver must be a `let` (spec 2.2): the catalog's
/// methods marked `inout`. The interpreter and lowering ask it too.
/// `recv` is the receiver's type with its variables resolved; a method a
/// program adds (2.5) is never one, whatever its name.
pub fn changes_in_place(recv: &Ty, name: &str) -> bool {
    head(recv).is_some_and(|h| catalog::changes(h, name))
}

/// Whether built-in method `name` of a receiver of type `recv` changes
/// it and gives back what it took out: a list's `pop` and `remove`s.
pub fn takes_out(recv: &Ty, name: &str) -> bool {
    head(recv).is_some_and(|h| catalog::takes_out(h, name))
}

/// Whether built-in method `name` of a receiver of type `recv` waits,
/// or reaches the network, so the function given to `update` can't call
/// it (spec 6.2): the catalog's methods marked `wait`.
pub fn waits(recv: &Ty, name: &str) -> bool {
    head(recv).is_some_and(|h| catalog::waits(h, name))
}

/// Whether built-in method `name` of `recv` gives back the receiver's
/// items: its result holds one of the receiver's type arguments, as
/// `[T].first() -> T?` and `{K: V}.values() -> [V]` do, and
/// `[T].map(fn(T) -> U) -> [U]` doesn't (spec 2.20). `None` when the
/// catalog has no such method.
pub(crate) fn gives_items(recv: &Ty, name: &str) -> Option<bool> {
    catalog::builtin(head(recv)?, name).map(|b| holds_arg(&b.ret))
}

/// For each parameter of built-in method `name` of `recv` that is a
/// function, which of that function's parameters hold the receiver's
/// items: `[T].map(fn(T) -> U)` gives `[[true]]` (spec 2.20). A
/// parameter that is no function gives an empty list.
pub(crate) fn items_given_to_fns(recv: &Ty, name: &str) -> Vec<Vec<bool>> {
    let Some(b) = head(recv).and_then(|h| catalog::builtin(h, name)) else {
        return Vec::new();
    };
    (b.params.iter())
        .map(|p| match p {
            Tpl::Fn(ps, _) => ps.iter().map(holds_arg).collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// Whether `t` holds one of the receiver's type arguments.
fn holds_arg(t: &Tpl) -> bool {
    match t {
        Tpl::Arg(_) => true,
        Tpl::Named(_, ts) | Tpl::Tuple(ts) => ts.iter().any(holds_arg),
        Tpl::List(t) | Tpl::Optional(t) => holds_arg(t),
        Tpl::Map(a, b) | Tpl::Fails(a, b) => holds_arg(a) || holds_arg(b),
        Tpl::Fn(..) | Tpl::Fresh(_) | Tpl::Unit => false,
    }
}

/// The built-in `recv.name(…)` calls, if it is a wait `.timeout(d)` gives
/// a time limit of its own (spec 9.6, 14.10): one the catalog marks
/// `wait(Op)`, as `task.wait()`, `receive.take()`, `send.put(v)`, the
/// sockets' waits, and `net.connect(…)` and its kin (called on the
/// module, which has no type). A `.timeout` on any other call runs it as
/// a task with a time limit. `recv` is the type of the value before the
/// dot, when it is known. The interpreter and lowering ask it too.
pub fn timed_wait(recv: Option<&Ty>, name: &str) -> Option<&'static Builtin> {
    let found = match recv {
        Some(Ty::Adt(..) | Ty::Param(_)) => return None,
        // No type known: by name alone.
        None | Some(Ty::Var(_) | Ty::Error) => return catalog::timed_by_name(name),
        Some(t) => head(t).and_then(|h| catalog::builtin(h, name)),
    };
    match found {
        Some(b) => b.timed.is_some().then_some(b),
        // A module's function: the module has no type.
        None => (catalog::BUILTINS.iter())
            .find(|b| b.timed.is_some() && b.name == name && is_function(b)),
    }
}

/// Whether `b` is a module's function (`net.connect`), not a method.
pub fn is_function(b: &Builtin) -> bool {
    b.recv.starts_with(char::is_lowercase)
}

impl Checker<'_> {
    /// Built-in `name` of `recv` from the catalog, with a new type for
    /// each letter of its signature the receiver doesn't settle.
    pub(crate) fn catalog_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let b = catalog::builtin(head(recv)?, name)?;
        let args = match recv {
            Ty::List(t) | Ty::Set(t) | Ty::Optional(t) => vec![(**t).clone()],
            Ty::Map(k, v) => vec![(**k).clone(), (**v).clone()],
            Ty::Builtin(_, args) => args.clone(),
            _ => Vec::new(),
        };
        let fresh: Vec<Ty> = self.fresh_types(b.fresh);
        let ty = |t: &Tpl| self.tpl(t, &args, &fresh);
        Some(MethodSig {
            params: b.params.iter().map(ty).collect(),
            ret: ty(&b.ret),
            named: b.named.iter().map(|(n, t, _)| (*n, ty(t))).collect(),
        })
    }

    /// Function `name` of standard library module `module` from the
    /// catalog: each parameter's name, type and whether it has a default,
    /// and the result.
    pub(crate) fn catalog_function(&mut self, module: &str, name: &str) -> Option<Signature> {
        let b = catalog::builtin(module, name)?;
        let fresh: Vec<Ty> = self.fresh_types(b.fresh);
        let ty = |t: &Tpl| self.tpl(t, &[], &fresh);
        let params = (b.named.iter())
            .map(|(n, t, default)| (n.to_string(), ty(t), *default))
            .collect();
        let ret = ty(&b.ret);
        // `math.sqrt(4)`: its `F` can only be a float (spec 2.1, 14.5).
        self.sizes.takes_floats = b.fresh.contains('F');
        Some((params, ret))
    }

    /// The functions of standard library module `module` (`math`) in the
    /// catalog, for `m.members()` (spec 14.32): each one's name, its
    /// parameters' names and types, and its result. A type the call
    /// settles is its letter, as the catalog writes it (`F`). The hooks
    /// only the standard library may call (`fs.stat`) aren't listed.
    pub(crate) fn catalog_functions(&self, module: &str) -> Vec<(&'static str, Signature)> {
        (catalog::BUILTINS.iter())
            .filter(|b| b.recv == module && !b.std_only)
            .map(|b| {
                let fresh: Vec<Ty> = (0..b.fresh.len())
                    .map(|i| Ty::Builtin(&b.fresh[i..=i], Vec::new()))
                    .collect();
                let ty = |t: &Tpl| self.tpl(t, &[], &fresh);
                let params = (b.named.iter())
                    .map(|(n, t, default)| (n.to_string(), ty(t), *default))
                    .collect();
                (b.name, (params, ty(&b.ret)))
            })
            .collect()
    }

    /// A new type for each letter: `F`, a float's, is a float literal's
    /// (`Float` or `Float32`, `Float` when nothing settles it, spec 14.5).
    fn fresh_types(&mut self, letters: &str) -> Vec<Ty> {
        (letters.chars())
            .map(|c| match c {
                'F' => self.inf.fresh(VarKind::FloatLiteral),
                _ => self.fresh(),
            })
            .collect()
    }

    /// `t` with the receiver's type arguments `args` and the call's new
    /// types `fresh` put in.
    fn tpl(&self, t: &Tpl, args: &[Ty], fresh: &[Ty]) -> Ty {
        let b = |t: &Tpl| Box::new(self.tpl(t, args, fresh));
        let all = |ts: &[Tpl]| ts.iter().map(|t| self.tpl(t, args, fresh)).collect();
        match t {
            Tpl::Named(n, ts) => {
                let mut ts: Vec<Ty> = all(ts);
                if let Some(p) = Prim::from_name(n) {
                    return Ty::Prim(p);
                }
                // `cli.exit` never gives back.
                if *n == "Never" {
                    return Ty::Never;
                }
                if *n == "Set" {
                    return Ty::Set(Box::new(ts.pop().unwrap_or(Ty::Error)));
                }
                if crate::ty::builtin_name(n) == *n {
                    return Ty::Builtin(n, ts);
                }
                // A type of a standard library module written in Kavach.
                match self.res.std_type(n) {
                    Some(def) => Ty::Adt(def, ts),
                    None => Ty::Error,
                }
            }
            Tpl::Arg(i) => args.get(*i).cloned().unwrap_or(Ty::Error),
            Tpl::Fresh(i) => fresh[*i].clone(),
            Tpl::List(t) => Ty::List(b(t)),
            Tpl::Map(k, v) => Ty::Map(b(k), b(v)),
            Tpl::Optional(t) => Ty::Optional(b(t)),
            Tpl::Tuple(ts) => Ty::Tuple(all(ts)),
            Tpl::Fn(ps, r) => Ty::Fn(all(ps), b(r), None),
            Tpl::Fails(t, e) => Ty::Result(b(t), b(e)),
            Tpl::Unit => Ty::Unit,
        }
    }
}

/// The parameters of a connection's or a UDP socket's method `name`
/// (spec 14.10); empty for one with none, and for `start_tls` and
/// `accept_tls`, whose settings have defaults.
pub fn net_params(name: &str) -> &'static [&'static str] {
    match name {
        "write" => &["data"],
        "open_stream" => &["two_way"],
        "read_stream" => &["stream"],
        "write_stream" => &["stream", "data", "done"],
        "set_no_delay" => &["on"],
        "send" => &["data", "to"],
        "send_all" => &["datagrams"],
        "join_multicast" | "leave_multicast" => &["group"],
        _ => &[],
    }
}
