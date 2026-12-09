// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The symbol file beside every program and library `kavach build` links
//! (spec 10.5, decision 0213), which profilers and debuggers read for the
//! names and lines of the code: `game.pdb` on Windows, `game.debug` on
//! Linux. The executable keeps only the symbol file's name, so it is as
//! small as before. macOS adds nothing yet.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The symbol file of the program or library `out`: `game.exe`'s
/// `game.pdb` on Windows, `game`'s `game.debug` elsewhere.
pub(crate) fn symbol_file(out: &Path) -> PathBuf {
    if cfg!(windows) {
        return out.with_extension("pdb");
    }
    let mut name = out.as_os_str().to_owned();
    name.push(".debug");
    PathBuf::from(name)
}

/// The MSVC linker's options for the PDB beside `out`. `/DEBUG` would
/// also link incrementally and keep unused and duplicate code, which made
/// programs larger: those stay as they were without it.
pub(crate) fn windows_options(out: &Path) -> Vec<String> {
    let pdb = symbol_file(out);
    vec![
        "/DEBUG".into(),
        format!("/PDB:{}", pdb.display()),
        "/OPT:REF".into(),
        "/OPT:ICF".into(),
        "/INCREMENTAL:NO".into(),
    ]
}

/// On Linux, after linking: `out`'s debug information and symbols go to
/// its symbol file, and `out` keeps none, as with `-s`, but a link to it
/// (`.gnu_debuglink`), which gdb and perf follow.
pub(crate) fn split(out: &Path) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    let debug = symbol_file(out);
    objcopy(
        Command::new("objcopy")
            .arg("--only-keep-debug")
            .arg(out)
            .arg(&debug),
    )?;
    let mut link = std::ffi::OsString::from("--add-gnu-debuglink=");
    link.push(&debug);
    objcopy(
        Command::new("objcopy")
            .arg("--strip-all")
            .arg(link)
            .arg(out),
    )
}

fn objcopy(cmd: &mut Command) -> Result<(), String> {
    let output = cmd.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "can't find `objcopy`, which writes the program's symbol file; install binutils: sudo apt install binutils (Debian, Ubuntu) or sudo dnf install binutils (Fedora)".to_string(),
        _ => format!("can't run `objcopy`: {e}"),
    })?;
    match output.status.success() {
        true => Ok(()),
        false => Err(format!(
            "`objcopy` failed ({}) writing the symbol file: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The symbol file is beside the program, named after it.
    #[test]
    fn the_symbol_file_is_beside_the_program() {
        let dir = Path::new("out");
        if cfg!(windows) {
            assert_eq!(symbol_file(&dir.join("game.exe")), dir.join("game.pdb"));
            assert_eq!(symbol_file(&dir.join("hard.dll")), dir.join("hard.pdb"));
        } else {
            assert_eq!(symbol_file(&dir.join("game")), dir.join("game.debug"));
            assert_eq!(
                symbol_file(&dir.join("libhard.so")),
                dir.join("libhard.so.debug")
            );
        }
    }

    /// `/DEBUG` comes with the options that keep the program as small as
    /// it is without it.
    #[test]
    fn debug_keeps_the_program_small() {
        let options = windows_options(Path::new("game.exe"));
        for o in ["/DEBUG", "/OPT:REF", "/OPT:ICF", "/INCREMENTAL:NO"] {
            assert!(options.iter().any(|x| x == o), "{o}: {options:?}");
        }
        assert!(
            options.iter().any(|o| o.starts_with("/PDB:")),
            "{options:?}"
        );
    }
}
