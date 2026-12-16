// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The standard library (spec 14): more methods of built-in types, sets,
//! and the modules brought in with `use std.<module>`.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, ItemKind, Span, TypeExpr};

/// The error a failed file operation gives: a clear message.
/// Writes `text` to `path` through a temporary file that is then renamed,
/// so a crash never leaves half a file (spec 14.3).
pub(crate) fn write_atomically(path: &str, text: impl AsRef<[u8]>) -> std::io::Result<()> {
    kavach_runtime_core::files::write_atomically(path, text.as_ref())
}

impl<'a> Interp<'a> {
    /// `module.name(args)`: a standard module's function (spec 14). Kept
    /// out of `call`, so a call's frame stays small (spec 3.8).
    #[inline(never)]
    pub(crate) fn module_call(
        &mut self,
        module: &str,
        name: &str,
        generics: &'a [TypeExpr],
        values: crate::calls::Args<'a>,
        e: &'a Expr,
    ) -> Eval<'a> {
        // What this build leaves out (decision 0170).
        if let Some(done) = self.left_out_call(module, name, &values, e.span) {
            return done;
        }
        if module == "json" {
            return self.json_call(name, values, e);
        }
        // `ai.ask_full<T>(prompt)`: `ask`, with what it took (8.4).
        if module == "ai" && name == "ask_full" {
            return self.ask(values, e);
        }
        // `ai.count(prompt)`: its tokens, before it is sent (8.4).
        if module == "ai" && name == "count" {
            return self.count_tokens(values, e);
        }
        let values = match (module, name) {
            ("net", "connect_tls" | "listen_tls" | "listen" | "connect_quic" | "listen_quic") => {
                self.tls_args(name, values)
            }
            // Named flags in their places; one left out is `Unit`.
            ("base64", n) => {
                let names: &[&str] = match n {
                    "encode" => &["data", "url", "pad"],
                    _ => &["text", "url"],
                };
                let placed = crate::json::arrange(values, names).into_iter();
                placed.map(|v| v.unwrap_or(Value::Unit)).collect()
            }
            // `math.round(x, places, even: …)`: the same, past `x`.
            ("math", "round") if values.len() > 1 => {
                let placed = crate::json::arrange(values, &["x", "places", "even"]);
                placed
                    .into_iter()
                    .map(|v| v.unwrap_or(Value::Unit))
                    .collect()
            }
            _ => values.into_iter().map(|(_, v)| v).collect(),
        };
        self.std_call(module, name, generics, values, e.span)
    }

    /// A failed file operation as an `FsError` from `std.fs` (spec 14.3).
    pub(crate) fn fs_error(&self, path: &str, e: std::io::Error) -> Flow<'a> {
        let variant = kavach_runtime_core::files::error_variant(path, &e);
        let path = kavach_runtime_core::fs_error::error_path(path, &e);
        self.fs_error_named(path, variant, &e.to_string())
    }

    /// The `FsError` `variant` for `path`; `reason` is kept by `Failed`.
    pub(crate) fn fs_error_named(&self, path: &str, variant: &str, reason: &str) -> Flow<'a> {
        let at = ("path", self.str_value(path));
        let error = match variant {
            "Failed" => {
                let reason = ("reason", self.str_value(reason));
                self.builtin_variant("FsError", "Failed", vec![at, reason])
            }
            variant => self.builtin_variant("FsError", variant, vec![at]),
        };
        Flow::Fail(error)
    }

    /// Remembers which names `use std.<module>` brought in.
    pub(crate) fn collect_std_modules(&mut self) {
        for item in &self.c.file.items {
            let ItemKind::Use(u) = &item.kind else {
                continue;
            };
            let segs = &u.path.segments;
            if segs.len() == 2 && segs[0].name == "std" && u.names.is_empty() {
                let name = u.alias.as_ref().unwrap_or(&segs[1]);
                if let Some(&def) = self.decl.get(&name.span.start) {
                    self.std_modules.insert(def, segs[1].name.clone());
                }
            }
        }
    }

    /// `math.pi`, from the catalog's constants.
    pub(crate) fn std_constant(&self, module: &str, name: &str) -> Option<Value<'a>> {
        kavach_kir::catalog::constant(module, name).map(Value::Float)
    }

    /// `module.name(args)`: a standard library function (spec 14.3–14.6).
    pub(crate) fn std_call(
        &mut self,
        module: &str,
        name: &str,
        generics: &'a [TypeExpr],
        args: Vec<Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let float = |i: usize| match args.get(i) {
            Some(Value::Float(f)) => *f,
            _ => 0.0,
        };
        if module == "time" {
            return self.time_call(name, args, span);
        }
        if module == "clipboard" {
            return self.clipboard_call(name, &args);
        }
        match module {
            #[cfg(feature = "crypto")]
            "crypto" => return self.crypto_call(name, &args, span),
            "base64" => return self.base64_call(name, &args),
            "compress" => return self.compress_call(name, &args, span),
            #[cfg(feature = "system")]
            "window" => return self.window_call(name, &args, span),
            #[cfg(feature = "system")]
            "input" => return self.input_call(name, &args),
            #[cfg(feature = "system")]
            "audio" => return self.audio_call(name, &args),
            #[cfg(feature = "system")]
            "video" => return self.video_call(name, &args),
            "image" => return self.image_call(name, &args, span),
            "font" => return self.font_call(name, &args, span),
            "app" if name.starts_with("tray_") => return self.tray_call(name, &args, span),
            "app" => return self.app_call(name, &args, span),
            // The calling thread's priority (spec 9.9): a request the
            // system may refuse, and none in a build without its parts.
            "tasks" if name == "set_priority_id" => {
                #[cfg(feature = "system")]
                if let Some(Value::Int(level, _)) = args.first() {
                    kavach_runtime_process::priority::set_this_thread(*level as i64);
                }
                return Ok(Value::Unit);
            }
            #[cfg(feature = "system")]
            "process" => return self.process_call(name, &args, span),
            #[cfg(feature = "system")]
            "system" => return self.system_call(name, &args, span),
            // The interpreter copies a mapped file's numbers (decision 0184),
            // and runs tensors on the CPU (spec 15.10).
            "matrix" if matches!(name, "view_id" | "gpu_id" | "where_id") => {
                return Ok(Value::None);
            }
            "matrix" if name == "checked_id" => return Ok(args[0].clone()),
            "matrix" => return self.matrix_call(&args, span),
            #[cfg(feature = "system")]
            "gpu" => return self.gpu_call(name, &args, span),
            "log" => return self.log_call(name, &args),
            "fs" if name.starts_with("writer_") => return self.writer_call(name, &args, span),
            #[cfg(feature = "system")]
            "fs" if name.starts_with("watch_") => return self.watch_call(name, &args),
            "fs" if name.starts_with("reader_") => return self.reader_call(name, &args, span),
            "text" if name.starts_with("nf") => return Ok(self.normal_form(name, &text(0))),
            "math"
                if matches!(name, "abs" | "min" | "max" | "clamp" | "fma")
                    || (name == "round" && args.len() > 1) =>
            {
                return self.math_method(name, &args, span);
            }
            _ => {}
        }
        if module == "devices"
            && let Some(op) = kavach_kir::catalog::op(module, name)
        {
            return self.devices_call(op, &args);
        }
        // What the run's `ask`s took, or one agent's (`ai.spent`, 8.4).
        if (module, name) == ("ai", "spent_text") {
            let spent = kavach_runtime_core::agents::costs::spent_json(&text(0));
            return Ok(self.str_value(&spent));
        }
        if (module, name) == ("agents", "request_fields")
            || (module, name) == ("agents", "answer_request")
        {
            return self.approvals_call(name, &args);
        }
        // The running call's idempotency key (spec 14.16): only inside a
        // capability's implementation, in a durable agent's event.
        if (module, name) == ("agents", "call_key") {
            let key = match (self.in_call, self.running.last()) {
                (0, _) | (_, None) => None,
                (_, Some(agent)) => agent
                    .journal
                    .as_ref()
                    .zip(self.events.last())
                    .and_then(|(j, e)| j.borrow().call_key(*e, &agent.decl.name.name)),
            };
            return Ok(key.map_or(Value::None, |k| self.str_value(&k)));
        }
        if module == "net" {
            return self.net_call(name, &args, None, span);
        }
        let path = text(0);
        // Outside the folders of `uses Fs("…")` (spec 8.1): `rename` and
        // `copy` name two paths, and both must be inside.
        let inside = |p: &str| kavach_runtime_core::fs_scope::inside(&self.fs_scopes, p);
        let outside = match (inside(&path), name) {
            (false, _) => Some(path.clone()),
            (true, "rename" | "copy" | "copy_all" | "symlink") if !inside(&text(1)) => {
                Some(text(1))
            }
            _ => None,
        };
        if module == "fs"
            && let Some(path) = outside
        {
            if name == "exists" {
                return Ok(Value::Bool(false));
            }
            let at = ("path", self.str_value(&path));
            return Err(Flow::Fail(self.builtin_variant(
                "FsError",
                "Denied",
                vec![at],
            )));
        }
        // A generated test's files are in memory (spec 11.5), and a dry
        // run's are the real ones but for its changes (8.5).
        if module == "fs" && self.faking("Fs") && !self.reads_real(name, &path) {
            return self.fake_fs(name, &args);
        }
        // Followed for `kavach run --watch` and `--hot` (spec 10.5).
        if module == "fs" {
            crate::reads::note(name, &path, &text(1));
        }
        // Recorded or replayed (spec 10.18).
        if module == "fs" && crate::recorded::on() && crate::recorded::FS_READS.contains(&name) {
            return self.recorded_fs(name, &path, &args, span);
        }
        if module == "fs" && crate::std_fs::DETAILS.contains(&name) {
            return self.fs_details_call(name, &args, span);
        }
        // In the catalog (decision 0168): by op, as native code. `std.math`'s
        // functions of floats are worked out below, by the names
        // `kavach_runtime_core::math` gives them.
        if let Some(op) = kavach_kir::catalog::op(module, name)
            && module != "math"
        {
            return self.std_op(op, module, name, &path, &args, span);
        }
        Ok(match (module, name) {
            // A `Float32` is worked out as a `Float`, then rounded once, as in
            // native code (spec 14.5).
            ("math", n)
                if matches!(args.first(), Some(Value::Float32(_))) && n != "pi" && n != "e" =>
            {
                let wide = |i: usize| match args.get(i) {
                    Some(Value::Float32(f)) => f64::from(*f),
                    _ => 0.0,
                };
                let x = wide(0);
                match crate::std_math::float_fn(name, x, wide(1)) {
                    Some(v) => {
                        if v.is_nan() {
                            let message =
                                kavach_runtime_core::math::nan_watch_call(name, x, wide(1));
                            self.watch_nan(message, span)?;
                        }
                        Value::Float32(v as f32)
                    }
                    None => {
                        return Err(self.panic(format!("`math.{name}` takes no `Float32`"), span));
                    }
                }
            }
            ("math", n) if crate::std_math::float_fn(n, 0.0, 0.0).is_some() => {
                let v = crate::std_math::float_fn(n, float(0), float(1)).unwrap_or(0.0);
                if v.is_nan() {
                    let message = kavach_runtime_core::math::nan_watch_call(n, float(0), float(1));
                    self.watch_nan(message, span)?;
                }
                Value::Float(v)
            }
            ("math", "sqrt") => Value::Float(float(0).sqrt()),
            ("math", "pow") => Value::Float(kavach_runtime_core::math::pow(float(0), float(1))),
            ("math", "floor") => Value::Float(float(0).floor()),
            ("math", "ceil") => Value::Float(float(0).ceil()),
            ("math", "round") => Value::Float(float(0).round()),
            ("cli", "parse") => return self.cli_parse(generics, span),
            _ => return Err(self.panic(format!("std.{module} has no function `{name}`"), span)),
        })
    }
}
