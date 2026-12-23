// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The parts of the LLVM module outside function bodies: declarations of
//! runtime functions and intrinsics, text constants, the runtime's
//! globals, and the C `main` that starts the program (as in decision
//! 0016).

use kavach_kir::{Program, Type, encode_shapes};
use std::collections::BTreeMap;
use std::fmt::Write;

/// The LLVM type of a KIR type (`void` for `Unit`). Heap values are
/// pointers kept as 64-bit integers, as the runtime passes them.
pub(crate) fn llvm_type(t: Type) -> &'static str {
    match t {
        Type::I8 | Type::U8 => "i8",
        Type::I16 | Type::U16 => "i16",
        Type::I32 | Type::U32 | Type::Char => "i32",
        Type::F64 => "double",
        Type::F32 => "float",
        Type::Bool => "i1",
        Type::Unit => "void",
        _ => "i64",
    }
}

/// The LLVM return type of a function returning `ret`: one that can fail
/// returns its error after its value (0 when it succeeded), as in the
/// Cranelift backend.
pub(crate) fn ret_type(ret: Type, fails: bool) -> String {
    match (fails, ret) {
        (false, t) => llvm_type(t).to_string(),
        (true, Type::Unit) => "i64".to_string(),
        (true, t) => format!("{{ {}, i64 }}", llvm_type(t)),
    }
}

#[derive(Default)]
pub(crate) struct Module {
    /// Declarations by name, written once each.
    decls: BTreeMap<String, String>,
    /// Text constants, in the order they were made.
    texts: Vec<Vec<u8>>,
    /// Each embedded file's text constant and length (spec 10.16).
    blobs: Vec<(usize, usize)>,
    /// Whether each program function can fail.
    pub(crate) fails: Vec<bool>,
    /// The C name of each program function that is a C function (spec
    /// 10.7), `None` for the others.
    pub(crate) c_names: Vec<Option<String>>,
    /// For each C function ending in `...` (spec 10.7), its type as a
    /// call names it: `i32 (ptr, ...)`'s parameter part, `ptr, ...`.
    pub(crate) c_variadic: Vec<Option<String>>,
    /// Whether each program function is a closure's, which borrows its
    /// closure (`kavach_kir::borrows`).
    pub(crate) closures: Vec<bool>,
    /// How many loops are kept scalar (`scalar_loop`): each has its own
    /// loop metadata, `!100`, `!101`, ….
    scalar_loops: usize,
    /// The board's target in a board build (spec 10.19, `board.rs`).
    pub(crate) board: Option<String>,
    /// A board program's task stacks: how many, and the bytes of each.
    pub(crate) tasks: (u32, u32),
    /// A build for a debugger (`Program::debug`).
    pub(crate) debug: bool,
}

impl Module {
    /// Declares a function the code calls (runtime or intrinsic). Runtime
    /// functions that panic never return, which LLVM may rely on.
    pub(crate) fn declare(&mut self, name: &str, ret: &str, params: &[&str], never_returns: bool) {
        // `memory(none)` lets LLVM move a call past anything, a free of
        // its argument too. It is right only when the answer stays the
        // same for the whole run, or is used only as an address whose
        // loads come before the free.
        //
        // `kv_bytes_data` and `kv_bytes_count` read the `Bytes` object,
        // which a free or a change in place ends. Only the runtime writes
        // there, never generated code: so their memory is "inaccessible"
        // here, and a call that may write it (`kv_free`, `kv_rt`) stays
        // where it is beside them, while a store to a list or to a count
        // doesn't keep them in a loop. They were `memory(none)`, and
        // `head(b).len()` read the length after the free, as 0. Not
        // speculatable either: LLVM could then call them where the `Bytes`
        // may be gone. They still take 0 (`rt_bytes.rs`).
        //
        // `nomerge`: LLVM joins the ends of two panics that look alike,
        // and the joined code has neither's calls for the panic's list
        // (`call_places.rs`).
        let attrs = match (never_returns, name) {
            (true, _) => " noreturn cold nomerge",
            (_, "kv_bytes_data" | "kv_bytes_count") => {
                " memory(inaccessiblemem: read) nounwind willreturn"
            }
            // A map's `IntView` (`maps.rs`): its address is fixed while
            // the map lives, a change in place too. Only its fields are
            // used, by loads, which LLVM keeps before a free or a change.
            (_, "kv_map_int_view") => " memory(none) nounwind willreturn",
            // A number fixed for the whole run: asked once per function.
            (_, "kv_map_table_at") => " memory(none) nounwind willreturn speculatable",
            // The text of a value a debugger reads (`variables.rs`).
            (_, "kv_debug_show") => " nounwind",
            _ => "",
        };
        self.decls
            .entry(name.to_string())
            .or_insert_with(|| format!("declare {ret} @{name}({}){attrs}", params.join(", ")));
    }

    /// Defines helper function `name` (`body`, its whole definition) in
    /// the module, once.
    pub(crate) fn define(&mut self, name: &str, body: String) {
        self.decls.entry(name.to_string()).or_insert(body);
    }

    /// Whether function `name` was declared as one that never unwinds.
    pub(crate) fn never_unwinds(&self, name: &str) -> bool {
        self.decls
            .get(name)
            .is_some_and(|d| d.contains(" nounwind"))
    }

    /// A C variable (spec 10.7), declared once; a symbol declared as a C
    /// function already is used as it is.
    pub(crate) fn declare_c_variable(&mut self, name: &str) {
        self.decls
            .entry(name.to_string())
            .or_insert_with(|| format!("@{name} = external global i8"));
    }

    /// A text constant: an operand giving its address as an `i64`, and its
    /// length in bytes. A zero byte follows it, so even "" has an address.
    pub(crate) fn text(&mut self, text: &str) -> (String, usize) {
        let mut bytes = text.as_bytes().to_vec();
        bytes.push(0);
        let n = self.texts.len();
        self.texts.push(bytes);
        (format!("ptrtoint (ptr @.text{n} to i64)"), text.len())
    }

    /// Puts each embedded file's bytes in the module's constants, once.
    pub(crate) fn place_blobs(&mut self, blobs: &[std::sync::Arc<[u8]>]) {
        for b in blobs {
            let mut bytes = b.to_vec();
            bytes.push(0);
            self.blobs.push((self.texts.len(), b.len()));
            self.texts.push(bytes);
        }
    }

    /// Embedded file `i`'s address and length.
    pub(crate) fn blob(&self, i: usize) -> (String, usize) {
        let (n, len) = self.blobs[i];
        (format!("ptrtoint (ptr @.text{n} to i64)"), len)
    }

    /// The metadata for a loop LLVM must not vectorize: plain x86-64 has
    /// no vector division, and a vector `%` by a constant costs more than
    /// the scalar one it replaces (`benchmarks/everyday` stacks: 70 ms
    /// vectorized, 58 ms scalar, 2026-11-05).
    pub(crate) fn scalar_loop(&mut self) -> String {
        self.scalar_loops += 1;
        format!("!{}", 99 + self.scalar_loops)
    }

    /// The module text around the functions in `body`, with the C `main`
    /// that hands the entry function `entry` to the runtime's `kv_main`.
    pub(crate) fn finish(mut self, program: &Program, body: &str, entry: &str) -> String {
        let (path, path_len) = self.text(&program.path);
        let shapes_text = encode_shapes(&program.shapes);
        let (shapes, shapes_len) = self.text(&shapes_text);
        // What prints `main`'s error, when it can fail.
        let main_error = if program.functions[program.entry as usize].fails {
            self.declare("kv_main_error", "void", &["i64"], false);
            "@kv_main_error"
        } else {
            "null"
        };
        // Each function's name and line, for crash reports (spec 14.30).
        let names_text = kavach_runtime_native::crash_stack::names_text(&program.functions);
        let (names, names_len) = self.text(&names_text);
        self.declare(
            "kv_set_functions",
            "void",
            &["i64", "i64", "i64", "i64"],
            false,
        );
        self.declare(
            "kv_main",
            "i32",
            &["i64", "ptr", "i64", "i64", "i64", "i64", "ptr"],
            false,
        );
        // `--tracy`: Tracy's client starts first (decision 0123).
        let tracy = if program.tracy {
            self.declare("kv_tracy_start", "void", &[], false);
            "  call void @kv_tracy_start()\n"
        } else {
            ""
        };
        // A native test's scripted approvals (spec 11.8), read first.
        let approvals = if program.approvals {
            self.declare("kv_read_approvals", "void", &[], false);
            "  call void @kv_read_approvals()\n"
        } else {
            ""
        };
        // This code frees what a panicking task held (decision 0160): the
        // leak check counts it.
        self.declare("kv_set_call_places", "void", &["ptr"], false);
        let calls = crate::call_places::SYMBOL;
        let main = format!(
            "@{calls} = external constant i32\n@kv_frees_on_panic = external global i8\n\ndefine i32 @main(i32 %argc, ptr %argv) {{\n{tracy}{approvals}  store i8 1, ptr @kv_frees_on_panic\n  call void @kv_set_functions(i64 {names}, i64 {names_len}, i64 0, i64 0)\n  call void @kv_set_call_places(ptr @{calls})\n  %code = call i32 @kv_main(i64 ptrtoint (ptr @{entry} to i64), ptr {main_error}, i64 {path}, i64 {path_len}, i64 {shapes}, i64 {shapes_len}, ptr @kv_limit_slot)\n  ret i32 %code\n}}\n"
        );
        self.surround(&format!("{body}{main}"), "thread_local(localexec)")
    }

    /// The module text around a library's functions and export shims
    /// (`library.rs`): everything `finish` writes but the C `main`. Its
    /// thread-local stack limit takes the general model: the fast one an
    /// executable uses assumes the executable's own thread-local block,
    /// and a library would write into its host's.
    pub(crate) fn finish_library(self, body: &str) -> String {
        self.surround(body, "thread_local")
    }

    pub(crate) fn surround(self, body: &str, tls: &str) -> String {
        let mut out = String::new();
        let triple = match &self.board {
            Some(target) => target.as_str(),
            None if cfg!(windows) => "x86_64-pc-windows-msvc",
            None => "x86_64-unknown-linux-gnu",
        };
        let _ = writeln!(out, "target triple = \"{triple}\"\n");
        // A board's runtime has no heap: its counts are always 0.
        let place = match self.board {
            Some(_) => "internal global i64 0",
            None => "external global i64",
        };
        for global in ["kv_pool", "kv_live", "kv_free_at_exit", "kv_drops_waiting"] {
            let _ = writeln!(out, "@{global} = {place}");
        }
        // Each thread's stack limit (`func.rs`): tasks run on several
        // threads at once. The runtime sets it through `kv_limit_slot`.
        // A board's scheduler sets it when it switches tasks.
        let link = if self.board.is_some() {
            ""
        } else {
            "internal "
        };
        let _ = writeln!(out, "@kv_tls_limit = {link}{tls} global i64 0\n");
        out.push_str("define internal ptr @kv_limit_slot() {\n  ret ptr @kv_tls_limit\n}\n");
        // The `inout` values a call leaves for its caller (`inout.rs`).
        let _ = writeln!(
            out,
            "@kv_tls_inout = internal {tls} global [8 x i64] zeroinitializer\n"
        );
        for (n, bytes) in self.texts.iter().enumerate() {
            let _ = writeln!(
                out,
                "@.text{n} = private unnamed_addr constant [{} x i8] c\"{}\"",
                bytes.len(),
                escape(bytes)
            );
        }
        out.push('\n');
        for decl in self.decls.values() {
            let _ = writeln!(out, "{decl}");
        }
        out.push('\n');
        out.push_str(body);
        // The stack pointer, for the stack-overflow check (`func.rs`).
        let sp = if self.board.is_some() { "sp" } else { "rsp" };
        let _ = writeln!(out, "!0 = !{{!\"{sp}\"}}");
        // Type-based alias tags (`heap.rs`): object headers and items
        // (list items, record fields) are never the same memory.
        out.push_str("!1 = !{!\"kavach\"}\n");
        out.push_str("!2 = !{!\"header\", !1, i64 0}\n!3 = !{!2, !2, i64 0}\n");
        out.push_str("!4 = !{!\"item\", !1, i64 0}\n!5 = !{!4, !4, i64 0}\n");
        // Branch weights: the runtime path of a lookup is rare (`maps.rs`).
        out.push_str("!7 = !{!\"branch_weights\", i32 1, i32 2000}\n");
        // ... and an insert's room is rarely missing (`maps.rs`).
        out.push_str("!8 = !{!\"branch_weights\", i32 2000, i32 1}\n");
        if self.scalar_loops > 0 {
            out.push_str("!6 = !{!\"llvm.loop.vectorize.enable\", i1 false}\n");
            for n in 100..100 + self.scalar_loops {
                let _ = writeln!(out, "!{n} = distinct !{{!{n}, !6}}");
            }
        }
        out
    }
}

/// Bytes as the inside of an LLVM `c"…"` string.
pub(crate) fn escape(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes {
        if b.is_ascii_graphic() && b != b'"' && b != b'\\' || b == b' ' {
            s.push(b as char);
        } else {
            let _ = write!(s, "\\{b:02X}");
        }
    }
    s
}
