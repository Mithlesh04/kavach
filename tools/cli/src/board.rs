// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build` and `kavach run` for a project whose `[build] board`
//! names a board package (spec 10.19, decision 0222): an ELF file for
//! the board, run by the board's own command, such as an emulator.

use kavach_driver::board::Board;
use kavach_pipeline::BoardError;
use std::path::PathBuf;
use std::process::ExitCode;

/// The board the project of `path` is built for: `None` for a project
/// with none, or the exit code after saying why it can't be read.
fn board_of(path: &str) -> Result<Option<Board>, ExitCode> {
    kavach_driver::board::of_file(std::path::Path::new(path)).map_err(|e| {
        eprintln!("error: {e}");
        ExitCode::from(2)
    })
}

/// `kavach build` of a project with a board; `None` when it has none.
pub(crate) fn build(path: &str, out: Option<&str>) -> Option<ExitCode> {
    let board = match board_of(path) {
        Ok(Some(board)) => board,
        Ok(None) => return None,
        Err(code) => return Some(code),
    };
    let file = out.map_or_else(|| named(path), PathBuf::from);
    Some(match built(path, &file, &board) {
        Ok(()) => {
            eprintln!("built {}", kavach_driver::relative_path(&file));
            ExitCode::SUCCESS
        }
        Err(code) => code,
    })
}

/// `kavach run` of a project with a board: built, then run by the
/// board's `run` command, whose exit code is the run's. `None` when the
/// project has no board.
pub(crate) fn run(path: &str) -> Option<ExitCode> {
    let board = match board_of(path) {
        Ok(Some(board)) => board,
        Ok(None) => return None,
        Err(code) => return Some(code),
    };
    let file = kavach_link::build_folder("kavach-board-run").join(named(path));
    let ran = std::fs::create_dir_all(file.parent()?)
        .map_err(|e| {
            eprintln!("error: {e}");
            ExitCode::from(3)
        })
        .and_then(|()| built(path, &file, &board))
        .and_then(|()| run_built(&board, &file));
    if let Some(dir) = file.parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
    Some(ran.unwrap_or_else(|code| code))
}

fn run_built(board: &Board, file: &std::path::Path) -> Result<ExitCode, ExitCode> {
    let Some(mut cmd) = board.run_command(file) else {
        eprintln!(
            "error: the board `{}` has no `run` command, so its programs can't run here: build it with `kavach build` and load it onto the board (spec 10.19)",
            board.name
        );
        return Err(ExitCode::from(2));
    };
    match cmd.status() {
        Ok(status) => Ok(ExitCode::from(
            status.code().unwrap_or(1).clamp(0, 255) as u8
        )),
        Err(e) => {
            let program = board.run.first().map_or("", String::as_str);
            eprintln!("error: can't run `{program}`, the board's `run` command: {e}");
            Err(ExitCode::from(3))
        }
    }
}

/// `<package name>.elf`, or the file's own name for a project without one.
fn named(path: &str) -> PathBuf {
    let path = std::path::Path::new(path);
    let package = kavach_driver::Config::for_file(path).map(|c| c.package.name);
    let name = match package {
        Ok(name) if !name.is_empty() => name,
        _ => path
            .file_stem()
            .map_or("program".into(), |s| s.to_string_lossy().into_owned()),
    };
    PathBuf::from(format!("{name}.elf"))
}

/// Checks the program for the `no_heap` profile and builds it into `file`.
fn built(path: &str, file: &std::path::Path, board: &Board) -> Result<(), ExitCode> {
    let compiled = crate::load(path)?;
    match kavach_pipeline::build_board(&compiled, board, file) {
        Ok(()) => Ok(()),
        Err(BoardError::Unsupported(u)) => Err(crate::native::unsupported(&compiled, path, &u)),
        Err(BoardError::NoHeap(lines)) => {
            for (line, why) in lines {
                let (shown, at) = crate::native::place(&compiled, path, line);
                eprintln!("error: {why}\n --> {shown}:{at}\n");
            }
            Err(ExitCode::from(1))
        }
        Err(BoardError::Failed(e)) => {
            eprintln!("error: {e}");
            Err(ExitCode::from(3))
        }
    }
}
