// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.net` (spec 14.10): TCP with the code in `runtime/core`, the same as
//! native code (`runtime/native/features/src/rt_net.rs`). A wait lasts until the
//! socket is ready (decision 0046), or a short sleep for the sockets the
//! poller doesn't watch, through the scheduler: other tasks run meanwhile.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_runtime_net::net::poller::{Ready, Waits, Want};
use kavach_runtime_net::net::{self, NetFail, Shared, Try};
use std::sync::Arc;
use std::time::{Duration, Instant};

impl<'a> Interp<'a> {
    pub(crate) fn net_error(&self, f: NetFail, address: &str) -> Flow<'a> {
        let at = ("address", self.str_value(address));
        let error = match f {
            NetFail::Refused => self.builtin_variant("NetError", "Refused", vec![at]),
            NetFail::TimedOut => self.builtin_variant("NetError", "TimedOut", vec![at]),
            NetFail::Denied => self.builtin_variant("NetError", "Denied", vec![at]),
            NetFail::Failed(reason) => {
                let why = ("reason", self.str_value(&reason));
                self.builtin_variant("NetError", "Failed", vec![at, why])
            }
        };
        Flow::Fail(error)
    }

    /// Tries `once` until it is done or fails, or `deadline` passes.
    /// Between tries it waits for `ready`'s next event, when it can tell.
    pub(crate) fn net_wait<T>(
        &mut self,
        deadline: Option<Instant>,
        address: &str,
        span: Span,
        (ready, want): (&dyn Ready, Want),
        mut once: impl FnMut() -> Try<T>,
    ) -> Result<T, Flow<'a>> {
        let mut n = 0;
        loop {
            let seen = ready.events_for(want);
            match once() {
                Try::Done(v) => return Ok(v),
                Try::Fail(f) => return Err(self.net_error(f, address)),
                Try::Wait => {
                    if deadline.is_some_and(|d| Instant::now() >= d) {
                        return Err(self.net_error(NetFail::TimedOut, address));
                    }
                    match ready.waits() {
                        Waits::No => self.sleep_until(Instant::now() + net::backoff(n), span)?,
                        _ => self.wait_ready((ready, want), seen, deadline, span)?,
                    }
                    n += 1;
                }
            }
        }
    }

    /// Waits until `ready` has had an event after the count `seen`
    /// (`net::poller`), or until `at`; other tasks run meanwhile.
    fn wait_ready(
        &mut self,
        (ready, want): (&dyn Ready, Want),
        seen: u64,
        at: Option<Instant>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        self.refuse_if_held(span)?;
        let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
            net::poller::wait_alone(ready, want, seen, at);
            return Ok(());
        };
        self.flush();
        let me = self.task;
        let (wait, waker) = (sched.next_wait(me), Arc::clone(&sched));
        if !ready.on_event_for(seen, want, Box::new(move || waker.wake_wait(me, wait))) {
            return Ok(());
        }
        sched
            .wait_io(me, at)
            .map_err(|stop| self.stopped(stop, span))
    }

    /// `net.listen(address)`, `net.connect(address)` and the others;
    /// `limit` is a connect's deadline from `.timeout(d)` (30 seconds
    /// without).
    pub(crate) fn net_call(
        &mut self,
        name: &str,
        args: &[Value<'a>],
        limit: Option<Duration>,
        span: Span,
    ) -> Eval<'a> {
        let address = match args.first() {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        // A WebSocket handshake's pieces (decision 0092): no network.
        {
            use kavach_runtime_net::websocket;
            match name {
                "websocket_accept" => return Ok(self.str_value(&websocket::accept(&address))),
                "websocket_key" => return Ok(self.str_value(&websocket::key())),
                "websocket_mask" => return Ok(Value::Bytes(websocket::mask().to_vec().into())),
                // The interpreter sends `http.file`'s file as it reads it.
                "send_file" => return Ok(Value::Bool(false)),
                // `r.body_chunks()`'s stream (spec 14.11, 2.22).
                "pieces_id" => {
                    let f = args.first().cloned().unwrap_or(Value::Unit);
                    let node = crate::streams::Node::Pull(f, span);
                    return Ok(Value::Stream(std::rc::Rc::new(std::cell::RefCell::new(
                        node,
                    ))));
                }
                _ => {}
            }
        }
        // `net.set_keepalive`'s hook (`std/net.kav`): the idle seconds,
        // then the interval's times 256 plus the count. A connection to
        // the fake server of a generated test has none to set.
        if name == "keepalive" {
            let int = |i: usize| match args.get(i) {
                Some(Value::Int(n, _)) => *n as u64,
                _ => 0,
            };
            let (idle, rest) = (int(1), int(2));
            if let Some(Value::Socket(s)) = args.first() {
                s.set_keepalive(idle, rest >> 8, (rest & 255) as u32)
                    .map_err(|f| self.net_error(f, &s.address))?;
            }
            return Ok(Value::Unit);
        }
        let address = address.as_str();
        // An address a `uses Net(host:, port:)` doesn't allow (spec 8.1).
        // A Unix socket's path has no host or port, so any such scope
        // refuses it.
        let unix = matches!(name, "connect_unix" | "listen_unix");
        let reach = if unix { "" } else { address };
        if !kavach_runtime_core::fs_scope::may_reach(&self.fs_scopes, reach) {
            return Err(self.net_error(NetFail::Denied, address));
        }
        // A generated test (spec 11.5) and a dry run (8.5) never reach
        // the network.
        if self.faking("Net") {
            self.dry_note(&format!("net.{name}"), &format!("{address:?}"));
            return self.fake_net(name, address);
        }
        // `connect_tls`'s protocols to offer (ALPN).
        let protocols = strings(args.get(1));
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let socket = if name == "listen" {
            // `(address, reuse_port)`, arranged by `tls_args`.
            let reuse_port = matches!(args.get(1), Some(Value::Bool(true)));
            net::listen(address, reuse_port).map_err(|f| self.net_error(f, address))?
        } else if name == "listen_tls" {
            // `(address, cert, key, protocols, clients)`, arranged by `tls_args`.
            let protocols = strings(args.get(3));
            net::listen_tls(address, &text(1), &text(2), &protocols, &text(4))
                .map_err(|f| self.net_error(f, address))?
        } else if name == "listen_quic" {
            // `(address, cert, key, protocols, clients)`, arranged by `tls_args`.
            let protocols = strings(args.get(3));
            net::listen_quic(address, &text(1), &text(2), &protocols, &text(4))
                .map_err(|f| self.net_error(f, address))?
        } else if name == "bind" {
            net::bind(address).map_err(|f| self.net_error(f, address))?
        } else if name == "listen_unix" {
            net::listen_unix(address).map_err(|f| self.net_error(f, address))?
        } else {
            // `(address, protocols, roots, cert, key)`, arranged by `tls_args`.
            let extra = net::ClientTls {
                roots: text(2),
                cert: text(3),
                key: text(4),
            };
            let connecting = match name {
                "connect_tls" => net::connect_tls(address, &protocols, &extra),
                "connect_quic" => net::connect_quic(address, &protocols, &extra),
                "connect_unix" => net::connect_unix(address),
                _ => net::connect(address),
            };
            let deadline = Some(Instant::now() + limit.unwrap_or(net::DEADLINE));
            self.net_wait(deadline, address, span, (&connecting, Want::Any), || {
                connecting.poll()
            })?
        };
        Ok(Value::Socket(Arc::new(socket)))
    }

    /// The methods of a socket; `limit` is the deadline from
    /// `.timeout(d)`.
    pub(crate) fn socket_method(
        &mut self,
        s: &Arc<Shared>,
        name: &str,
        args: &[Value<'a>],
        limit: Option<Duration>,
        span: Span,
    ) -> Eval<'a> {
        let deadline = Some(Instant::now() + limit.unwrap_or(net::DEADLINE));
        // `accept`, `accept_stream` and `receive` wait for as long as it
        // takes, unless told.
        let open = limit.map(|d| Instant::now() + d);
        let address = s.address.clone();
        Ok(match name {
            "accept" => {
                let conn =
                    self.net_wait(open, &address, span, (&**s, s.wants_read()), || s.accept())?;
                Value::Socket(Arc::new(conn))
            }
            "address" | "peer" => self.str_value(&address),
            "protocol" => match s.protocol() {
                Some(p) => self.str_value(&p),
                None => Value::None,
            },
            "read" => {
                match self.net_wait(deadline, &address, span, (&**s, s.wants_read()), || {
                    s.read()
                })? {
                    Some(data) => Value::Bytes(data.into()),
                    None => Value::None,
                }
            }
            "write" => {
                let data: std::rc::Rc<Vec<u8>> = match args.first() {
                    Some(Value::Bytes(b)) => b.clone(),
                    _ => std::rc::Rc::from(Vec::new()),
                };
                let mut writing = s.writing();
                self.net_wait(deadline, &address, span, (&**s, s.wants_write()), || {
                    writing.go_on(&data)
                })?;
                Value::Unit
            }
            "close" => {
                s.close();
                Value::Unit
            }
            // Socket options (decision 0167).
            "set_no_delay" => {
                s.set_no_delay(matches!(args.first(), Some(Value::Bool(true))));
                Value::Unit
            }
            "join_multicast" | "leave_multicast" => {
                let group = match args.first() {
                    Some(Value::Str(g)) => g.to_string(),
                    _ => String::new(),
                };
                s.multicast(&group, name == "join_multicast")
                    .map_err(|f| self.net_error(f, &group))?;
                Value::Unit
            }
            // QUIC streams.
            "open_stream" => {
                let two_way = matches!(args.first(), Some(Value::Bool(true)));
                let n = self.net_wait(deadline, &address, span, (&**s, Want::Any), || {
                    s.open_stream(two_way)
                })?;
                Value::Int(i128::from(n), kavach_checker::Prim::Int)
            }
            "accept_stream" => {
                let got = self.net_wait(open, &address, span, (&**s, Want::Any), || {
                    s.accept_stream()
                })?;
                got.map_or(Value::None, |n| {
                    Value::Int(i128::from(n), kavach_checker::Prim::Int)
                })
            }
            "write_stream" | "read_stream" => {
                let stream = match args.first() {
                    Some(Value::Int(n, _)) => *n as u64,
                    _ => 0,
                };
                if name == "read_stream" {
                    let got = self.net_wait(deadline, &address, span, (&**s, Want::Any), || {
                        s.read_stream(stream)
                    })?;
                    return Ok(got.map_or(Value::None, |d| Value::Bytes(d.into())));
                }
                let data: std::rc::Rc<Vec<u8>> = match args.get(1) {
                    Some(Value::Bytes(b)) => b.clone(),
                    _ => std::rc::Rc::from(Vec::new()),
                };
                let done = matches!(args.get(2), Some(Value::Bool(true)));
                let mut sent = 0;
                self.net_wait(deadline, &address, span, (&**s, Want::Any), || {
                    s.write_stream(stream, &data, &mut sent, done)
                })?;
                Value::Unit
            }
            // UDP.
            "send" => {
                let data: std::rc::Rc<Vec<u8>> = match args.first() {
                    Some(Value::Bytes(b)) => b.clone(),
                    _ => std::rc::Rc::from(Vec::new()),
                };
                let to = match args.get(1) {
                    Some(Value::Str(t)) => t.to_string(),
                    _ => String::new(),
                };
                if !kavach_runtime_core::fs_scope::may_reach(&self.fs_scopes, &to) {
                    return Err(self.net_error(NetFail::Denied, &to));
                }
                self.net_wait(deadline, &to, span, (&**s, s.wants_write()), || {
                    s.send_to(&data, &to)
                })?;
                Value::Unit
            }
            // TLS begun on this plain connection: a new connection, and
            // this one closed (spec 14.10).
            "start_tls" | "accept_tls" => {
                let text = |i: usize| match args.get(i) {
                    Some(Value::Str(t)) => t.to_string(),
                    _ => String::new(),
                };
                let started = if name == "start_tls" {
                    let extra = net::ClientTls {
                        roots: text(2),
                        cert: text(3),
                        key: text(4),
                    };
                    net::start_tls(s, &text(0), &strings(args.get(1)), &extra)
                } else {
                    net::accept_tls(s, &text(0), &text(1), &strings(args.get(2)), &text(3))
                };
                let started = started.map_err(|f| self.net_error(f, &address))?;
                let made =
                    self.net_wait(deadline, &address, span, (&started, Want::Any), || {
                        started.poll()
                    })?;
                Value::Socket(Arc::new(made))
            }
            // A Unix socket's peer user, on Linux (decision 0188).
            "peer_user" => match s.peer_user() {
                Some(uid) => Value::Int(i128::from(uid), kavach_checker::Prim::Int),
                None => Value::None,
            },
            "peer_certificate" => match s.peer_certificate() {
                Some(der) => Value::Bytes(der.into()),
                None => Value::None,
            },
            "client_cert" => match s.client_cert() {
                Some(n) => {
                    let Some(def) = self.c.resolution.std_type("ClientCert") else {
                        return Err(self.panic("`ClientCert` is missing", span));
                    };
                    let field = |name: &str, value| crate::value::Field {
                        name: name.into(),
                        value,
                        secret: false,
                    };
                    let list = |i: &Self, names: &[String]| {
                        let items = names.iter().map(|s| i.str_value(s)).collect();
                        Value::List(std::rc::Rc::new(items))
                    };
                    Value::Record {
                        def,
                        args: None,
                        life: None,
                        name: "ClientCert".into(),
                        fields: vec![
                            field("common_name", self.str_value(&n.common_name)),
                            field("dns", list(self, &n.dns)),
                            field("uris", list(self, &n.uris)),
                        ],
                    }
                }
                None => Value::None,
            },
            "receive" => {
                let (data, from) =
                    self.net_wait(open, &address, span, (&**s, s.wants_read()), || {
                        s.recv_from()
                    })?;
                self.datagram(data, &from, span)?
            }
            // UDP in batches (decision 0209).
            "send_all" | "receive_some" => {
                return self.udp_batch(s, name, args, (deadline, open), span);
            }
            _ => return Err(self.panic(format!("a socket has no method `{name}`"), span)),
        })
    }
}

/// The texts in a `[String]` value.
fn strings(v: Option<&Value<'_>>) -> Vec<String> {
    match v {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

impl<'a> Interp<'a> {
    /// The arguments of `net.connect_tls`, `net.listen_tls` or
    /// `net.listen` in parameter order, named ones in their place and
    /// missing ones as their default.
    pub(crate) fn tls_args(&self, name: &str, args: crate::calls::Args<'a>) -> Vec<Value<'a>> {
        let names: &[&str] = match name {
            "listen_tls" => &["address", "cert", "key", "protocols", "clients"],
            "listen_quic" => &["address", "cert", "key", "protocols", "clients"],
            "listen" => &["address", "reuse_port"],
            // `conn.start_tls` and `conn.accept_tls` (spec 14.10).
            "start_tls" => &["host", "protocols", "roots", "cert", "key"],
            "accept_tls" => &["cert", "key", "protocols", "clients"],
            _ => &["address", "protocols", "roots", "cert", "key"],
        };
        crate::json::arrange(args, names)
            .into_iter()
            .zip(names)
            .map(|(v, n)| match v {
                Some(v) => v,
                None if *n == "protocols" => Value::List(std::rc::Rc::new(Vec::new().into())),
                None if *n == "reuse_port" => Value::Bool(false),
                None => self.str_value(""),
            })
            .collect()
    }
}
