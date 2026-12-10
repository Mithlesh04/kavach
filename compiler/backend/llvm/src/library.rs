// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A shared library from LLVM-optimized code (decision 0026): the same
//! export shims the Cranelift backend builds — `kv_lib_enter_ahead`, text in
//! and out, errors as return codes, `kv_lib_leave` — written as LLVM IR
//! around the optimized functions, then linked as the Cranelift path
//! links its object. Records C passes by value come and go as the
//! export's descriptor says (`c_abi::export_descriptor`, decision 0228).

use crate::module::{Module, llvm_type};
use crate::{NotBuilt, c_libraries, run, tools};
use kavach_kir::c_abi::Part;
use kavach_kir::{Program, Shape, Type, encode_shapes, type_code};
use std::fmt::Write;
use std::path::Path;
use std::process::Command;

/// Compiles `program` and writes the shared library `out`, as
/// `kavach_backend_cranelift::build_library` does, but through LLVM.
pub fn build_library(
    program: &Program,
    out: &Path,
    free_name: &str,
    last_error_name: &str,
) -> Result<(), NotBuilt> {
    if let Some(what) = crate::check::unsupported(program) {
        return Err(NotBuilt::Unsupported(what));
    }
    let bin = tools().ok_or_else(|| {
        NotBuilt::Unsupported("LLVM's tools (`rustup component add llvm-tools`)".into())
    })?;
    let (mut m, body) = crate::emit_body(program, None);
    let (path, path_len) = m.text(&program.path);
    let shapes_text = encode_shapes(&program.shapes);
    let (shapes, shapes_len) = m.text(&shapes_text);
    // Calls compute at the same time, each thread with its own stack
    // limit (`module.rs`), until their first effect (decision 0035).
    m.declare(
        "kv_lib_enter_ahead",
        "void",
        &["i64", "i64", "i64", "i64", "ptr"],
        false,
    );
    m.declare("kv_lib_leave", "void", &[], false);
    let mut shims = String::new();
    let enter = format!(
        "call void @kv_lib_enter_ahead(i64 {path}, i64 {path_len}, i64 {shapes}, i64 {shapes_len}, ptr @kv_limit_slot)"
    );
    for (id, name, shape) in &program.exports {
        shims.push_str(&shim(&mut m, program, (*id as usize, name, shape), &enter));
    }
    m.declare("kv_lib_free", "void", &["i64"], false);
    m.declare("kv_lib_last_error", "i64", &[], false);
    let _ = writeln!(
        shims,
        "define dso_local void @{free_name}(i64 %p) {{\n  call void @kv_lib_free(i64 %p)\n  ret void\n}}\n"
    );
    let _ = writeln!(
        shims,
        "define dso_local i64 @{last_error_name}() {{\n  %r = call i64 @kv_lib_last_error()\n  ret i64 %r\n}}\n"
    );
    let ir = m.finish_library(&format!("{body}{shims}"));
    if std::env::var_os("KAVACH_LLVM_IR").is_some() {
        eprintln!("{ir}");
    }
    let ir = crate::debug::attach(&ir, program);
    let dir = kavach_link::build_folder("kavach-llvm-lib");
    let built = compile(&bin, &dir, &ir, out, program, free_name, last_error_name);
    let _ = std::fs::remove_dir_all(&dir);
    built.map_err(NotBuilt::Failed)
}

/// Whether `t` is text, which crosses as C text (spec 10.10).
pub(crate) fn is_text(program: &Program, t: Type) -> bool {
    matches!(t, Type::Ref(id) if program.shapes.get(id as usize) == Some(&Shape::Str))
}

/// The exported C function `name` in front of program function `i`:
/// the runtime setup and text conversions. One that can fail gives its
/// errors, and its panics, as codes (`library_guard.rs`).
fn shim(m: &mut Module, program: &Program, export: (usize, &str, &str), enter: &str) -> String {
    let (i, name, shape) = export;
    let f = &program.functions[i];
    if f.fails {
        return crate::library_guard::guarded(m, program, export, enter);
    }
    let params: Vec<Type> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
    let (sig, prologue, parts) = c_params(&params, shape);
    let mut out = String::new();
    let mut ret = llvm_type(f.ret).to_string();
    if !parts.is_empty() {
        ret = part_types(&parts);
    }
    let _ = writeln!(out, "define dso_local {ret} @{name}({}) {{", sig.join(", "));
    let _ = writeln!(out, "  {enter}\n{prologue}");
    let args = text_in(m, program, &params, &mut out, "%a");
    let call = format!("call {} @kv_fn_{i}({})", llvm_type(f.ret), args.join(", "));
    if !parts.is_empty() {
        // The record, read back in parts from the memory it was written to.
        let _ = writeln!(out, "  {call}");
        let mut value = "undef".to_string();
        for (k, (p, offset)) in Part::offsets(&parts).into_iter().enumerate() {
            let t = llvm_type(p.ty());
            let _ = writeln!(
                out,
                "  %q{k} = getelementptr inbounds i8, ptr %m, i64 {offset}\n  %v{k} = load {t}, ptr %q{k}, align 1"
            );
            if parts.len() == 1 {
                value = format!("%v{k}");
            } else {
                let _ = writeln!(out, "  %r{k} = insertvalue {ret} {value}, {t} %v{k}, {k}");
                value = format!("%r{k}");
            }
        }
        let _ = writeln!(
            out,
            "  call void @kv_lib_leave()\n  ret {ret} {value}\n}}\n"
        );
        return out;
    }
    if f.ret == Type::Unit {
        let _ = writeln!(
            out,
            "  {call}\n  call void @kv_lib_leave()\n  ret void\n}}\n"
        );
        return out;
    }
    let _ = writeln!(out, "  %val = {call}");
    let mut value = "%val";
    if is_text(program, f.ret) {
        m.declare("kv_lib_text_out", "i64", &["i64"], false);
        let _ = writeln!(out, "  %text = call i64 @kv_lib_text_out(i64 %val)");
        value = "%text";
    }
    let _ = writeln!(
        out,
        "  call void @kv_lib_leave()\n  ret {ret} {value}\n}}\n"
    );
    out
}

/// The LLVM type of a record given back in `parts`.
fn part_types(parts: &[Part]) -> String {
    let types: Vec<&str> = parts.iter().map(|p| llvm_type(p.ty())).collect();
    match types.as_slice() {
        [one] => one.to_string(),
        _ => format!("{{ {} }}", types.join(", ")),
    }
}

/// An export's C parameters, as its descriptor `shape` says
/// (`c_abi::export_descriptor`); the lines that make each parameter
/// `%a<k>` of the Kavach function from them; and the parts of the record
/// it gives back, from the memory `%m`.
pub(crate) fn c_params(params: &[Type], shape: &str) -> (Vec<String>, String, Vec<Part>) {
    let (mut sig, mut lines) = (Vec::new(), String::new());
    let (result, words) = shape.split_once('|').unwrap_or(("n", ""));
    let words: Vec<&str> = words.split(',').filter(|w| !w.is_empty()).collect();
    for (k, t) in params.iter().enumerate() {
        let w = words.get(k).copied().unwrap_or("n");
        let size = &w[1..];
        match &w[..1] {
            "m" => {
                let _ = writeln!(
                    lines,
                    "  %m = alloca [{size} x i8], align 16\n  %a{k} = ptrtoint ptr %m to i64"
                );
            }
            kind @ ("s" | "h") => {
                let how = if kind == "s" { "byval" } else { "sret" };
                sig.push(format!("ptr {how}([{size} x i8]) align 8 %p{k}"));
                let _ = writeln!(lines, "  %a{k} = ptrtoint ptr %p{k} to i64");
            }
            _ => sig.push(format!("{} %a{k}", llvm_type(*t))),
        }
    }
    let parts = result.chars().filter_map(Part::from_letter).collect();
    (sig, lines, parts)
}

/// Each parameter `{from}k` as the Kavach function takes it, typed: C
/// text becomes a new Kavach text, which the function owns.
pub(crate) fn text_in(
    m: &mut Module,
    program: &Program,
    params: &[Type],
    out: &mut String,
    from: &str,
) -> Vec<String> {
    m.declare("kv_lib_text_in", "i64", &["i64", "i64"], false);
    let mut args = Vec::new();
    for (k, t) in params.iter().enumerate() {
        if is_text(program, *t) {
            let code = type_code(*t);
            let _ = writeln!(
                out,
                "  %t{k} = call i64 @kv_lib_text_in(i64 {from}{k}, i64 {code})"
            );
            args.push(format!("i64 %t{k}"));
        } else {
            args.push(format!("{} {from}{k}", llvm_type(*t)));
        }
    }
    args
}

/// Optimizes, compiles and links the shared library.
#[allow(clippy::too_many_arguments)]
fn compile(
    bin: &Path,
    dir: &Path,
    ir: &str,
    out: &Path,
    program: &Program,
    free_name: &str,
    last_error_name: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (ll, bc) = (dir.join("library.ll"), dir.join("library.bc"));
    let object = dir.join(if cfg!(windows) {
        "library.obj"
    } else {
        "library.o"
    });
    std::fs::write(&ll, ir).map_err(|e| e.to_string())?;
    run(Command::new(bin.join("opt"))
        .arg("-O3")
        .arg(&ll)
        .arg("-o")
        .arg(&bc))?;
    let mut llc = Command::new(bin.join("llc"));
    llc.args(["-O3", "-filetype=obj"]);
    if !cfg!(windows) {
        // A shared library on Linux and macOS is position-independent.
        llc.arg("-relocation-model=pic");
    }
    run(llc.arg(&bc).arg("-o").arg(&object))?;
    let mut names: Vec<&str> = (program.exports.iter())
        .map(|(_, n, _)| n.as_str())
        .collect();
    names.push(free_name);
    names.push(last_error_name);
    kavach_link::link_library(&object, out, &names, &c_libraries(program))
}
