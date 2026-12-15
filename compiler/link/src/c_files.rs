// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C and C++ files a package carries (spec 10.7, decisions 0182 and
//! 0208), compiled before linking (`c_compile.rs`), and the static
//! library it carries for this system. The objects are kept in the build
//! root's `c/` folder, a project's `.kavach/tmp/c/`, so a later build
//! reuses them. For `kavach run --native` they are linked into a shared
//! library, kept there too.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Mutex;

/// One package's C and C++ files, their settings, and its libraries.
#[derive(Clone, Debug)]
pub struct CFiles {
    /// The package's name: an `extern c` block of this name is these
    /// files, not a system library.
    pub library: String,
    pub sources: Vec<PathBuf>,
    pub defines: Vec<String>,
    /// Folders a `#include` looks in, for every file of the package.
    pub includes: Vec<PathBuf>,
    /// More compiler flags for some of `sources`.
    pub flags: Vec<(PathBuf, Vec<String>)>,
    /// A static library for each system, `<processor>-<system>`.
    pub libraries: Vec<(String, PathBuf)>,
    /// Whether the C++ runtime is linked.
    pub cpp: bool,
}

/// The C files this process's builds link.
static C_FILES: Mutex<Vec<CFiles>> = Mutex::new(Vec::new());

/// Links `files` into this process's builds: the C files of the project
/// and its dependencies.
pub fn set_c_files(files: Vec<CFiles>) {
    if let Ok(mut f) = C_FILES.lock() {
        *f = files;
    }
}

fn c_files() -> Vec<CFiles> {
    C_FILES.lock().map(|f| f.clone()).unwrap_or_default()
}

/// The libraries C files stand for, which aren't system libraries.
pub fn bundled_libraries() -> Vec<String> {
    c_files().into_iter().map(|f| f.library).collect()
}

/// What the packages set by `set_c_files` link: the object of each C
/// file, then the static library each carries for this system.
pub(crate) fn inputs() -> Result<Vec<PathBuf>, String> {
    let mut out = objects()?;
    let system = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    for package in c_files().iter().filter(|p| !p.libraries.is_empty()) {
        let Some((_, file)) = package.libraries.iter().find(|(s, _)| *s == system) else {
            let has: Vec<&str> = package.libraries.iter().map(|(s, _)| s.as_str()).collect();
            return Err(format!(
                "the package `{}` carries no library for {system}, the system this builds on: its `[c] libraries` has {} (spec 10.7)",
                package.library,
                has.join(", ")
            ));
        };
        if !file.is_file() {
            return Err(format!(
                "the package `{}` has no file `{}`, its `[c] libraries` for {system} (spec 10.7)",
                package.library,
                file.display()
            ));
        }
        out.push(file.clone());
    }
    Ok(out)
}

/// The C++ runtime, linked when a package asks for it (spec 10.7): the
/// static one MSVC's `/MT` goes with on Windows, the system's elsewhere.
pub(crate) fn cpp_runtime() -> Option<&'static str> {
    c_files().iter().any(|p| p.cpp).then_some(if cfg!(windows) {
        "libcpmt.lib"
    } else if cfg!(target_os = "macos") {
        "-lc++"
    } else {
        "-lstdc++"
    })
}

/// The object of each C and C++ file set by `set_c_files`, compiled now
/// or kept from an earlier build.
fn objects() -> Result<Vec<PathBuf>, String> {
    use crate::c_compile::{find, is_cpp};
    let files = c_files();
    let sources = || files.iter().flat_map(|p| &p.sources);
    // A package with only a library needs no compiler, and C files no
    // C++ compiler.
    if sources().next().is_none() {
        return Ok(Vec::new());
    }
    let dir = crate::link::build_root().join("c");
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    let c = sources()
        .any(|s| !is_cpp(s))
        .then(|| find(false))
        .transpose()?;
    let cpp = sources()
        .any(|s| is_cpp(s))
        .then(|| find(true))
        .transpose()?;
    let mut out = Vec::new();
    for package in &files {
        let included = crate::c_compile::included(&package.includes);
        for source in &package.sources {
            let compiler = if is_cpp(source) { &cpp } else { &c };
            let compiler = compiler
                .as_ref()
                .expect("found above for this kind of file");
            out.push(compiler.object(&dir, package, included, source)?);
        }
    }
    Ok(out)
}

/// How the shared libraries `shared_library` builds start.
const SHARED: &str = "run-native-";

/// The C files and libraries set by `set_c_files`, built into one shared
/// library that `kavach run --native` loads (spec 10.7); `None` when
/// there are none. It has `functions` and `variables`, the C functions
/// and variables the program uses, taken from the packages' static
/// libraries too; on Windows only those. It is kept beside the objects,
/// named by a hash of them, of the libraries and of what it exports, so
/// a later run reuses it.
pub fn shared_library(
    functions: &[String],
    variables: &[String],
) -> Result<Option<PathBuf>, String> {
    let objects = inputs()?;
    if objects.is_empty() {
        return Ok(None);
    }
    let dir = crate::link::build_root().join("c");
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    let mut hash = DefaultHasher::new();
    for object in &objects {
        object.file_name().hash(&mut hash);
        // A library's name stays when it is built again; its size or time not.
        let meta = object.metadata().ok();
        (
            meta.as_ref().map(|m| m.len()),
            meta.and_then(|m| m.modified().ok()),
        )
            .hash(&mut hash);
    }
    (functions, variables).hash(&mut hash);
    let ext = std::env::consts::DLL_EXTENSION;
    let name = format!("{SHARED}{:016x}.{ext}", hash.finish());
    let library = dir.join(&name);
    if library.is_file() {
        return Ok(Some(library));
    }
    // Linked under another name first, as an object is compiled.
    let partial_start = format!("partial-{}-", std::process::id());
    let partial = dir.join(format!("{partial_start}{name}"));
    let mut cmd = crate::link::linker()?;
    if cfg!(windows) {
        cmd.args(["/NOLOGO", "/DLL"])
            .arg(format!("/OUT:{}", partial.display()))
            .args(&objects);
        cmd.args(functions.iter().map(|e| format!("/EXPORT:{e}")));
        // A variable is exported as data, which has no code to call.
        cmd.args(variables.iter().map(|e| format!("/EXPORT:{e},DATA")));
    } else {
        let (shared, symbol) = if cfg!(target_os = "macos") {
            ("-dynamiclib", "_")
        } else {
            ("-shared", "")
        };
        // `-u` takes each function and variable out of a static library,
        // which links only what something uses.
        cmd.args(
            functions
                .iter()
                .chain(variables)
                .map(|e| format!("-Wl,-u,{symbol}{e}")),
        );
        cmd.arg(shared).args(&objects).arg("-o").arg(&partial);
    }
    cmd.args(cpp_runtime());
    let kept = crate::link::run(cmd).and_then(|()| match std::fs::rename(&partial, &library) {
        // Another run made the same library meanwhile.
        Err(e) if !library.is_file() => Err(format!("can't keep {}: {e}", library.display())),
        _ => Ok(()),
    });
    // The partial files (on Windows also an import library and an
    // export file) and older libraries go.
    for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let old = file.starts_with(SHARED) && file.ends_with(ext) && file != name;
        if file.starts_with(&partial_start) || old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    kept.map(|()| Some(library))
}
