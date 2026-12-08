// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files a program reads, for `kavach run --watch` and `--hot`
//! (spec 10.5): what each `std.fs` call does to its paths, noted in
//! `kavach_runtime_core::reads`, which native code notes in too.

pub(crate) use kavach_runtime_core::reads::noted;

/// What a `std.fs` call does to its paths: `fs.read_text` and the other
/// reads note `path`; a write, a move, a copy or a removal leaves the
/// paths it changes to the program.
pub(crate) fn note(name: &str, path: &str, to: &str) {
    match name {
        "read_text" | "read_bytes" | "map_part" | "lines" | "chunks" => noted(path, false),
        "rename" | "copy" | "copy_all" | "symlink" => {
            if name == "rename" {
                noted(path, true);
            }
            noted(to, true);
        }
        "write_text" | "write_bytes" | "write_durable" | "append_text" | "remove"
        | "remove_all" => noted(path, true),
        _ => {}
    }
}
