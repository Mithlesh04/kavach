// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The standard library's types (spec 14): `Set`, and the modules
//! brought in with `use std.<module>` (more methods of built-in types are
//! in `more_methods.rs`).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, File, ItemKind, Span, TypeExpr};
use kavach_resolver::DefId;

/// The modules of spec 14, and the capability each one needs.
pub const MODULES: &[(&str, Option<&str>)] = &[
    ("fs", Some("Fs")),
    ("time", Some("Clock")),
    ("math", None),
    ("io", Some("Console")),
    ("cli", Some("Env")),
    ("test", None),
    ("regex", None),
    ("json", None),
    ("net", Some("Net")),
    ("agents", None),
    ("clipboard", Some("Clipboard")),
    ("devices", Some("Serial")),
    ("crypto", None),
    ("base64", None),
    ("compress", None),
    ("window", Some("Window")),
    ("input", Some("Input")),
    ("audio", Some("Audio")),
    ("video", None),
    ("image", None),
    ("font", None),
    ("app", Some("Fs")),
    ("process", Some("Process")),
    ("system", Some("System")),
    ("matrix", None),
    ("gpu", Some("Window")),
    ("log", None),
    ("text", None),
];

pub(crate) fn number(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_int() || matches!(p, Prim::Float | Prim::Float32 | Prim::Decimal | Prim::BigInt))
}

impl Checker<'_> {
    /// Remembers which names `use std.<module>` brought in.
    pub(crate) fn collect_uses(&mut self, file: &File) {
        for item in &file.items {
            let ItemKind::Use(u) = &item.kind else {
                continue;
            };
            let segs: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
            let [first, module] = segs.as_slice() else {
                continue;
            };
            if *first != "std" || !u.names.is_empty() {
                continue;
            }
            let name = u.alias.as_ref().unwrap_or(&u.path.segments[1]);
            // A module of the runtime, or one written in Kavach (`std.text`).
            let in_kavach = self
                .res
                .modules
                .iter()
                .any(|m| m.name == format!("std.{module}"));
            if !in_kavach && !MODULES.iter().any(|(m, _)| m == module) {
                self.error(
                    u.path.span,
                    Code::UnknownName,
                    match crate::library_names::module_elsewhere(module) {
                        Some(k) => format!("Kavach has no `std.{module}`: {k}"),
                        None => {
                            format!("`std.{module}` is not a standard library module (spec 14)")
                        }
                    },
                );
                continue;
            }
            if self.matrix_gone(module, u.path.span) {
                continue;
            }
            if let Some(&def) = self.decl.get(&name.span.start) {
                self.std_modules.insert(def, module.to_string());
            }
        }
    }

    /// `tasks.set_priority(p)` sets the calling thread's priority, so it
    /// is called where the code has a thread of its own: in a `spawn
    /// thread`, or in `main` outside any `spawn` or lambda (spec 9.9).
    pub(crate) fn check_own_thread(&mut self, callee: &kavach_ast::Expr, span: Span) {
        // `tasks.set_priority` comes here as the function's own name.
        let name = match &callee.kind {
            kavach_ast::ExprKind::Name(id) | kavach_ast::ExprKind::Field { name: id, .. } => id,
            _ => return,
        };
        let Some(&def) = self.res.uses.get(&name.span.start) else {
            return;
        };
        let d = &self.res.defs[def];
        let in_tasks = (d.span)
            .is_some_and(|s| self.res.modules[self.res.module_at(s.start)].name == "std.tasks");
        if d.name != "set_priority" || !in_tasks {
            return;
        }
        let own = match self.own_thread.last() {
            Some(own) => *own,
            None => self
                .ctx
                .as_ref()
                .is_some_and(|c| c.name == "main" && c.self_ty.is_none()),
        };
        if !own {
            self.error(
                span,
                Code::WrongPlace,
                "`tasks.set_priority` sets the priority of a thread of its own: call it in `main` or in a `spawn thread` block (spec 9.9)",
            );
        }
    }

    /// A call to a standard library function: `fs.read_text(path)`.
    pub(crate) fn std_call(
        &mut self,
        module_def: DefId,
        name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        let module = self.std_modules.get(&module_def)?.clone();
        // `gpu.pipeline(v, f)`: typed by its gpu fns (spec 15.3).
        if module == "gpu" && name == "pipeline" {
            return Some(self.pipeline_call(args, span));
        }
        // `gpu.run(f, n, …)`: typed by its kernel (spec 15.7).
        if module == "gpu" && name == "run" {
            return Some(self.run_call(args, span));
        }
        // `gpu.barrier()` and `gpu.group_memory<T>(n)` (spec 15.9).
        if module == "gpu" && crate::gpu_group::group_name(name) {
            return Some(self.group_call(name, generics, args, span));
        }
        // `gpu.atomic_add(xs[j], v)` and the like, in a kernel (15.7).
        if module == "gpu" && crate::gpu_kernel::ATOMICS.contains(&name) {
            return Some(self.atomic_call(name, args, span));
        }
        // `gpu.subgroup_add(x)` and its kin, in a kernel (15.8).
        if module == "gpu" && crate::gpu_subgroup::is_subgroup(name) {
            return Some(self.subgroup_call(name, args, span));
        }
        // `ai.spent_text` is the catalog's, a hook of `std.ai`.
        if module == "ai" && name != "spent_text" {
            return Some(self.ai_call(name, generics, args, span));
        }
        if module == "math"
            && let Some(t) = self.math_method(name, args, span)
        {
            return Some(t);
        }
        if self.needs_a_block(&module, name, span) {
            return Some(Ty::Error);
        }
        // Files, the network and sleeping wait (spec 6.2).
        if matches!(module.as_str(), "fs" | "net")
            || (module == "time" && (name.starts_with("sleep") || name.starts_with("every")))
        {
            self.no_wait_in_update(span, &format!("`{module}.{name}`"));
        }
        let (int, string) = (Ty::Prim(Prim::Int), Ty::Prim(Prim::String));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let with_default = |n: &str, t: &Ty| (n.to_string(), t.clone(), true);
        let json = self.builtin_ty("Json");
        // A file's details as numbers, for `fs.info` in `std/fs.kav`,
        // holds on the program's stop, for `cli.on_stop` in `std/cli.kav`
        // (decision 0088), and `std.http`'s hooks: in the catalog, for the
        // standard library only.
        let file = &self.res.modules[self.res.module_at(span.start)].name;
        let wrong = match (module.as_str(), name) {
            _ if file.starts_with("std.") => None,
            ("fs", "stat") => Some((
                Code::WrongPlace,
                "`fs.stat` is for `std.fs`: use `fs.info(path)` (spec 14.3)",
            )),
            ("cli", "stop_hold" | "stop_asked" | "stop_done" | "stop_on") => Some((
                Code::Check,
                "this is for the standard library: use `cli.on_stop(grace)` (spec 14.6)",
            )),
            // `http.file`'s file, sent by the system, and a WebSocket
            // handshake's pieces, for `std.http` (spec 14.11).
            ("net", "send_file") => Some((
                Code::Check,
                "this is for the standard library: use `http.file` (spec 14.11)",
            )),
            ("net", "websocket_accept" | "websocket_key" | "websocket_mask") => Some((
                Code::Check,
                "this is for the standard library: use `http.websocket` (spec 14.11)",
            )),
            // What `ai.spent` reads (spec 8.4).
            ("ai", "spent_text") => Some((
                Code::Check,
                "this is for the standard library: use `ai.spent()` (spec 8.4)",
            )),
            _ => None,
        };
        if let Some((code, message)) = wrong {
            self.error(span, code, message);
        }
        let catalog = self.catalog_function(&module, name);
        let (params, ret) = match (module.as_str(), name) {
            // In the catalog (decision 0168).
            _ if catalog.is_some() => catalog.expect("just checked"),
            // std.crypto's hashes (spec 14.19): no capability.
            ("crypto", _) => self.crypto_signature(name)?,
            // The rest of std.base64, std.compress and std.devices, and
            // the hooks of windows, sound, video, pictures and drawing
            // (spec 14.22, 14.27, 14.38, 14.29, 14.24), are in the
            // catalog; a name it doesn't have gets the message `crypto`'s
            // does.
            (
                "base64" | "compress" | "devices" | "window" | "audio" | "video" | "image" | "gpu",
                _,
            ) => {
                return None;
            }
            // Gamepads (spec 14.26), behind `Input`.
            ("input", _) => self.input_signature(name)?,
            // Fonts (spec 14.31): data, no capability.
            ("font", _) => self.font_signature(name)?,
            // Folders, crash reports and dialogs (spec 14.30).
            ("app", _) => self.app_signature(name)?,
            ("process", _) => self.process_signature(name)?,
            // What machine this is (spec 14.25): the basics free.
            ("system", _) => self.system_signature(name)?,
            // `std.tensor`'s product (spec 14.33), for the standard library.
            ("matrix", _) => self.matrix_signature(name, generics)?,
            ("log", _) => self.log_signature(name)?,
            ("clipboard", _) => self.clipboard_signature(name)?,
            ("cli", "parse") => return Some(self.cli_parse(generics, args, span)),
            ("json", "schema") => {
                let Some(t) = generics.first().map(|g| self.lower(g, None)) else {
                    self.error(
                        span,
                        Code::TypeMismatch,
                        "`json.schema` needs a type: `json.schema<Order>()`",
                    );
                    return Some(Ty::Error);
                };
                if let Some(why) = self.no_schema(&t) {
                    self.error(span, Code::TypeMismatch, why);
                }
                (Vec::new(), json)
            }
            ("json", "describe") => return Some(self.describe_call(args, span)),
            ("json", "decode_texts") => self.json_texts_signature(generics, span),
            ("json", "decode" | "decode_value" | "items") => {
                let Some(t) = generics.first().map(|g| self.lower(g, None)) else {
                    self.error(
                        span,
                        Code::TypeMismatch,
                        format!("`json.{name}` needs the type to read: `json.{name}<Order>(…)`"),
                    );
                    return Some(Ty::Error);
                };
                if let Some(why) = self.not_decodable(&t) {
                    self.error(span, Code::TypeMismatch, why);
                }
                self.check_decode_access(&t, span, &format!("`json.{name}`"));
                self.json_reads.push((self.current_fn, t.clone(), span));
                if crate::made_unions::holds_variants(&t) {
                    let read = self.inf.resolve_variants(&t);
                    (self.made.facts.decoded).insert((span.start, span.end), read);
                }
                let unknown = self.builtin_ty("JsonUnknown");
                // `json.items` reads a `Stream<Bytes>` (spec 2.12, 2.22).
                let bytes = Ty::Builtin("Stream", vec![Ty::Prim(Prim::Bytes)]);
                let params = if name != "decode_value" {
                    let (first, ty) = if name == "items" {
                        ("source", &bytes)
                    } else {
                        ("text", &string)
                    };
                    vec![
                        p(first, ty),
                        with_default("max_depth", &int),
                        with_default("max_bytes", &int),
                        with_default("max_fields", &int),
                        with_default("unknown", &unknown),
                    ]
                } else {
                    vec![p("value", &json), with_default("unknown", &unknown)]
                };
                let error = self.builtin_ty("JsonError");
                let t = match name {
                    "items" => Ty::Builtin("Stream", vec![t]),
                    _ => t,
                };
                (params, Ty::Result(Box::new(t), Box::new(error)))
            }
            _ => {
                // Renamed: `ask` is the AI's call (decision 0053).
                let renamed = match (module.as_str(), name) {
                    ("term", "ask" | "ask_int" | "ask_float" | "ask_secret") => {
                        Some(name.replacen("ask", "prompt", 1))
                    }
                    _ => None,
                };
                // Now list methods (decision 0135).
                let gone = crate::table_methods::now_a_method(&module, name)
                    .or_else(|| crate::std_tensor::numpy_function(&module, name))
                    .or_else(|| {
                        crate::other_names::kavach_function(&module, name).map(|k| {
                            format!("`std.{module}` has no function `{name}`: Kavach's is `{k}`")
                        })
                    });
                let (code, message) = match (renamed, gone) {
                    (Some(new), _) => (
                        Code::NotKavach,
                        format!(
                            "`term.{name}` is now `term.{new}`: `ask` is the AI's call (decision 0053)"
                        ),
                    ),
                    (None, Some(gone)) => (Code::NotKavach, gone),
                    (None, None) => (
                        Code::TypeMismatch,
                        format!("`std.{module}` has no function `{name}` (spec 14)"),
                    ),
                };
                self.error(span, code, message);
                return Some(Ty::Error);
            }
        };
        self.std_hook_place(&module, name, span);
        self.std_capability(&module, name, span);
        // Keys and passwords are secrets (8.7): std.crypto takes them, and
        // a TLS private `key`.
        let secret: Vec<bool> = params
            .iter()
            .map(|(n, ..)| {
                (module == "crypto" && crate::std_crypto::takes_secret(n))
                    || (module == "net" && n == "key")
                    // A new user's password (spec 14.25).
                    || (module == "system" && n == "text")
                    // A value for the system's secret store (spec 14.30).
                    || (module == "app" && n == "value")
            })
            .collect();
        self.args_with(
            args,
            &params,
            &secret,
            span,
            &format!("`{module}.{name}`"),
            "argument",
        );
        self.note_keys(args, &params, &secret);
        // A private key made is a secret, as if it were `-> secret Bytes`.
        if module == "crypto" && crate::std_crypto::gives_secret(name) {
            self.secret.insert((span.start, span.end));
        }
        // `math.sqrt` and friends take a `Float` or a `Float32` and give
        // the same (spec 14.5): `F` in the catalog, a float literal's
        // variable, settled by the argument.
        if module == "math" && self.inf.resolve(&ret) == Ty::Prim(Prim::Decimal) {
            self.error(
                span,
                Code::TypeMismatch, format!("`math.{name}` takes a `Float` or a `Float32`, not a `Decimal`: convert with `Float(x)`"),
            );
        }
        Some(ret)
    }

    /// A type that every program has from a standard library module
    /// written in Kavach, such as `Json` (spec 2.12).
    pub(crate) fn builtin_ty(&self, name: &str) -> Ty {
        match self.res.std_type(name) {
            Some(def) => Ty::Adt(def, Vec::new()),
            None => Ty::Error,
        }
    }
}
