// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program built for a board (spec 10.19, decision 0222): KIR → LLVM IR
//! for the board's target → `opt` → `llc` → an object, linked with the
//! board's C files and `runtime/bare` by `rust-lld`, with the board's
//! linker script, into an ELF file. Nothing of the host's: no system
//! linker, no C library, no `runtime/native`.

use crate::{run, tools};
use kavach_kir::Program;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What `[board]` and the board package's C files give a build.
pub struct Board {
    /// LLVM's name for the processor family: `thumbv7m-none-eabi`.
    pub target: String,
    /// The exact processor: `cortex-m3`.
    pub cpu: String,
    pub linker_script: PathBuf,
    /// The C files to compile, with their defines and include folders.
    pub c: Vec<CFile>,
    /// The task stacks a program that spawns has: how many, and the
    /// bytes of each (`[build] tasks`, `task_stack`).
    pub tasks: (u32, u32),
}

pub struct CFile {
    pub source: PathBuf,
    pub defines: Vec<String>,
    pub includes: Vec<PathBuf>,
}

/// The whole program as LLVM IR text for `target`.
pub fn emit(program: &Program, target: &str, tasks: (u32, u32)) -> String {
    let (mut m, body) = crate::emit_body(program, Some(target));
    let spawns = program.functions.iter().any(|f| {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            matches!(
                e.kind,
                kavach_kir::ExprKind::Rt(kavach_kir::RtOp::BoardSpawn, _)
            )
        })
    });
    m.tasks = if spawns { tasks } else { (0, 0) };
    m.finish_board(
        program,
        &body,
        &crate::func::fn_name(program.entry as usize),
    )
}

/// Compiles `program` for `board` and writes the ELF file `out`.
pub fn build(program: &Program, out: &Path, board: &Board) -> Result<(), String> {
    if let Some(what) = crate::check::unsupported(program) {
        return Err(format!("a board build doesn't support {what} yet"));
    }
    let bin =
        tools().ok_or("a board build needs LLVM's tools (`rustup component add llvm-tools`)")?;
    let runtime = runtime(&board.target)?;
    let ir = emit(program, &board.target, board.tasks);
    if std::env::var_os("KAVACH_LLVM_IR").is_some() {
        eprintln!("{ir}");
    }
    let dir = kavach_link::build_folder("kavach-board");
    let built = compile(&bin, &dir, &ir, out, board, &runtime);
    let _ = std::fs::remove_dir_all(&dir);
    built
}

fn compile(
    bin: &Path,
    dir: &Path,
    ir: &str,
    out: &Path,
    board: &Board,
    runtime: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (ll, bc, object) = (
        dir.join("program.ll"),
        dir.join("program.bc"),
        dir.join("program.o"),
    );
    std::fs::write(&ll, ir).map_err(|e| e.to_string())?;
    run(Command::new(bin.join("opt"))
        .arg("-O3")
        .arg(&ll)
        .arg("-o")
        .arg(&bc))?;
    let mut llc = Command::new(bin.join("llc"));
    llc.args(["-O3", "-filetype=obj", "-relocation-model=static"]);
    llc.arg(format!("-mcpu={}", board.cpu));
    run(llc.arg(&bc).arg("-o").arg(&object))?;
    let mut objects = vec![object];
    for (n, c) in board.c.iter().enumerate() {
        objects.push(c_object(dir, n, c, board)?);
    }
    let mut link = linker(bin);
    link.arg("-T").arg(&board.linker_script);
    link.args(["--gc-sections", "-o"]).arg(out);
    link.args(&objects).arg(runtime);
    run(&mut link)
}

/// One of the board's C files, compiled for its processor with
/// `clang` (`KAVACH_BOARD_CC` names another).
fn c_object(dir: &Path, n: usize, c: &CFile, board: &Board) -> Result<PathBuf, String> {
    let cc = std::env::var("KAVACH_BOARD_CC").unwrap_or_else(|_| "clang".into());
    let object = dir.join(format!("c{n}.o"));
    let mut cmd = Command::new(&cc);
    cmd.arg(format!("--target={}", board.target));
    cmd.arg(format!("-mcpu={}", board.cpu));
    cmd.args([
        "-O2",
        "-ffreestanding",
        "-fno-common",
        "-ffunction-sections",
        "-c",
    ]);
    cmd.args(c.defines.iter().map(|d| format!("-D{d}")));
    cmd.args(c.includes.iter().map(|i| format!("-I{}", i.display())));
    cmd.arg(&c.source).arg("-o").arg(&object);
    run(&mut cmd).map_err(
        |e| match e.contains("No such file") || e.contains("not found") {
            true => format!(
                "a board's C files need `clang`, which can compile for {}: {e}",
                board.target
            ),
            false => e,
        },
    )?;
    Ok(object)
}

/// `rust-lld` in its GNU form, from the toolchain `llc` belongs to, or
/// the linker `KAVACH_BOARD_LD` names.
fn linker(bin: &Path) -> Command {
    if let Ok(ld) = std::env::var("KAVACH_BOARD_LD") {
        return Command::new(ld);
    }
    let mut cmd = Command::new(bin.join(format!("rust-lld{}", std::env::consts::EXE_SUFFIX)));
    cmd.args(["-flavor", "gnu"]);
    cmd
}

/// `runtime/bare` built for `target`: `KAVACH_BARE_RUNTIME`, or
/// `<target>/` in an installed Kavach's `lib/`, or a cargo build folder's
/// `<target>/release/` beside the `kavach` executable's.
fn runtime(target: &str) -> Result<PathBuf, String> {
    const FILE: &str = "libkavach_runtime_bare.a";
    if let Some(path) = std::env::var_os("KAVACH_BARE_RUNTIME") {
        return Ok(PathBuf::from(path));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("the kavach executable has no folder")?;
    let places = [
        dir.join("lib").join(target).join(FILE),
        dir.join("..").join("lib").join(target).join(FILE),
        dir.join("..").join(target).join("release").join(FILE),
    ];
    places.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        format!(
            "can't find Kavach's board runtime for {target}; build it with `cargo rustc -p kavach-runtime-bare --release --target {target} --crate-type staticlib`, or set KAVACH_BARE_RUNTIME"
        )
    })
}
