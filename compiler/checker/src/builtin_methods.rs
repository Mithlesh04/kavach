// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods of built-in types (spec 14.2), and `x.timeout(d)` (spec 9.6).

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, Expr, ExprKind, Span};

impl Checker<'_> {
    /// Methods of built-in types, with fresh types for generic results.
    pub(crate) fn builtin_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        self.catalog_method(recv, name)
            .or_else(|| self.core_method(recv, name))
            .or_else(|| self.more_methods(recv, name))
            .or_else(|| self.enum_method(recv, name))
            .or_else(|| self.view_method(recv, name))
    }

    /// `x.timeout(d)` (spec 9.6), where `x` is `task.wait()`,
    /// `receive.take()` or `send.put(v)`: `x`'s value, or an error when
    /// `d` passes first. Any other call runs as a task with a time limit
    /// (`timed_call`). `None` when `x` is no call, or its value has a
    /// `timeout` method of its own.
    pub(crate) fn timeout(&mut self, x: &Expr, args: &[Arg], span: Span) -> Option<Ty> {
        let ExprKind::Call { callee, .. } = &x.kind else {
            return None;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return self.timed_call(x, None, args, span);
        };
        let net = matches!(
            name.name.as_str(),
            "accept"
                | "read"
                | "write"
                | "send"
                | "receive"
                | "read_stream"
                | "write_stream"
                | "accept_stream"
                | "connect"
                | "connect_tls"
                | "connect_quic"
                | "start_tls"
                | "accept_tls"
        );
        if !net && !matches!(name.name.as_str(), "wait" | "take" | "put") {
            return self.timed_call(x, None, args, span);
        }
        // `net.connect(address).timeout(d)` (spec 14.10).
        let from_net = matches!(&base.kind, ExprKind::Name(id)
            if self.res.uses.get(&id.span.start)
                .and_then(|d| self.std_modules.get(d))
                .is_some_and(|m| m == "net"));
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
        let connect = matches!(
            name.name.as_str(),
            "connect" | "connect_tls" | "connect_quic"
        );
        // The module `net` is checked by name here: `connect` on any other
        // value runs as a task.
        let fits = if connect {
            from_net
        } else {
            waits_with_limit(Some(&recv), &name.name)
        };
        if !fits {
            return self.timed_call(x, Some(inferred), args, span);
        }
        self.timeout_arg(args, span);
        // A network wait fails with its own `NetError.TimedOut`.
        if net {
            return Some(inferred);
        }
        Some(Ty::Result(Box::new(ok), Box::new(self.error_ty())))
    }

    /// Checks `.timeout`'s one argument, a `Duration`.
    pub(crate) fn timeout_arg(&mut self, args: &[Arg], span: Span) {
        let duration = self.builtin_ty("Duration");
        match args {
            [a] if a.name.is_none() => {
                self.check_expect(&a.value, &duration);
            }
            _ => self.error(
                span,
                Code::Arguments,
                "`timeout` takes how long to wait: `.timeout(5.seconds)`",
            ),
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
            // `std.net` (spec 14.10).
            Ty::Builtin("Listener", _) => {
                let fails = |t: Ty| Ty::Result(Box::new(t), Box::new(self.builtin_ty("NetError")));
                match name {
                    "accept" => sig(vec![], fails(Ty::Builtin("Connection", Vec::new()))),
                    "address" => sig(vec![], string),
                    "close" => sig(vec![], Ty::Unit),
                    _ => None,
                }
            }
            Ty::Builtin("UdpSocket", _) => {
                let fails = |t: Ty| Ty::Result(Box::new(t), Box::new(self.builtin_ty("NetError")));
                match name {
                    "send" => sig(vec![Ty::Prim(Prim::Bytes), string], fails(Ty::Unit)),
                    "receive" => sig(vec![], fails(self.builtin_ty("Datagram"))),
                    // Multicast groups (spec 14.10, decision 0167).
                    "join_multicast" | "leave_multicast" => sig(vec![string], fails(Ty::Unit)),
                    "address" => sig(vec![], string),
                    "close" => sig(vec![], Ty::Unit),
                    _ => None,
                }
            }
            Ty::Builtin("Connection", _) => {
                let fails = |t: Ty| Ty::Result(Box::new(t), Box::new(self.builtin_ty("NetError")));
                let bytes = Ty::Prim(Prim::Bytes);
                match name {
                    "read" => sig(vec![], fails(opt(bytes.clone()))),
                    "write" => sig(vec![bytes.clone()], fails(Ty::Unit)),
                    "protocol" => sig(vec![], opt(Ty::Prim(Prim::String))),
                    // TCP_NODELAY (spec 14.10, decision 0167).
                    "set_no_delay" => sig(vec![Ty::Prim(Prim::Bool)], Ty::Unit),
                    // The other side's address (spec 14.10).
                    "peer" => sig(vec![], Ty::Prim(Prim::String)),
                    // A client's certificate, with mutual TLS (decision 0099).
                    "client_cert" => sig(vec![], opt(self.builtin_ty("ClientCert"))),
                    // The other side's certificate, as DER (spec 14.10).
                    "peer_certificate" => sig(vec![], opt(bytes.clone())),
                    // TLS begun on a plain connection (spec 14.10).
                    "start_tls" | "accept_tls" => {
                        let text = Ty::Prim(Prim::String);
                        let texts = Ty::List(Box::new(text.clone()));
                        let (params, named) = match name {
                            "start_tls" => (
                                vec![text.clone()],
                                vec![
                                    ("protocols", texts),
                                    ("roots", text.clone()),
                                    ("cert", text.clone()),
                                    ("key", text),
                                ],
                            ),
                            _ => (
                                vec![text.clone(), text.clone()],
                                vec![("protocols", texts), ("clients", text)],
                            ),
                        };
                        Some(MethodSig {
                            params,
                            ret: fails(Ty::Builtin("Connection", Vec::new())),
                            named,
                        })
                    }
                    // QUIC streams (spec 14.10).
                    "open_stream" => sig(vec![Ty::Prim(Prim::Bool)], fails(Ty::Prim(Prim::Int))),
                    "write_stream" => sig(
                        vec![Ty::Prim(Prim::Int), bytes.clone(), Ty::Prim(Prim::Bool)],
                        fails(Ty::Unit),
                    ),
                    "read_stream" => sig(vec![Ty::Prim(Prim::Int)], fails(opt(bytes.clone()))),
                    "accept_stream" => sig(vec![], fails(opt(Ty::Prim(Prim::Int)))),
                    "close" => sig(vec![], Ty::Unit),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// Whether `recv.name()` is a wait `.timeout(d)` gives a time limit of
/// its own (spec 9.6, 14.10): `task.wait()`, `receive.take()`,
/// `send.put(v)`, the sockets' waits, and `net.connect(…)` and its kin
/// (called on the module, which has no type). A `.timeout` on any other
/// call runs it as a task with a time limit. `recv` is the type of the
/// value before the dot, when it is known.
pub fn waits_with_limit(recv: Option<&Ty>, name: &str) -> bool {
    let connect = matches!(name, "connect" | "connect_tls" | "connect_quic");
    let socket = matches!(
        name,
        "accept"
            | "read"
            | "write"
            | "send"
            | "receive"
            | "read_stream"
            | "write_stream"
            | "accept_stream"
            | "start_tls"
            | "accept_tls"
    );
    match recv {
        Some(Ty::Builtin("Task", _)) => name == "wait",
        Some(Ty::Builtin("Receiver", _)) => name == "take",
        Some(Ty::Builtin("Sender", _)) => name == "put",
        Some(Ty::Builtin("Listener" | "Connection" | "UdpSocket", _)) => socket,
        Some(Ty::Adt(..) | Ty::Param(_)) => false,
        // No type known: by name alone.
        None | Some(Ty::Var(_) | Ty::Error) => {
            connect || socket || matches!(name, "wait" | "take" | "put")
        }
        Some(_) => connect,
    }
}
