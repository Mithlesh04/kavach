// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What code for a board writes differently (spec 10.19, decision
//! 0222): the program starts at `kv_start`, which the board's start code
//! calls; the stack limit is a plain variable, as there is one thread;
//! the stack pointer is the processor's `sp`; and a panic's message is
//! written piece by piece, with no text made.

use crate::func::FnEmit;
use crate::module::Module;
use kavach_kir::{Expr, ExprKind, Program, RtOp, Type};

impl FnEmit<'_> {
    /// The stack pointer, as a 64-bit number (`stack_check`).
    pub(crate) fn stack_pointer(&mut self) -> String {
        if self.m.board.is_none() {
            self.m
                .declare("llvm.read_register.i64", "i64", &["metadata"], false);
            return self.val("call i64 @llvm.read_register.i64(metadata !0)".into());
        }
        self.m
            .declare("llvm.read_register.i32", "i32", &["metadata"], false);
        let sp = self.val("call i32 @llvm.read_register.i32(metadata !0)".into());
        self.val(format!("zext i32 {sp} to i64"))
    }

    /// `BoardBuffer(bytes)`: that many bytes in this function's frame,
    /// for as long as it runs (a list kept by value); its address.
    pub(crate) fn board_buffer(&mut self, bytes: &Expr) -> String {
        let ExprKind::Int(n) = bytes.kind else {
            panic!("a board buffer's size is known when building");
        };
        let words = (n.max(1) as u64).div_ceil(8);
        let slot = self.slot_of_type(&format!("[{words} x i64]"));
        self.val(format!("ptrtoint ptr {slot} to i64"))
    }

    /// `BoardLiteral(text)`: the address of a text literal's bytes, in
    /// the program's read-only data (text kept by value).
    pub(crate) fn board_literal(&mut self, text: &Expr) -> String {
        let ExprKind::Str(text) = &text.kind else {
            panic!("a board's literal is text");
        };
        let (ptr, _) = self.m.text(text);
        self.val(format!("add i64 {ptr}, 0"))
    }

    /// `BoardPrint(x)`: `x` printed with no line end, a text literal as
    /// it is.
    pub(crate) fn board_print(&mut self, x: &Expr) {
        match &x.kind {
            ExprKind::Str(text) => self.print_text(text),
            _ => self.print_value(x),
        }
    }

    /// A call of the board runtime's function for `op`
    /// (`runtime/bare/src/tasks.rs`): `BoardSpawn` is `kv_board_spawn`.
    /// Each argument goes as 64 bits, a float as its bits, a function
    /// (a task's starter) as its address.
    pub(crate) fn board_call(&mut self, op: RtOp, args: &[Expr], ty: Type) -> Option<String> {
        let mut name = String::from("kv");
        for c in format!("{op:?}").chars() {
            if c.is_ascii_uppercase() {
                name.push('_');
            }
            name.push(c.to_ascii_lowercase());
        }
        let mut list = Vec::new();
        for a in args {
            let v = match &a.kind {
                ExprKind::Closure { func, .. } => {
                    let f = crate::func::fn_name(*func as usize);
                    self.val(format!("ptrtoint ptr @{f} to i64"))
                }
                _ => {
                    let v = self.expr(a)?;
                    match a.ty {
                        Type::F64 => self.val(format!("bitcast double {v} to i64")),
                        Type::F32 => {
                            let bits = self.val(format!("bitcast float {v} to i32"));
                            self.val(format!("zext i32 {bits} to i64"))
                        }
                        t => self.widen(&v, t),
                    }
                }
            };
            list.push(("i64", v));
        }
        if ty == Type::Unit {
            self.call_rt(&name, "void", &list, false);
            return None;
        }
        let v = self.call_rt(&name, "i64", &list, false);
        Some(match ty {
            Type::F64 => self.val(format!("bitcast i64 {v} to double")),
            Type::F32 => {
                let bits = self.val(format!("trunc i64 {v} to i32"));
                self.val(format!("bitcast i32 {bits} to float"))
            }
            t => match crate::module::llvm_type(t) {
                "i64" => v,
                lt => self.val(format!("trunc i64 {v} to {lt}")),
            },
        })
    }

    /// `panic(message)` on a board: `panic: `, each part of the message
    /// as `print` writes it, then the place, and the program ends.
    pub(crate) fn board_panic(&mut self, message: &Expr, line: u32) {
        self.call_rt("kv_panic_start", "void", &[], false);
        let parts = match &message.kind {
            ExprKind::Format(items) => items.iter().collect(),
            _ => vec![message],
        };
        for part in parts {
            match &part.kind {
                ExprKind::Str(text) => self.print_text(text),
                _ => self.print_value(part),
            }
        }
        self.call_rt(
            "kv_panic_finish",
            "void",
            &[("i32", line.to_string())],
            true,
        );
    }
}

impl Module {
    /// The module text around the functions in `body`, with `kv_start`:
    /// it sets the stack limit from the linker script's
    /// `_kv_stack_limit`, gives the runtime the file table for panics,
    /// runs the entry function `entry`, and ends the program with 0.
    pub(crate) fn finish_board(mut self, program: &Program, body: &str, entry: &str) -> String {
        let (path, path_len) = self.text(&program.path);
        self.declare("kv_bare_files", "void", &["i64", "i64"], false);
        self.declare("kv_board_halt", "void", &["i32"], true);
        // The task stacks (`runtime/bare/src/tasks.rs`).
        let (count, size) = self.tasks;
        let bytes = count as u64 * size as u64;
        let stacks = format!(
            "@kv_task_stacks = global [{bytes} x i8] zeroinitializer, align 8\n@kv_task_count = constant i32 {count}\n@kv_task_stack_size = constant i32 {size}\n"
        );
        let start = format!(
            "{stacks}@_kv_stack_limit = external global i8\n\ndefine void @kv_start() {{\n  store i64 ptrtoint (ptr @_kv_stack_limit to i64), ptr @kv_tls_limit\n  call void @kv_bare_files(i64 {path}, i64 {path_len})\n  call void @{entry}()\n  call void @kv_board_halt(i32 0)\n  unreachable\n}}\n"
        );
        self.surround(&format!("{body}{start}"), "")
    }
}
