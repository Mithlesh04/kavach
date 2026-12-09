// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a build without the `system` feature leaves out: the browser
//! playground's (decision 0170), which has no windows, input devices,
//! sound, video, file watching, dialogs, GPUs, other programs, sockets or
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

/// How a left-out call is answered.
enum Answer {
    /// It fails with this error type's `Unavailable`, the playground
    /// having none of the thing.
    Unavailable(&'static str, &'static str),
    /// It gives an empty list: the machine has none (`gpu.devices()`).
    Nothing,
    /// The run stops, saying it can't use the thing.
    Stop(&'static str),
}

/// How `module.name(args)` is answered when this build leaves it out;
/// `None`: it runs.
fn left_out(module: &str, name: &str, args: &crate::calls::Args<'_>) -> Option<Answer> {
    if !cfg!(feature = "crypto") && module == "crypto" {
        return Some(Answer::Stop("std.crypto"));
    }
    if !SYSTEM {
        // zstd is C code, built only with the system's parts.
        let zstd = matches!(args.get(1), Some((_, crate::value::Value::Int(2, _))));
        let answer = match (module, name) {
            ("window", "open_id") => Answer::Unavailable("WindowError", "windows"),
            (
                "gpu",
                "screen_id" | "canvas_id" | "frame_id" | "texture_id" | "compressed_id"
                | "limits_id",
            ) => Answer::Unavailable("GpuError", "GPU"),
            (
                "audio",
                "play_id" | "listen_id" | "voice_id" | "stream_id" | "record_id" | "use_output_id",
            ) => Answer::Unavailable("AudioError", "sound"),
            ("audio", "outputs_id" | "inputs_id") => Answer::Nothing,
            ("video", "encoder_id" | "aac_encoder_id") => {
                Answer::Unavailable("VideoError", "video encoders")
            }
            ("video", "decoder_id") => Answer::Unavailable("VideoError", "video decoders"),
            ("app", "open_id") => Answer::Unavailable("AppError", "other programs"),
            ("app", "secret_get_id" | "secret_set_id" | "secret_remove_id") => {
                Answer::Unavailable("AppError", "secret store")
            }
            ("gpu", "devices_id" | "features_id") => Answer::Nothing,
            ("gpu", _) => Answer::Stop("a GPU"),
            ("window", _) | ("app", "dialog_id") => Answer::Stop("Window"),
            ("input", _) => Answer::Stop("Input"),
            ("audio", _) => Answer::Stop("Audio"),
            ("video", _) => Answer::Stop("video"),
            ("process", _) => Answer::Stop("Process"),
            ("system", _) | ("app" | "font", "machine_text_id") => Answer::Stop("System"),
            ("net", _) => Answer::Stop("Net"),
            ("fs", n) if n.starts_with("watch_") => Answer::Stop("file watching"),
            ("compress", "encode_bytes" | "decode_bytes") if zstd => Answer::Stop("zstd"),
            _ => return None,
        };
        return Some(answer);
    }
    None
}

impl<'a> Interp<'a> {
    /// `module.name(args)` when this build leaves it out: what it gives,
    /// or the run stopped at `span`. `None` when it runs.
    pub(crate) fn left_out_call(
        &self,
        module: &str,
        name: &str,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Option<crate::value::Eval<'a>> {
        let answer = left_out(module, name, args)?;
        // A sound file that can't be read is `BadSound` before the
        // missing device is `Unavailable`, as in `kavach run`.
        if (module, name) == ("audio", "stream_id") {
            let path = match args.first() {
                Some((_, crate::value::Value::Str(s))) => s.to_string(),
                _ => String::new(),
            };
            let why = self.sound_file_refused(&path).or_else(|| {
                let e = std::fs::File::open(&path).err()?;
                Some(format!("{path} can't be read: {e}"))
            });
            if let Some(why) = why {
                let reason = ("reason", self.str_value(&why));
                let bad = self.builtin_variant("AudioError", "BadSound", vec![reason]);
                return Some(Err(Flow::Fail(bad)));
            }
        }
        Some(match answer {
            Answer::Unavailable(error, thing) => {
                let why =
                    format!("the playground has no {thing}: run this program with kavach run");
                let reason = ("reason", self.str_value(&why));
                Err(Flow::Fail(self.builtin_variant(
                    error,
                    "Unavailable",
                    vec![reason],
                )))
            }
            Answer::Nothing => Ok(crate::value::Value::List(std::rc::Rc::new(
                Vec::new().into(),
            ))),
            Answer::Stop(what) => Err(self.panic(refusal(&format!("use {what}")), span)),
        })
    }

    /// Why `audio.stream` may not read the file at `path` (spec 14.27),
    /// before it is opened: `None` when it may.
    pub(crate) fn sound_file_refused(&self, path: &str) -> Option<String> {
        if self.faking("Fs") {
            Some("files are fake under `kavach test` (11.5)".to_string())
        } else if !kavach_runtime_core::fs_scope::inside(&self.fs_scopes, path) {
            Some(format!("{path} is outside the folders this code may read"))
        } else {
            None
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

    /// A count by the provider: never here, as `ai.count` gives a dry
    /// run's count instead (`Interp::count_tokens`).
    pub(crate) fn count_sent(
        &mut self,
        _: &kavach_driver::AiModel,
        _: &str,
        span: Span,
    ) -> Result<Result<kavach_runtime_net::ai::Counted, kavach_runtime_net::ai::Failure>, Flow<'a>>
    {
        Err(self.panic(refusal("use Net"), span))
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

/// `kavach_runtime_gpu`'s checks, answered as on a machine with no GPU
/// (spec 15.6): `gpu fn`s and `map`s run on the CPU, as they do there.
#[cfg(not(feature = "system"))]
pub(crate) mod gpu {
    /// No `KAVACH_GPU` here: nothing to check.
    pub(crate) fn check_launch() -> Result<(), String> {
        Ok(())
    }
    pub(crate) fn start(
        highest: Option<usize>,
        place: &str,
        file: Option<&str>,
    ) -> Result<(), String> {
        match (highest, file) {
            (Some(n), _) => Err(format!(
                "this program asks for GPU {n} ({place}), and this machine has none"
            )),
            (None, Some(text)) => Err(format!(
                "[run] gpu = \"{text}\" asks for a GPU, and this machine has none"
            )),
            (None, None) => Ok(()),
        }
    }
    pub(crate) fn missing(n: i64) -> Option<String> {
        Some(format!(
            "there is no GPU {n}: this machine has 0, numbered from 0 (spec 15.6)"
        ))
    }
    pub(crate) fn settle(_: std::time::Duration) -> bool {
        true
    }
}
