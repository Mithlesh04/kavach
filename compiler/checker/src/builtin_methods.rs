// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods of built-in types (spec 14.2), and `x.timeout(d)` (spec 9.6).

use crate::builtins::MethodSig;
use crate::catalog::{is_function, timed_wait};
use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, Expr, ExprKind, Span};
use kavach_kir::RtOp;

impl Checker<'_> {
    /// Methods of built-in types, with fresh types for generic results.
    pub(crate) fn builtin_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        self.stream_method(recv, name)
            .or_else(|| self.catalog_method(recv, name))
            .or_else(|| self.core_method(recv, name))
            .or_else(|| self.more_methods(recv, name))
            .or_else(|| self.enum_method(recv, name))
            .or_else(|| self.view_method(recv, name))
    }

    /// `x.timeout(d)` (spec 9.6), where `x` is a wait the catalog gives a
    /// `.timeout` form (`task.wait()`, `receive.take()`, `send.put(v)`,
    /// the network's waits): `x`'s value, or an error when `d` passes
    /// first. Any other call runs as a task with a time limit
    /// (`timed_call`). `None` when `x` is no call, or its value has a
    /// `timeout` method of its own.
    pub(crate) fn timeout(&mut self, x: &Expr, args: &[Arg], span: Span) -> Option<Ty> {
        let ExprKind::Call { callee, .. } = &x.kind else {
            return None;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return self.timed_call(x, None, args, span);
        };
        if kavach_kir::catalog::timed_by_name(&name.name).is_none() {
            return self.timed_call(x, None, args, span);
        }
        // `net.connect(address).timeout(d)` (spec 14.10): the module.
        let module = match &base.kind {
            ExprKind::Name(id) => (self.res.uses.get(&id.span.start))
                .and_then(|d| self.std_modules.get(d))
                .cloned(),
            _ => None,
        };
        let inferred = self.infer(x, None);
        let ok = match inferred.clone() {
            Ty::Result(ok, _) => *ok,
            t => t,
        };
        // `infer` typed the receiver too.
        let recv = self
            .expr_types
            .iter()
            .rev()
            .find(|(sp, _)| *sp == base.span)
            .map(|(_, t)| t.clone())
            .unwrap_or(Ty::Error);
        let recv = self.inf.resolve(&recv);
        let found = timed_wait(Some(&recv), &name.name);
        // A module's function is checked by the module's name here:
        // `connect` on any other value runs as a task.
        let fits = match found {
            Some(b) if is_function(b) => module.as_deref() == Some(b.recv),
            found => found.is_some(),
        };
        let Some(b) = found.filter(|_| fits) else {
            return self.timed_call(x, Some(inferred), args, span);
        };
        self.timeout_arg(args, span);
        // A network wait fails with its own `NetError.TimedOut`.
        if b.timed == Some(RtOp::NetDeadline) {
            return Some(inferred);
        }
        Some(Ty::Result(Box::new(ok), Box::new(self.error_ty())))
    }

    /// Checks `.timeout`'s one argument, a `Duration`.
    pub(crate) fn timeout_arg(&mut self, args: &[Arg], span: Span) {
        match args {
            [a] if a.name.is_none() => {
                self.check_duration(&a.value);
            }
            _ => self.error(
                span,
                Code::Arguments,
                "`timeout` takes how long to wait: `.timeout(5.seconds)`",
            ),
        }
    }

    /// Checks `e` where a `Duration` goes: after `within` and `after`, and
    /// in `.timeout(…)` (spec 9.6, 9.10).
    pub(crate) fn check_duration(&mut self, e: &Expr) {
        let duration = self.builtin_ty("Duration");
        if duration != Ty::Error {
            self.check_expect(e, &duration);
            return;
        }
        // A program with no duration in it doesn't load `std.time`, so
        // whatever `e` is, it isn't one.
        let found = self.value(e, None);
        if self.inf.shallow(&found) != Ty::Error {
            let shown = self.show(&found);
            self.error(
                e.span,
                Code::TypeMismatch,
                format!("expected `Duration`, found `{shown}`: write a number's unit, as in `5.seconds` (spec 14.4)"),
            );
        }
    }

    fn core_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let int = Ty::Prim(Prim::Int);
        let string = Ty::Prim(Prim::String);
        let sig = |params: Vec<Ty>, ret: Ty| {
            Some(MethodSig {
                params,
                ret,
                named: Vec::new(),
            })
        };
        let opt = |t: Ty| Ty::Optional(Box::new(t));
        match recv {
            Ty::Prim(p) if p.is_int() => {
                let t = Ty::Prim(*p);
                match name {
                    // Wrapping has no meaning for a range (spec 2.1).
                    "wrapping_add" | "wrapping_sub" | "wrapping_mul"
                        if !matches!(p, Prim::Ranged(..)) =>
                    {
                        sig(vec![t.clone()], t)
                    }
                    "checked_add" | "checked_sub" | "checked_mul" | "checked_div" => {
                        sig(vec![t.clone()], opt(t))
                    }
                    "checked_pow" if crate::more_methods::sized_int(&t) => {
                        sig(vec![t.clone()], opt(t))
                    }
                    _ => None,
                }
            }
            // Raw memory (spec 6.4).
            Ty::Builtin("Ptr", args) => {
                let t = args.first().cloned().unwrap_or(Ty::Error);
                // A C function's address, called with its stated types
                // (spec 10.7).
                if let Ty::Fn(params, ret, _) = &t {
                    return match name {
                        "call" => sig(params.clone(), (**ret).clone()),
                        "address" => sig(vec![], int),
                        _ => None,
                    };
                }
                match name {
                    "read" => sig(vec![int], t),
                    "write" => sig(vec![int, t.clone()], Ty::Unit),
                    // Registers (spec 6.5): never merged, dropped or moved.
                    "read_volatile" => sig(vec![], t),
                    "write_volatile" => sig(vec![t], Ty::Unit),
                    "address" => sig(vec![], int),
                    // `n` bytes on, the same type (spec 6.4).
                    "offset" => sig(vec![int], Ty::Builtin("Ptr", vec![t])),
                    // UTF-8 text, or UTF-16 for Windows (spec 6.4, 10.7).
                    "text" if matches!(t, Ty::Prim(Prim::UInt8 | Prim::UInt16)) => {
                        sig(vec![], opt(string))
                    }
                    // The ANSI code page's text on Windows (spec 10.7).
                    "text_ansi" if t == Ty::Prim(Prim::UInt8) => sig(vec![], opt(string)),
                    // `n` bytes copied out (spec 6.4).
                    "bytes" if t == Ty::Prim(Prim::UInt8) => sig(vec![int], Ty::Prim(Prim::Bytes)),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
