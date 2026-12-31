// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The whole compiler pipeline behind one API (decision 0166): the
//! program's settings from `kavach.toml`, its files, the front end
//! (`kavach-driver`), the checkers of tagged literals and models (run by
//! the interpreter), lowering and the passes (`kavach-lower`), and the
//! choice of backend. The CLI, the language server, the AI tools and the
//! test harnesses call this instead of putting the steps together
//! themselves, so each of them checks and builds a program the same way.

mod app;
mod board;
mod native;

pub use app::app_info;
pub use board::{BoardError, board_program, build_board};
pub use kavach_backend_cranelift::Change;
pub use kavach_backend_wgsl::check as check_shaders;
pub use kavach_lower::{Library, Unsupported, given_name, library};
pub use native::{build, build_library, cranelift_only, give_shaders, lower, run, run_hot};

use kavach_driver::{Compiled, Config, Options, Part, Source};
use std::path::Path;

/// The settings `path` is compiled with: its nearest `kavach.toml`'s
/// (spec 10.4), or the defaults without one. An error is a `kavach.toml`
/// that can't be read.
pub fn options(path: &Path) -> Result<Options, String> {
    Ok(Config::for_file(path)?.options())
}

/// `path` checked as `kavach check` checks it, as a library when
/// `library` (spec 10.10): the project's dependencies fetched when some
/// aren't here yet (10.12), its `kavach.toml` read (10.4), and the whole
/// program checked (`check`). An error is a file or setting that can't be
/// read, or an app setting that is wrong (spec 10.17).
pub fn check_file(path: &str, library: bool) -> Result<Compiled, String> {
    check_file_with(path, library, "")
}

/// As `check_file`, with the project's stories when `path` is its main file
/// or its root (spec 11.8): the program `kavach test` runs.
pub fn check_tests(path: &str) -> Result<Compiled, String> {
    check_part(path, Part::Tests, "")
}

/// As `check_file`, with `extra` added at the end of `path`'s text: a
/// library's JSON wrappers (decision 0221), so the file's own lines keep
/// their numbers.
pub fn check_file_with(path: &str, library: bool, extra: &str) -> Result<Compiled, String> {
    let part = match library {
        true => Part::Library,
        false => Part::Program,
    };
    check_part(path, part, extra)
}

fn check_part(path: &str, part: Part, extra: &str) -> Result<Compiled, String> {
    let file = Path::new(path);
    // First, as a wrong `[layout]` is why the file isn't there (spec 10.3).
    Config::for_file(file)?;
    let src = std::fs::read_to_string(path).map_err(|e| unread(path, &e))?;
    let src = format!("{src}{extra}");
    let full = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    if let Some(root) = full.ancestors().find(|d| d.join("kavach.toml").is_file()) {
        kavach_driver::deps::resolve(root, true)?;
    }
    let mut options = options(file)?;
    options.library |= part == Part::Library;
    app_info(file)?;
    let mut sources =
        kavach_driver::sources_for(file, part).unwrap_or_else(|| vec![Source::single(path, &src)]);
    if !extra.is_empty() {
        sources[0].text = src;
    }
    Ok(check_sources(sources, options))
}

/// The program `path` belongs to, checked with `options` as
/// `check_sources` checks it: every file of its project's source folder (spec
/// 10.1), or `path` alone with the text `src`.
pub fn check(path: &Path, src: &str, options: Options) -> Compiled {
    let sources = kavach_driver::project_sources(path)
        .unwrap_or_else(|| vec![Source::single(&path.to_string_lossy(), src)]);
    check_sources(sources, options)
}

/// A program's files checked together, the entry file first: the front
/// end, then, when it found no error, each tagged literal checked by its
/// tag's checker and each model by its provider (spec 10.15, 8.4), which
/// run Kavach code in the interpreter.
pub fn check_sources(sources: Vec<Source>, options: Options) -> Compiled {
    let mut compiled = kavach_driver::compile_sources(sources, options);
    if !compiled.has_errors() {
        let found = kavach_interp::check_literals(&compiled);
        compiled.messages.extend(found);
    }
    compiled
}

/// Why the file at `path` can't be read, with the file that was meant when
/// its name lacks `.kav`.
fn unread(path: &str, e: &std::io::Error) -> String {
    let at = std::path::Path::new(path);
    let with_ending = format!("{path}.kav");
    if at.is_dir() {
        format!(
            "`{path}` is a folder: give a file, or run the command in the project's folder with no file (spec 10.5)"
        )
    } else if e.kind() == std::io::ErrorKind::NotFound {
        match std::path::Path::new(&with_ending).is_file() {
            true => format!("there is no file `{path}`; did you mean `{with_ending}`?"),
            false => format!("there is no file `{path}`"),
        }
    } else {
        format!("can't read {path}: {e}")
    }
}
