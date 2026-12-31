// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code (spec 10.5, 10.9): `kavach build` makes an executable
//! with LLVM when it can, Cranelift otherwise, and `kavach run --native`
//! runs the program in memory.

use crate::{env, pack};
use std::process::ExitCode;

/// The checked program at `path` lowered to KIR, or the exit code after
/// reporting why not.
pub(crate) fn lowered(
    compiled: &kavach_driver::Compiled,
    path: &str,
) -> Result<kavach_kir::Program, ExitCode> {
    let program =
        kavach_pipeline::lower(compiled, &[]).map_err(|u| unsupported(compiled, path, &u))?;
    // Every shader checked as the GPU will, so a broken one is an error
    // now, not while the program runs (spec 14.24).
    if let Some(r) = kavach_pipeline::check_shaders(&program).first() {
        let (file, line) = place(compiled, path, r.line);
        eprintln!(
            "error: the compiler wrote a GPU {} the GPU would refuse: {}
 --> {file}:{line}
help: this is a bug in Kavach; please report it",
            r.what, r.reason
        );
        return Err(ExitCode::from(3));
    }
    Ok(program)
}

/// The file and line of KIR's `line`, which counts the lines of all the
/// program's files together.
pub(crate) fn place<'a>(
    compiled: &'a kavach_driver::Compiled,
    path: &'a str,
    line: u32,
) -> (&'a str, usize) {
    compiled
        .files
        .iter()
        .rev()
        .find(|f| f.first_line <= line as usize)
        .map_or((path, line as usize), |f| {
            (f.path.as_str(), line as usize - f.first_line + 1)
        })
}

/// Reports what the native compiler doesn't support yet, where.
pub(crate) fn unsupported(
    compiled: &kavach_driver::Compiled,
    path: &str,
    u: &kavach_pipeline::Unsupported,
) -> ExitCode {
    let file = place(compiled, path, u.line);
    eprintln!(
        "error: the native compiler doesn't support {} yet
 --> {}:{}
help: run it with `kavach run {path}` (the interpreter) for now",
        u.feature, file.0, file.1
    );
    ExitCode::from(3)
}

/// The C files and libraries of the project at `root` and its
/// dependencies (spec 10.7), handed to the linker, which compiles the
/// files when it links.
pub(crate) fn c_files(root: &std::path::Path) -> Result<(), ExitCode> {
    let packages = kavach_driver::c_sources::of_project(root).map_err(|e| {
        eprintln!("error: {e}");
        ExitCode::from(1)
    })?;
    let files = packages.into_iter().map(|p| kavach_link::CFiles {
        library: p.library,
        sources: p.sources,
        defines: p.defines,
        includes: p.includes,
        flags: p.flags,
        libraries: p.libraries,
        cpp: p.cpp,
    });
    kavach_link::set_c_files(files.collect());
    Ok(())
}

/// The C functions and variables of packages' C files that `program`
/// calls or reads (spec 10.7).
pub(crate) fn c_needs(program: &kavach_kir::Program) -> (Vec<String>, Vec<String>) {
    let bundled = kavach_link::bundled_libraries();
    let mut calls: Vec<String> = (program.functions.iter())
        .filter(|f| f.external.as_ref().is_some_and(|l| bundled.contains(l)))
        .map(|f| f.name.clone())
        .collect();
    calls.sort();
    calls.dedup();
    // The C variables of the files it reads (`const` in `extern c`).
    let mut variables = Vec::new();
    for f in &program.functions {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            use kavach_kir::ExprKind::{Rt, Str};
            if let Rt(kavach_kir::RtOp::CVariable, args) = &e.kind
                && let [name, library] = &args[..]
                && let (Str(name), Str(library)) = (&name.kind, &library.kind)
                && bundled.contains(library)
                && !calls.contains(name)
            {
                variables.push(name.clone());
            }
            false
        });
    }
    variables.sort();
    variables.dedup();
    (calls, variables)
}

/// Loads the packages' C files `program` calls or reads (spec 10.7),
/// built into a shared library, so the code run in memory finds them.
fn load_c_files(program: &kavach_kir::Program) -> Result<(), String> {
    let (calls, variables) = c_needs(program);
    if calls.is_empty() && variables.is_empty() {
        return Ok(());
    }
    match kavach_link::shared_library(&calls, &variables)? {
        Some(library) => kavach_runtime_native::load_for_run(&library.to_string_lossy()),
        None => Ok(()),
    }
}

/// Whether `kavach build --tracy` was asked for.
static TRACY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `args` without `--tracy` among Kavach's own flags, before the file
/// (spec 10.5): after it, it is the program's. With it, `kavach run`
/// starts Tracy's client now, in this process, and `kavach build` makes a
/// program that does.
pub(crate) fn take_tracy(args: Vec<String>) -> Vec<String> {
    let (args, found) = take_own(args, "--tracy");
    if found {
        match args.first().map(String::as_str) {
            Some("run") => kavach_runtime_tracy::start(),
            _ => TRACY.store(true, std::sync::atomic::Ordering::Relaxed),
        }
    }
    args
}

/// `args` without `--watch-nan` among Kavach's own flags, before the
/// file (spec 5.9): with it, the program is watched for NaN.
pub(crate) fn take_watch_nan(args: Vec<String>) -> Vec<String> {
    let (args, found) = take_own(args, "--watch-nan");
    if found {
        kavach_driver::set_watch_nan();
    }
    args
}

/// `args` without `--release` among `kavach build`'s own flags, before
/// the file (spec 10.5): with it, a release build (decision 0258).
pub(crate) fn take_release(args: Vec<String>) -> Vec<String> {
    if args.first().map(String::as_str) != Some("build") {
        return args;
    }
    let (args, found) = take_own(args, "--release");
    if found {
        kavach_driver::set_release();
    }
    args
}

/// `args` without `--debug` among `kavach build`'s own flags, before the
/// file (spec 10.5): with it, a build for a debugger (decision 0322).
pub(crate) fn take_debug(args: Vec<String>) -> Vec<String> {
    if args.first().map(String::as_str) != Some("build") {
        return args;
    }
    let (args, found) = take_own(args, "--debug");
    if found {
        kavach_driver::set_debug_build();
    }
    args
}

/// `args` without `flag`, if it comes before the file or `--`, and
/// whether it did.
fn take_own(mut args: Vec<String>, flag: &str) -> (Vec<String>, bool) {
    let mine = args
        .iter()
        .position(|a| a.ends_with(".kav") || a == "--")
        .unwrap_or(args.len());
    match args[..mine].iter().position(|a| a == flag) {
        Some(at) => {
            args.remove(at);
            (args, true)
        }
        None => (args, false),
    }
}

/// `kavach build`: an executable file, named after the source file and
/// written to the current folder unless `-o` says otherwise (spec 10.9);
/// with `bundle`, an app for this system in that folder (spec 10.17).
pub(crate) fn build(
    path: &str,
    out: Option<&str>,
    compress: Option<kavach_runtime_unpack::Method>,
    bundle: bool,
) -> ExitCode {
    // A board's ELF file (spec 10.19).
    if let Some(code) = crate::board::build(path, out) {
        return code;
    }
    let compiled = match crate::project::startable(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    // What the program will say built it (spec 10.5).
    let tracy = TRACY.load(std::sync::atomic::Ordering::Relaxed);
    let mut options: Vec<String> = Vec::new();
    if tracy {
        options.push("--tracy".into());
    }
    if compiled.watch_nan {
        options.push("--watch-nan".into());
    }
    if kavach_driver::is_release() {
        options.push("--release".into());
    }
    if kavach_driver::is_debug_build() {
        options.push("--debug".into());
    }
    match compress {
        Some(kavach_runtime_unpack::Method::Deflate) => options.push("--compress".into()),
        Some(kavach_runtime_unpack::Method::Xz) => options.push("--compress=max".into()),
        None => {}
    }
    if kavach_pipeline::cranelift_only() {
        options.push("KAVACH_BACKEND=cranelift".into());
    }
    kavach_driver::set_build_options(&options);
    // The pipelines it can make, and their forms (spec 14.24.1).
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        for line in kavach_driver::pipeline_list(&compiled) {
            eprintln!("{line}");
        }
    }
    let mut program = match lowered(&compiled, path) {
        Ok(p) => p,
        Err(code) => return code,
    };
    program.tracy = tracy;
    // The app's settings, checked on every system (spec 10.5, 10.17).
    let app = kavach_pipeline::app_info(std::path::Path::new(path));
    let placed = app.and_then(|app| {
        let (out, shown) = crate::bundle::place(&app, path, out, bundle)?;
        Ok((app, out, shown))
    });
    let (app, out, shown) = match placed {
        Ok(placed) => placed,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let exe = kavach_link::Exe { app: Some(&app) };
    let built = kavach_pipeline::build(&program, &out, exe)
        .and_then(|()| env::write_beside(&out))
        .and_then(|()| host_beside(&compiled, &out));
    let packed = built.and_then(|()| compress.map(|m| pack::pack(&out, m)).transpose());
    match packed {
        Ok(sizes) => {
            eprintln!("built {}", kavach_driver::relative_path(&shown));
            if let Some(sizes) = sizes {
                eprintln!("{sizes}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(3)
        }
    }
}

/// A program that uses `std.plugin` gets its plugins' host program
/// beside it (spec 8.10), copied from beside `kavach`.
fn host_beside(compiled: &kavach_driver::Compiled, out: &std::path::Path) -> Result<(), String> {
    if !compiled.files.iter().any(|f| f.path == "std/plugin.kav") {
        return Ok(());
    }
    let from = kavach_runtime_process::plugins::host_path();
    let to = out.with_file_name(kavach_runtime_process::plugins::HOST);
    std::fs::copy(&from, &to).map_err(|e| {
        format!(
            "can't put the plugin host `{}` beside the program: {e}; build it with `cargo build -p kavach-plugin-host`",
            from.display()
        )
    })?;
    Ok(())
}

/// `kavach run --native`: KIR → Cranelift → machine code, run in memory.
pub(crate) fn native(path: &str, args: &[&str]) -> ExitCode {
    // A debug kind: its code records the error trace (spec 5.8).
    kavach_driver::set_error_trace();
    match crate::project::startable(path) {
        Ok(compiled) => match lowered(&compiled, path) {
            Ok(program) => start(path, compiled, program, args),
            Err(code) => code,
        },
        Err(code) => code,
    }
}

/// `program`, lowered from `compiled`, run in memory with these `args`.
pub(crate) fn start(
    path: &str,
    compiled: kavach_driver::Compiled,
    program: kavach_kir::Program,
    args: &[&str],
) -> ExitCode {
    let args = match crate::arguments::of(&compiled, path, args) {
        Ok(args) => args,
        Err(code) => return code,
    };
    if let Err(e) = load_c_files(&program) {
        eprintln!("error: {e}");
        return ExitCode::from(3);
    }
    // A child of `kavach run --hot --native` (spec 10.5).
    if let Some(file) = crate::hot_native::child() {
        return crate::hot_native::run(path, compiled, program, &args, c_needs, file);
    }
    match kavach_pipeline::run(&program, &args) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            eprintln!("error: native code generation failed: {e}");
            ExitCode::from(3)
        }
    }
}
