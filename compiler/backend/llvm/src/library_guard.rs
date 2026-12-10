// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The exported C function of a library function that can fail (spec
//! 10.10, decision 0221): its error as a code, and a panic in it as
//! `<PACKAGE>_PANICKED` (-1) instead of the end of the process.
//!
//! The export keeps its arguments, and room for the result, in a record
//! on its stack, and runs a body function through the runtime's
//! `kv_lib_guard`, which catches the panic as a task's start does. The
//! body reads the arguments, turns C text into Kavach text, calls the
//! Kavach function and writes its value and error back. A panic thus
//! unwinds through Kavach's frames only, never through the C caller's.

use crate::library::{c_params, is_text, text_in};
use crate::module::{Module, llvm_type, ret_type};
use kavach_kir::{Program, Type};
use std::fmt::Write;

/// The export `name` of program function `i`, which can fail, whose
/// records C passes as `shape` says.
pub(crate) fn guarded(
    m: &mut Module,
    program: &Program,
    (i, name, shape): (usize, &str, &str),
    enter: &str,
) -> String {
    let f = &program.functions[i];
    let params: Vec<Type> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
    // The record: the arguments, the value (when there is one), the error.
    let mut fields: Vec<&str> = params.iter().map(|t| llvm_type(*t)).collect();
    let has_value = f.ret != Type::Unit;
    if has_value {
        fields.push(llvm_type(f.ret));
    }
    fields.push("i64");
    let env = format!("{{ {} }}", fields.join(", "));
    let (value_at, error_at) = (params.len(), fields.len() - 1);
    let mut out = body(m, program, i, name, &env, &params, value_at, error_at);
    let (mut sig, prologue, _) = c_params(&params, shape);
    if has_value {
        sig.push("i64 %at".to_string());
    }
    let _ = writeln!(out, "define dso_local i32 @{name}({}) {{", sig.join(", "));
    let _ = writeln!(out, "  {enter}\n{prologue}");
    let _ = writeln!(out, "  %env = alloca {env}");
    for (k, t) in params.iter().enumerate() {
        let _ = writeln!(
            out,
            "  %s{k} = getelementptr inbounds {env}, ptr %env, i32 0, i32 {k}"
        );
        let _ = writeln!(out, "  store {} %a{k}, ptr %s{k}", llvm_type(*t));
    }
    m.declare("kv_lib_guard", "i32", &["ptr", "ptr"], false);
    m.declare("kv_lib_error", "i64", &["i64"], false);
    let _ = writeln!(
        out,
        "  %panicked = call i32 @kv_lib_guard(ptr @{name}.body, ptr %env)"
    );
    let _ = writeln!(out, "  %caught = icmp ne i32 %panicked, 0");
    let _ = writeln!(out, "  br i1 %caught, label %panic, label %went");
    let _ = writeln!(out, "panic:\n  call void @kv_lib_leave()\n  ret i32 -1");
    let _ = writeln!(out, "went:");
    let _ = writeln!(
        out,
        "  %ep = getelementptr inbounds {env}, ptr %env, i32 0, i32 {error_at}"
    );
    let _ = writeln!(out, "  %err = load i64, ptr %ep");
    let _ = writeln!(out, "  %bad = icmp ne i64 %err, 0");
    let _ = writeln!(out, "  br i1 %bad, label %failed, label %ok");
    let _ = writeln!(out, "failed:");
    let _ = writeln!(out, "  %code = call i64 @kv_lib_error(i64 %err)");
    let _ = writeln!(out, "  %code32 = trunc i64 %code to i32");
    let _ = writeln!(out, "  call void @kv_lib_leave()\n  ret i32 %code32");
    let _ = writeln!(out, "ok:");
    if has_value {
        let t = llvm_type(f.ret);
        let _ = writeln!(
            out,
            "  %vp = getelementptr inbounds {env}, ptr %env, i32 0, i32 {value_at}"
        );
        let _ = writeln!(out, "  %val = load {t}, ptr %vp");
        let mut value = "%val";
        if is_text(program, f.ret) {
            m.declare("kv_lib_text_out", "i64", &["i64"], false);
            let _ = writeln!(out, "  %text = call i64 @kv_lib_text_out(i64 %val)");
            value = "%text";
        }
        // The value goes where `at` points, unless it is null; text
        // nobody takes is freed.
        m.declare("kv_lib_free", "void", &["i64"], false);
        let _ = writeln!(out, "  %want = icmp ne i64 %at, 0");
        let _ = writeln!(out, "  br i1 %want, label %store, label %skip");
        let _ = writeln!(out, "store:\n  %slot = inttoptr i64 %at to ptr");
        let _ = writeln!(out, "  store {t} {value}, ptr %slot\n  br label %done");
        let _ = writeln!(out, "skip:");
        if is_text(program, f.ret) {
            let _ = writeln!(out, "  call void @kv_lib_free(i64 {value})");
        }
        let _ = writeln!(out, "  br label %done\ndone:");
    }
    let _ = writeln!(out, "  call void @kv_lib_leave()\n  ret i32 0\n}}\n");
    out
}

/// `@<name>.body(env)`: the call itself, reading its arguments from the
/// record `env` and writing the value and the error back into it.
#[allow(clippy::too_many_arguments)]
fn body(
    m: &mut Module,
    program: &Program,
    i: usize,
    name: &str,
    env: &str,
    params: &[Type],
    value_at: usize,
    error_at: usize,
) -> String {
    let f = &program.functions[i];
    let mut out = String::new();
    let _ = writeln!(
        out,
        "define internal void @{name}.body(ptr %env) uwtable {{"
    );
    for (k, t) in params.iter().enumerate() {
        let _ = writeln!(
            out,
            "  %s{k} = getelementptr inbounds {env}, ptr %env, i32 0, i32 {k}"
        );
        let _ = writeln!(out, "  %a{k} = load {}, ptr %s{k}", llvm_type(*t));
    }
    let args = text_in(m, program, params, &mut out, "%a");
    let inner = ret_type(f.ret, true);
    let _ = writeln!(out, "  %r = call {inner} @kv_fn_{i}({})", args.join(", "));
    let _ = writeln!(
        out,
        "  %ep = getelementptr inbounds {env}, ptr %env, i32 0, i32 {error_at}"
    );
    if f.ret == Type::Unit {
        let _ = writeln!(out, "  store i64 %r, ptr %ep");
    } else {
        let t = llvm_type(f.ret);
        let _ = writeln!(out, "  %val = extractvalue {inner} %r, 0");
        let _ = writeln!(out, "  %err = extractvalue {inner} %r, 1");
        let _ = writeln!(
            out,
            "  %vp = getelementptr inbounds {env}, ptr %env, i32 0, i32 {value_at}"
        );
        let _ = writeln!(out, "  store {t} %val, ptr %vp\n  store i64 %err, ptr %ep");
    }
    let _ = writeln!(out, "  ret void\n}}\n");
    out
}
