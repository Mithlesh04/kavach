// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a build without the `system` feature leaves out: the browser
//! playground's (decision 0170), which has no windows, input devices,
//! sound, file watching, dialogs, GPUs, other programs, sockets or
//! threads. Without the `crypto` feature, `std.random`'s and
//! `std.crypto`'s system generator is left out too. A call to one fails
//! as it does on a machine without the thing, where the spec has such an
//! error (`GpuError.Unavailable`); otherwise the run stops at the call,
//! saying so. With every feature on, nothing here changes a run.

use crate::interp::Interp;
use crate::value::Flow;
use kavach_ast::Span;

/// Whether this build has the system's parts. Without them it has no
/// threads either: a task stops the run (`Interp::refuse_tasks`).
pub(crate) const SYSTEM: bool = cfg!(feature = "system");

/// The message of what the playground can't do: `use Net`, `run tasks`.
pub(crate) fn refusal(what: &str) -> String {
    format!("the playground can't {what} here: run this program with kavach run")
}

/// How `module.name` is answered when it is left out: the error type
/// whose `Unavailable` it fails with, and what the playground has none
/// of; or what the run stops saying it can't use. `None`: it runs.
type Answer = Result<(&'static str, &'static str), &'static str>;

fn left_out(module: &str, name: &str) -> Option<Answer> {
    if !SYSTEM {
        let unavailable = match (module, name) {
            ("window", "open_id") => Some(("WindowError", "windows")),
            ("gpu", "screen_id" | "canvas_id" | "frame_id" | "texture_id" | "compressed_id") => {
                Some(("GpuError", "GPU"))
            }
            ("audio", "play_id" | "listen_id" | "voice_id" | "stream_id" | "record_id") => {
                Some(("AudioError", "sound"))
            }
            _ => None,
        };
        if let Some(answer) = unavailable {
            return Some(Ok(answer));
        }
        let what = match (module, name) {
            ("window" | "gpu", _) | ("app", "dialog_id") => Some("Window"),
            ("input", _) => Some("Input"),
            ("audio", _) => Some("Audio"),
            ("process", _) => Some("Process"),
            ("system", _) => Some("System"),
            ("net", _) | ("ai", "count") => Some("Net"),
            ("fs", n) if n.starts_with("watch_") => Some("file watching"),
            _ => None,
        };
        if let Some(what) = what {
            return Some(Err(what));
        }
    }
    (!cfg!(feature = "crypto") && module == "crypto").then_some(Err("std.crypto"))
}

impl<'a> Interp<'a> {
    /// `module.name(…)` when this build leaves it out: its error, or the
    /// run stopped at `span`. `Ok` when it runs.
    pub(crate) fn refuse_left_out(
        &self,
        module: &str,
        name: &str,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        match left_out(module, name) {
            None => Ok(()),
            Some(Ok((error, thing))) => {
                let why =
                    format!("the playground has no {thing}: run this program with kavach run");
                let reason = ("reason", self.str_value(&why));
                Err(Flow::Fail(self.builtin_variant(
                    error,
                    "Unavailable",
                    vec![reason],
                )))
            }
            Some(Err(what)) => Err(self.panic(refusal(&format!("use {what}")), span)),
        }
    }

    /// A task, `spawn`, `parallel_map` or `on threads`, where there are
    /// no threads to run it on.
    pub(crate) fn refuse_tasks(&self, span: Span) -> Result<(), Flow<'a>> {
        match SYSTEM {
            true => Ok(()),
            false => Err(self.panic(refusal("run tasks"), span)),
        }
    }

    /// `std.random`'s bits from the system, where this build has no
    /// generator: a `random.seeded` block or a test's fake still gives
    /// them.
    pub(crate) fn refuse_random(&self, span: Span) -> Result<(), Flow<'a>> {
        let seeded = (self.fs_scopes.iter())
            .any(|s| matches!(s, kavach_runtime_core::fs_scope::Scope::Seeded(_)));
        match cfg!(feature = "crypto") || seeded || self.random.is_some() {
            true => Ok(()),
            false => Err(self.panic(refusal("use std.random"), span)),
        }
    }
}

/// A socket, of which this build has none.
#[cfg(not(feature = "system"))]
#[derive(Debug)]
pub(crate) enum NoSocket {}

#[cfg(not(feature = "system"))]
impl<'a> Interp<'a> {
    /// `net.connect(…)` and the rest (spec 14.10).
    pub(crate) fn net_call(
        &mut self,
        _: &str,
        _: &[crate::value::Value<'a>],
        _: Option<std::time::Duration>,
        span: Span,
    ) -> crate::value::Eval<'a> {
        Err(self.panic(refusal("use Net"), span))
    }

    /// A socket's method: there are none to call it on.
    pub(crate) fn socket_method(
        &mut self,
        s: &std::sync::Arc<NoSocket>,
        _: &str,
        _: &[crate::value::Value<'a>],
        _: Option<std::time::Duration>,
        _: Span,
    ) -> crate::value::Eval<'a> {
        match **s {}
    }

    /// A model asked over the network: never here, as `ask` gives a
    /// generated answer instead (`Interp::ask`).
    pub(crate) fn ask_model(
        &mut self,
        _: &kavach_checker::Ty,
        _: &str,
        model: &kavach_driver::AiModel,
        span: Span,
    ) -> (crate::value::Eval<'a>, kavach_runtime_core::agents::Asked) {
        let asked = kavach_runtime_core::agents::Asked {
            model: model.name.clone(),
            ..Default::default()
        };
        (Err(self.panic(refusal("use Net"), span)), asked)
    }

    /// The arguments of a TLS call in order; the call itself is refused.
    pub(crate) fn tls_args(
        &self,
        _: &str,
        args: crate::calls::Args<'a>,
    ) -> Vec<crate::value::Value<'a>> {
        args.into_iter().map(|(_, v)| v).collect()
    }
}

/// `kavach_runtime_net`'s OTLP export, with no sockets to send it on.
/// Only a `kavach.toml` names a collector, and the playground has none.
#[cfg(not(feature = "system"))]
pub(crate) mod otlp {
    use kavach_runtime_core::trace::{Finished, SpanId};

    pub(crate) fn export(_: &str, _: &str, _: i64, _: &str, _: &str, _: Option<SpanId>) {}
    pub(crate) fn export_spans(_: &str, _: &str, _: Vec<Finished>) {}
    pub(crate) fn export_audit(_: &str, _: &str, _: bool, _: &str, _: &[(String, String)]) {}
    pub(crate) fn finish() {}
}

/// `kavach_runtime_net`'s OTLP metrics, as `otlp`.
#[cfg(not(feature = "system"))]
pub(crate) mod otlp_metrics {
    pub(crate) fn record(_: &str, _: &str, _: i64, _: &str, _: f64) {}
}

/// `kavach_runtime_gpu`'s checks, on a machine with no GPU.
#[cfg(not(feature = "system"))]
pub(crate) mod gpu {
    use super::refusal;

    pub(crate) fn check_launch() -> Result<(), String> {
        Err(refusal("use a GPU"))
    }
    pub(crate) fn start(_: Option<usize>, _: &str, _: Option<&str>) -> Result<(), String> {
        Err(refusal("use a GPU"))
    }
    pub(crate) fn missing(_: i64) -> Option<String> {
        Some(refusal("use a GPU"))
    }
    pub(crate) fn settle(_: std::time::Duration) -> bool {
        true
    }
}
