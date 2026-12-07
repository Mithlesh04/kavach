// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Networking for every way of running Kavach: TCP and UDP (spec 14.10),
//! TLS clients (decision 0021), the model call behind `ask<T>` (spec
//! 8.4) and the OpenTelemetry export of log events (14.12). A crate of its own, apart from `kavach-runtime-core`, so the
//! code a program uses without networking never shares a compiled unit
//! with TLS, and the linker can leave TLS out (decision 0024).

//!
//! Without the `sockets` feature (the browser playground, decision 0170)
//! only `ai`'s check of a request, before it would be sent, and
//! `random`'s and `crypto`'s parts are here; without `crypto`, only what
//! needs no system generator.

pub mod ai;
#[cfg(feature = "crypto")]
pub mod audit_seal;
#[cfg(feature = "crypto")]
pub mod crypto;
#[cfg(feature = "sockets")]
pub mod net;
#[cfg(feature = "sockets")]
pub mod otlp;
#[cfg(feature = "sockets")]
pub mod otlp_metrics;
#[cfg(feature = "sockets")]
mod otlp_traces;
pub mod random;
#[cfg(feature = "sockets")]
pub mod websocket;
