// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code (spec 10.5, 10.9, 10.10): a checked program lowered to
//! KIR, and the backend that turns it into machine code: LLVM when it
//! can, Cranelift otherwise.

use kavach_driver::Compiled;
use kavach_kir::Program;
use kavach_lower::Unsupported;
use std::path::Path;

/// `c` lowered to KIR with its passes run (`kavach_lower::lower_with`,
/// keeping the top-level functions `exports` for a library), and the
/// kernels of the `map`s that may run on the GPU written (spec 15.2):
/// what every backend builds. Or the first feature the native compiler
/// doesn't support yet.
pub fn lower(c: &Compiled, exports: &[&str]) -> Result<Program, Unsupported> {
    let mut program = kavach_lower::lower_with(c, exports)?;
    kavach_backend_wgsl::attach(&mut program);
    Ok(program)
}

/// Whether `KAVACH_BACKEND=cranelift` asks for Cranelift only (spec
/// 10.11). The one place the setting is read.
pub fn cranelift_only() -> bool {
    std::env::var("KAVACH_BACKEND").as_deref() == Ok("cranelift")
}

/// The executable `out`, built with LLVM when it can (optimized code,
/// decision 0018), otherwise with Cranelift; with Cranelift only when
/// `cranelift_only`.
pub fn build(program: &Program, out: &Path, exe: kavach_link::Exe) -> Result<(), String> {
    if !cranelift_only() {
        match kavach_backend_llvm::build(program, out, exe) {
            Ok(()) => return Ok(()),
            Err(kavach_backend_llvm::NotBuilt::Failed(e)) => return Err(e),
            Err(kavach_backend_llvm::NotBuilt::Unsupported(_)) => {}
        }
    }
    kavach_backend_cranelift::build(program, out, exe)
}

/// The shared library `out` (decision 0026), its functions `free` and
/// `last_error` named as given: LLVM-optimized when it can be, Cranelift
/// otherwise.
pub fn build_library(
    program: &Program,
    out: &Path,
    free: &str,
    last_error: &str,
) -> Result<(), String> {
    match kavach_backend_llvm::library::build_library(program, out, free, last_error) {
        Ok(()) => Ok(()),
        Err(kavach_backend_llvm::NotBuilt::Failed(e)) => Err(e),
        Err(kavach_backend_llvm::NotBuilt::Unsupported(_)) => {
            kavach_backend_cranelift::build_library(program, out, free, last_error)
        }
    }
}

/// `program` compiled by Cranelift into memory and run with `args`
/// (`kavach run --native`): its exit code.
pub fn run(program: &Program, args: &[String]) -> Result<i32, String> {
    kavach_backend_cranelift::run_with_args(program, args)
}

/// Gives the interpreter the shaders of the program's pipelines (spec
/// 15.3), which only the WGSL backend can write. Only a program the
/// checker found a `gpu.pipeline` call in pays for lowering it. Under
/// `kavach test` (`every_fn`), the pipelines of every top-level function
/// are written, as tests call them with no `main` (spec 11.5).
pub fn give_shaders(c: &Compiled, every_fn: bool) {
    if c.gpu_pipelines.is_empty() {
        return;
    }
    let names: Vec<&str> = (c.own_items().iter())
        .filter(|_| every_fn)
        .filter_map(|i| match &i.kind {
            kavach_ast::ItemKind::Fn(f) if f.name.name != "main" => Some(f.name.name.as_str()),
            _ => None,
        })
        .collect();
    // Before `attach`, which changes the pipelines' calls.
    let Ok(program) = kavach_lower::lower_with(c, &names) else {
        return;
    };
    let mut shaders = std::collections::HashMap::new();
    for (key, text) in kavach_backend_wgsl::pipeline_sources(&program) {
        let defs: Vec<usize> = key.split(' ').filter_map(|d| d.parse().ok()).collect();
        if let [v, f] = defs[..] {
            shaders.insert((v, f, kavach_backend_wgsl::deep(&key)), text);
        }
    }
    kavach_interp::give_pipelines(shaders);
}
