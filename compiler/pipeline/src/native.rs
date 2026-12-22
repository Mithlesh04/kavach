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
    // A library's panic shows its own place only (spec 5.6).
    if !exports.is_empty() {
        program.forget_inlined();
    }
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
            Err(kavach_backend_llvm::NotBuilt::NoTools) => no_tools(),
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
    if cranelift_only() {
        return kavach_backend_cranelift::build_library(program, out, free, last_error);
    }
    match kavach_backend_llvm::library::build_library(program, out, free, last_error) {
        Ok(()) => Ok(()),
        Err(kavach_backend_llvm::NotBuilt::Failed(e)) => Err(e),
        Err(kavach_backend_llvm::NotBuilt::Unsupported(_)) => {
            kavach_backend_cranelift::build_library(program, out, free, last_error)
        }
        Err(kavach_backend_llvm::NotBuilt::NoTools) => {
            no_tools();
            kavach_backend_cranelift::build_library(program, out, free, last_error)
        }
    }
}

/// The note `kavach build` gives when LLVM's tools are missing, before
/// Cranelift builds the program (spec 10.5).
fn no_tools() {
    eprintln!(
        "note: LLVM's tools aren't installed (`rustup component add llvm-tools`), so Cranelift builds this, less optimized"
    );
}

/// `program` compiled by Cranelift into memory and run with `args`
/// (`kavach run --native`): its exit code.
pub fn run(program: &Program, args: &[String]) -> Result<i32, String> {
    kavach_backend_cranelift::run_with_args(program, args)
}

/// `run`, swapping in each change `changes` gives while it runs
/// (`kavach run --hot --native`, spec 10.5).
pub fn run_hot(
    program: &Program,
    args: &[String],
    changes: std::sync::mpsc::Receiver<kavach_backend_cranelift::Change>,
) -> Result<i32, String> {
    kavach_backend_cranelift::run_hot(program, args, changes)
}

/// Gives the interpreter the shaders of the program's pipelines (spec
/// 15.3), which only the WGSL backend can write. Only a program the
/// checker found a `gpu.pipeline` call in pays for lowering it. Under
/// `kavach test` (`every_fn`), every pipeline the checker found is
/// written, wherever it is made: tests call functions with no `main`, and
/// `test` blocks and methods make pipelines too (spec 11.5).
pub fn give_shaders(c: &Compiled, every_fn: bool) {
    if c.gpu_pipelines.is_empty() {
        return;
    }
    // Before `attach`, which changes the pipelines' calls.
    let lowered = if every_fn {
        kavach_lower::lower_with_pipelines(c)
    } else {
        kavach_lower::lower(c)
    };
    let Ok(mut program) = lowered else {
        return;
    };
    // The interpreter knows no inlined lines.
    program.forget_inlined();
    let mut shaders = std::collections::HashMap::new();
    for (key, text) in kavach_backend_wgsl::pipeline_sources(&program) {
        let defs: Vec<usize> = key.split(' ').filter_map(|d| d.parse().ok()).collect();
        if let [v, f] = defs[..] {
            shaders.insert((v, f, kavach_backend_wgsl::options(&key)), text);
        }
    }
    kavach_interp::give_pipelines(shaders);
}
