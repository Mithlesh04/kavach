// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A file compiled as `kavach check` compiles it, for every tool that
//! takes a path (the CLI and `kavach mcp`), so they give the same
//! messages.

use kavach_driver::Compiled;
use std::path::Path;

/// `path` compiled, as a library when `library` (spec 10.10): the
/// project's dependencies fetched when some aren't here yet, the nearest
/// `kavach.toml` read (10.4), every file of the project's `src/` compiled
/// with it (10.1), and tagged literals checked by their tags' checkers
/// (10.15). An error is a file or setting that can't be read.
pub fn compile_file(path: &str, library: bool) -> Result<Compiled, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"))?;
    let file = Path::new(path);
    let full = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    if let Some(root) = full.ancestors().find(|d| d.join("kavach.toml").is_file()) {
        kavach_driver::deps::resolve(root, true)?;
    }
    let mut options = kavach_driver::Config::for_file(file)?.options_for(file);
    options.library = library;
    let mut compiled = match kavach_driver::project_sources(file) {
        Some(sources) => kavach_driver::compile_sources(sources, options),
        None => kavach_driver::compile(&src, path, options),
    };
    if !compiled.has_errors() {
        let found = kavach_interp::check_literals(&compiled);
        compiled.messages.extend(found);
    }
    Ok(compiled)
}
