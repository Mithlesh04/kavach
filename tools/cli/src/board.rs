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
        ExitCode::from(1)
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
        return Err(ExitCode::from(1));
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

/// `kavach check`: the program's errors, and for a project with a board
/// the lines its `no_heap` profile refuses (spec 10.19).
pub(crate) fn check(path: &str) -> ExitCode {
    let compiled = match crate::load(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    crate::gpu_notes(&compiled);
    match board_of(path) {
        Ok(Some(_)) => {
            if let Err(e) = kavach_pipeline::board_program(&compiled) {
                return reported(&compiled, path, e);
            }
        }
        Ok(None) => {}
        Err(code) => return code,
    }
    let shown = kavach_driver::relative_path(std::path::Path::new(path));
    eprintln!("{shown}: no errors");
    ExitCode::SUCCESS
}

/// `kavach check --format json`, after the program's own messages: for
/// a project with a board, the lines its `no_heap` profile refuses, one
/// JSON line each with the code `board` (spec 10.19, 13.6). Whether there
/// was one.
pub(crate) fn refused_json(path: &str, compiled: &kavach_driver::Compiled) -> bool {
    match kavach_driver::board::of_file(std::path::Path::new(path)) {
        Ok(Some(_)) => {}
        Ok(None) => return false,
        // A mistake in the board's settings, at its line in `kavach.toml`.
        Err(e) => {
            print!("{}", kavach_ai::unchecked_json(&e));
            return true;
        }
    }
    let Err(BoardError::NoHeap(lines)) = kavach_pipeline::board_program(compiled) else {
        return false;
    };
    for (line, why) in &lines {
        let (shown, at) = crate::native::place(compiled, path, *line);
        let code = kavach_ast::Code::Board.as_str();
        print!("{}", kavach_ai::line_json(shown, at, code, why));
    }
    !lines.is_empty()
}

/// Checks the program for the `no_heap` profile and builds it into `file`.
fn built(path: &str, file: &std::path::Path, board: &Board) -> Result<(), ExitCode> {
    let compiled = crate::project::startable(path)?;
    kavach_pipeline::build_board(&compiled, board, file).map_err(|e| reported(&compiled, path, e))
}

/// Says why a board build stopped, and gives the exit code.
fn reported(compiled: &kavach_driver::Compiled, path: &str, e: BoardError) -> ExitCode {
    match e {
        BoardError::Unsupported(u) => crate::native::unsupported(compiled, path, &u),
        BoardError::NoHeap(lines) => {
            for (line, why) in lines {
                eprintln!("error: {why}\n --> {}\n", shown_at(compiled, path, line));
            }
            ExitCode::from(1)
        }
        BoardError::Failed(e) => {
            eprintln!("error: {e}");
            ExitCode::from(3)
        }
    }
}

/// Where line `line` of the program is, as other errors show a place:
/// its file, relative to the folder the command runs in, the line, and
/// the column of the line's first character that isn't a space.
fn shown_at(compiled: &kavach_driver::Compiled, path: &str, line: u32) -> String {
    let (file, at) = crate::native::place(compiled, path, line);
    let text = compiled.src.lines().nth((line as usize).saturating_sub(1));
    let column = text.map_or(1, |t| {
        t.chars().take_while(|c| c.is_whitespace()).count() + 1
    });
    format!("{}:{at}:{column}", kavach_driver::display_path(file))
}
