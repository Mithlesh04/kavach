// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C files a package carries (spec 10.7, decisions 0182 and 0208): `[c]`
//! in `kavach.toml`, read for a project and each of its dependencies, so
//! the build can compile and link them.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// `[c]` (spec 10.11).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CConfig {
    /// `.c`, `.cpp` and `.cc` files, relative to `kavach.toml`.
    pub sources: Vec<String>,
    /// `NAME` or `NAME=value`, for each of the package's C files.
    pub defines: Vec<String>,
    /// Folders a `#include` looks in, relative to `kavach.toml`.
    pub includes: Vec<String>,
    /// More compiler flags for one file of `sources`, as written there.
    pub flags: BTreeMap<String, Vec<String>>,
    /// A static library per system, `<processor>-<system>`, relative to
    /// `kavach.toml`.
    pub libraries: BTreeMap<String, String>,
    /// Whether the C++ runtime is linked.
    pub cpp: bool,
}

/// One package's C files, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct CPackage {
    /// The package's `[package] name`: `extern c "<library>"` names them.
    pub library: String,
    pub sources: Vec<PathBuf>,
    pub defines: Vec<String>,
    pub includes: Vec<PathBuf>,
    /// More flags for some of `sources`, by their paths.
    pub flags: Vec<(PathBuf, Vec<String>)>,
    /// Each system's static library, by `<processor>-<system>`.
    pub libraries: Vec<(String, PathBuf)>,
    /// Whether the C++ runtime is linked: asked for, or C++ files.
    pub cpp: bool,
}

/// The C files of the project at `top` and of its dependencies. A
/// dependency that can't be found is left out here: compiling the
/// program reports it (`deps::sources`).
pub fn of_project(top: &Path) -> Result<Vec<CPackage>, String> {
    let deps = crate::deps::resolve(top, false).unwrap_or_default();
    let mut roots = vec![top.to_path_buf()];
    roots.extend(deps.into_iter().map(|p| p.root));
    let mut out = Vec::new();
    for root in roots {
        let file = root.join("kavach.toml");
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let table: toml::Table = text
            .parse()
            .map_err(|e| format!("{}: {e}", crate::relative_path(&file)))?;
        if let Some(package) = of_package(&root, &table).map_err(|why| {
            // A place the message names stays its last line.
            let (why, at) = why.split_once("\n  --> ").unwrap_or((why.as_str(), ""));
            let at = if at.is_empty() {
                String::new()
            } else {
                format!("\n  --> {at}")
            };
            format!(
                "`[c]` in {}: {why} (spec 10.7){at}",
                crate::relative_path(&file)
            )
        })? {
            out.push(package);
        }
    }
    Ok(out)
}

/// The package at `root`'s C files, from its `kavach.toml` read as
/// `table`; `None` when it has none.
fn of_package(root: &Path, table: &toml::Table) -> Result<Option<CPackage>, String> {
    let Some(section) = table.get("c") else {
        return Ok(None);
    };
    let c: CConfig = section.clone().try_into().map_err(|e| e.to_string())?;
    if c.sources.is_empty() && c.libraries.is_empty() {
        return Ok(None);
    }
    // Where a setting is written, so its error names it (spec 13.6).
    let at = |key: &str| crate::toml_places::place(root, "c", key).unwrap_or_default();
    let package = table.get("package");
    let field = |key: &str| package.and_then(|p| p.get(key));
    if field("unsafe").and_then(|v| v.as_bool()) != Some(true) {
        return Err(format!(
            "C code is unchecked, so a package with C files needs `unsafe = true` in `[package]`{}",
            (crate::toml_places::place(root, "c", "sources"))
                .or_else(|| crate::toml_places::place(root, "c", "libraries"))
                .unwrap_or_default()
        ));
    }
    let cpp = c.cpp || c.sources.iter().any(|s| !s.ends_with(".c"));
    let library = field("name").and_then(|v| v.as_str()).unwrap_or("");
    if library.is_empty() {
        let key = if c.sources.is_empty() {
            "libraries"
        } else {
            "sources"
        };
        return Err(format!(
            "the package needs a `name` in `[package]`: `extern c \"<name>\"` names its C files{}",
            at(key)
        ));
    }
    let home = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
    let mut sources = Vec::new();
    for s in &c.sources {
        if ![".c", ".cpp", ".cc"].iter().any(|e| s.ends_with(e)) {
            return Err(format!(
                "`{s}` is no C or C++ file: write a `.c`, `.cpp` or `.cc` file{}",
                at("sources")
            ));
        }
        sources.push(inside(root, &home, s).map_err(|e| e + &at("sources"))?);
    }
    let mut flags = Vec::new();
    for (file, more) in &c.flags {
        let Some(at) = c.sources.iter().position(|s| s == file) else {
            return Err(format!(
                "`flags` names `{file}`, which isn't one of `sources`{}",
                at("flags")
            ));
        };
        flags.push((sources[at].clone(), more.clone()));
    }
    let mut includes = Vec::new();
    for folder in &c.includes {
        let path = inside(root, &home, folder).map_err(|e| e + &at("includes"))?;
        if !path.is_dir() {
            return Err(format!("`{folder}` is no folder{}", at("includes")));
        }
        includes.push(path);
    }
    let mut libraries = Vec::new();
    for (system, file) in &c.libraries {
        let named = system.split_once('-');
        if !named.is_some_and(|(p, s)| is_c_name(p) && is_c_name(s)) {
            return Err(format!(
                "`{system}` is no system: write `<processor>-<system>`, as `x86_64-windows` or `aarch64-macos`{}",
                at("libraries")
            ));
        }
        let kind = if system.ends_with("-windows") {
            ".lib"
        } else {
            ".a"
        };
        if !file.ends_with(kind) {
            return Err(format!(
                "`{file}` is no static library for {system}: write a `{kind}` file{}",
                at("libraries")
            ));
        }
        // Only the build that links a library needs its file (spec 10.7).
        let inner = Path::new(file).components();
        let mut inner = inner.map(|c| matches!(c, Component::Normal(_) | Component::CurDir));
        let path = match root.join(file).exists() {
            false if inner.all(|c| c) => crate::lock_file::plain(&home.join(file)),
            _ => inside(root, &home, file).map_err(|e| e + &at("libraries"))?,
        };
        libraries.push((system.clone(), path));
    }
    for d in &c.defines {
        let name = d.split_once('=').map_or(d.as_str(), |(n, _)| n);
        if !is_c_name(name) {
            return Err(format!(
                "`{d}` is no define: write `NAME` or `NAME=value`, the name letters, digits and `_`, not starting with a digit{}",
                at("defines")
            ));
        }
    }
    Ok(Some(CPackage {
        library: library.to_string(),
        sources,
        defines: c.defines,
        includes,
        flags,
        libraries,
        cpp,
    }))
}

/// The file `name` of the package at `root`, whose folder is `home`:
/// there, and inside the folder.
fn inside(root: &Path, home: &Path, name: &str) -> Result<PathBuf, String> {
    let path = std::fs::canonicalize(root.join(name)).map_err(|_| format!("no file `{name}`"))?;
    if !path.starts_with(home) {
        return Err(format!("`{name}` is outside the package's folder"));
    }
    // Without Windows' `\\?\` prefix, which C compilers don't take.
    Ok(crate::lock_file::plain(&path))
}

/// Whether `name` is a C name: letters, digits and `_`, not starting
/// with a digit.
fn is_c_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A package folder `pkg` with `adder.c` in `c/`, two libraries (not
    /// really compiled) in `lib/` and `kavach.toml`
    /// holding `toml`, and `x.c` beside it, in the build folder: the
    /// folder, to remove, and `[c]` read.
    fn package(name: &str, toml: &str) -> (PathBuf, Result<Option<CPackage>, String>) {
        let exe = std::env::current_exe().unwrap();
        let base = (exe.parent().unwrap()).join(format!("kavach-c-{name}-{}", std::process::id()));
        let root = base.join("pkg");
        std::fs::create_dir_all(root.join("c")).unwrap();
        std::fs::write(root.join("c/adder.c"), "int one(void) { return 1; }\n").unwrap();
        std::fs::write(root.join("c/shape.cpp"), "int three() { return 3; }\n").unwrap();
        std::fs::create_dir_all(root.join("lib")).unwrap();
        std::fs::write(root.join("lib/libadder.a"), "!<arch>\n").unwrap();
        std::fs::write(root.join("lib/adder.lib"), "!<arch>\n").unwrap();
        std::fs::write(base.join("x.c"), "int two(void) { return 2; }\n").unwrap();
        std::fs::write(root.join("kavach.toml"), toml).unwrap();
        let table: toml::Table = toml.parse().unwrap();
        let read = of_package(&root, &table);
        (base, read)
    }

    #[test]
    fn a_package_lists_its_c_files_and_defines() {
        let (root, read) = package(
            "ok",
            "[package]\nname = \"adder\"\nunsafe = true\n[c]\nsources = [\"c/adder.c\"]\ndefines = [\"STEP=40\", \"FAST\"]\n",
        );
        let c = read.unwrap().unwrap();
        assert_eq!(c.library, "adder");
        assert!(c.sources[0].ends_with("adder.c"), "{:?}", c.sources);
        assert_eq!(c.defines, ["STEP=40", "FAST"]);
        assert!(!c.cpp && c.includes.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Each wrong `[c]` is refused, saying why.
    #[test]
    fn wrong_c_sections_are_refused() {
        let head = "[package]\nname = \"adder\"\nunsafe = true\n[c]\n";
        let cases = [
            (
                "[package]\nname = \"adder\"\n[c]\nsources = [\"c/adder.c\"]\n",
                "unsafe = true",
            ),
            ("sources = [\"c/none.c\"]\n", "no file `c/none.c`"),
            ("sources = [\"kavach.toml\"]\n", "no C or C++ file"),
            (
                "sources = [\"c/adder.c\"]\nflags = { \"c/other.c\" = [\"-O3\"] }\n",
                "`flags` names `c/other.c`, which isn't one of `sources`",
            ),
            (
                "sources = [\"c/adder.c\"]\nincludes = [\"c/adder.c\"]\n",
                "`c/adder.c` is no folder",
            ),
            (
                "sources = [\"c/adder.c\"]\nincludes = [\"..\"]\n",
                "`..` is outside the package's folder",
            ),
            ("sources = [\"../x.c\"]\n", "outside the package's folder"),
            (
                "sources = [\"c/adder.c\"]\ndefines = [\"1X=2\"]\n",
                "`1X=2` is no define",
            ),
            ("source = [\"c/adder.c\"]\n", "unknown field `source`"),
            (
                "[package]\nname = \"adder\"\n[c]\nlibraries = { \"x86_64-linux\" = \"lib/libadder.a\" }\n",
                "unsafe = true",
            ),
            (
                "libraries = { \"linux\" = \"lib/libadder.a\" }\n",
                "`linux` is no system",
            ),
            (
                "libraries = { \"x86_64-linux\" = \"lib/adder.lib\" }\n",
                "no static library for x86_64-linux: write a `.a` file",
            ),
            (
                "libraries = { \"x86_64-windows\" = \"lib/libadder.a\" }\n",
                "write a `.lib` file",
            ),
            (
                "libraries = { \"x86_64-linux\" = \"../none.a\" }\n",
                "no file `../none.a`",
            ),
        ];
        for (i, (body, why)) in cases.iter().enumerate() {
            let toml = if body.starts_with('[') {
                body.to_string()
            } else {
                format!("{head}{body}")
            };
            let (root, read) = package(&format!("bad{i}"), &toml);
            let message = read.expect_err(body);
            assert!(message.contains(why), "{body}: {message}");
            // Each names its line; a key `[c]` doesn't have is found
            // before, where `kavach.toml` is read.
            let placed = message.contains("kavach.toml:") || body.starts_with("source =");
            assert!(placed, "{body}: {message}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    /// A package may carry a compiled library per system, and no C files.
    #[test]
    fn a_package_lists_its_libraries() {
        let (root, read) = package(
            "libs",
            "[package]\nname = \"adder\"\nunsafe = true\n[c]\ncpp = true\nlibraries = { \"x86_64-windows\" = \"lib/adder.lib\", \"aarch64-linux\" = \"lib/libadder.a\" }\n",
        );
        let c = read.unwrap().unwrap();
        assert!(c.sources.is_empty() && c.cpp);
        let systems: Vec<&str> = c.libraries.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(systems, ["aarch64-linux", "x86_64-windows"]);
        assert!(c.libraries[1].1.ends_with("adder.lib"), "{:?}", c.libraries);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A library whose file isn't there is no error until a build links
    /// it: `kavach check` needs no library (spec 10.7).
    #[test]
    fn a_library_file_may_be_missing() {
        let (root, read) = package(
            "nolib",
            "[package]\nname = \"adder\"\nunsafe = true\n[c]\nlibraries = { \"riscv64-linux\" = \"lib/none.a\" }\n",
        );
        let c = read.unwrap().unwrap();
        assert!(
            c.libraries[0].1.ends_with("lib/none.a"),
            "{:?}",
            c.libraries
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A C++ file links the C++ runtime; include folders and one file's
    /// flags are listed.
    #[test]
    fn cpp_files_and_include_folders() {
        let (root, read) = package(
            "cpp",
            "[package]\nname = \"adder\"\nunsafe = true\n[c]\nsources = [\"c/adder.c\", \"c/shape.cpp\"]\nincludes = [\"c\"]\nflags = { \"c/shape.cpp\" = [\"-O3\"] }\n",
        );
        let c = read.unwrap().unwrap();
        assert!(c.cpp);
        assert_eq!(c.flags, [(c.sources[1].clone(), vec!["-O3".to_string()])]);
        assert!(c.includes[0].ends_with("c"), "{:?}", c.includes);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_package_without_c_files_has_none() {
        let (root, read) = package("none", "[package]\nname = \"adder\"\n[c]\n");
        assert_eq!(read.unwrap(), None);
        std::fs::remove_dir_all(root).unwrap();
    }
}
