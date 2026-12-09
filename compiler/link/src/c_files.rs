// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C files a package carries (spec 10.7, decisions 0182 and 0208),
//! compiled with the system's C compiler before linking, and the static
//! library it carries for this system. The objects are kept in the build
//! root's `c/` folder, a project's `.kavach/tmp/c/`, named by a hash of
//! all that makes them, so a later build reuses them. For `kavach run
//! --native` they are linked into a shared library, kept there too.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

/// One package's C files and their defines.
#[derive(Clone, Debug)]
pub struct CFiles {
    /// The package's name: an `extern c` block of this name is these
    /// files, not a system library.
    pub library: String,
    pub sources: Vec<PathBuf>,
    pub defines: Vec<String>,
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

/// The flags every C file is compiled with; part of each object's hash.
const MSVC_FLAGS: [&str; 6] = ["/nologo", "/c", "/O2", "/MT", "/Gy", "/Gw"];
const CC_FLAGS: [&str; 5] = [
    "-c",
    "-O2",
    "-fPIC",
    "-ffunction-sections",
    "-fdata-sections",
];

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

/// The object of each C file set by `set_c_files`, compiled now or kept
/// from an earlier build.
fn objects() -> Result<Vec<PathBuf>, String> {
    let files = c_files();
    // A package with only a library needs no C compiler.
    if files.iter().all(|p| p.sources.is_empty()) {
        return Ok(Vec::new());
    }
    let dir = crate::link::build_root().join("c");
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    let compiler = find()?;
    let mut out = Vec::new();
    for package in &files {
        for source in &package.sources {
            out.push(compiler.object(&dir, &package.library, source, &package.defines)?);
        }
    }
    Ok(out)
}

/// How the shared libraries `shared_library` builds start.
const SHARED: &str = "run-native-";

/// The C files and libraries set by `set_c_files`, built into one shared
/// library that `kavach run --native` loads (spec 10.7); `None` when
/// there are none. It has `exports`, the C functions the program calls,
/// taken from the packages' static libraries too; on Windows only those.
/// It is kept beside the objects, named by a hash of them, of the
/// libraries and of `exports`, so a later run reuses it.
pub fn shared_library(exports: &[String]) -> Result<Option<PathBuf>, String> {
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
    exports.hash(&mut hash);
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
        cmd.args(exports.iter().map(|e| format!("/EXPORT:{e}")));
    } else {
        let (shared, symbol) = if cfg!(target_os = "macos") {
            ("-dynamiclib", "_")
        } else {
            ("-shared", "")
        };
        // `-u` takes each function out of a static library, which links
        // only what something uses.
        cmd.args(exports.iter().map(|e| format!("-Wl,-u,{symbol}{e}")));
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

/// A C compiler found on this machine.
struct Compiler {
    /// A command that runs it.
    run: Box<dyn Fn() -> Command>,
    /// What changes the objects it makes: its path, and its version.
    id: String,
    msvc: bool,
}

impl Compiler {
    /// `source`'s object in `dir`, compiled unless an object of the same
    /// file, headers, defines and compiler is there.
    fn object(
        &self,
        dir: &Path,
        library: &str,
        source: &Path,
        defines: &[String],
    ) -> Result<PathBuf, String> {
        let text = std::fs::read(source)
            .map_err(|e| format!("can't read the C file {}: {e}", source.display()))?;
        let mut hash = DefaultHasher::new();
        (&self.id, defines, &text, MSVC_FLAGS, CC_FLAGS).hash(&mut hash);
        for (name, header) in headers_beside(source) {
            (name, header).hash(&mut hash);
        }
        let mut place = DefaultHasher::new();
        source.hash(&mut place);
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        // One file's objects share this start, so a new one replaces the old.
        let start = format!("{library}-{stem}-{:08x}-", place.finish() as u32);
        let ext = if self.msvc { "obj" } else { "o" };
        let name = format!("{start}{:016x}.{ext}", hash.finish());
        let object = dir.join(&name);
        if object.is_file() {
            return Ok(object);
        }
        // Written under another name first, so a build stopped half way
        // or another build at the same time never sees half an object.
        let partial = dir.join(format!("partial-{}-{name}", std::process::id()));
        let mut cmd = (self.run)();
        if self.msvc {
            cmd.args(MSVC_FLAGS)
                .arg(format!("/Fo{}", partial.display()));
            cmd.args(defines.iter().map(|d| format!("/D{d}")));
        } else {
            cmd.args(CC_FLAGS).arg("-o").arg(&partial);
            cmd.args(defines.iter().map(|d| format!("-D{d}")));
        }
        let output = cmd
            .arg(source)
            .output()
            .map_err(|e| format!("can't run the C compiler: {e}"))?;
        if !output.status.success() {
            let _ = std::fs::remove_file(&partial);
            return Err(format!(
                "compiling the C file {} failed:\n{}{}",
                source.display(),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        if let Err(e) = std::fs::rename(&partial, &object) {
            let _ = std::fs::remove_file(&partial);
            // Another build made the same object meanwhile.
            if !object.is_file() {
                return Err(format!("can't keep {}: {e}", object.display()));
            }
        }
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            if file.starts_with(&start) && file.ends_with(ext) && file != name {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        Ok(object)
    }
}

/// The `.h` files in `source`'s folder, by name, with their contents.
fn headers_beside(source: &Path) -> Vec<(String, Vec<u8>)> {
    let folder = source.parent().unwrap_or(Path::new("."));
    let mut headers: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "h"))
        .filter_map(|e| {
            let bytes = std::fs::read(e.path()).ok()?;
            Some((e.file_name().to_string_lossy().into_owned(), bytes))
        })
        .collect();
    headers.sort();
    headers
}

/// MSVC's `cl.exe`, found as the linker is.
#[cfg(windows)]
fn find() -> Result<Compiler, String> {
    let tool = cc::windows_registry::find_tool("x86_64-pc-windows-msvc", "cl.exe").ok_or_else(|| {
        "can't find the MSVC C compiler `cl.exe`, which a package's C files (`[c]` in kavach.toml) need; install the Visual Studio Build Tools with the C++ workload: https://visualstudio.microsoft.com/visual-cpp-build-tools/".to_string()
    })?;
    let id = tool.path().display().to_string();
    Ok(Compiler {
        run: Box::new(move || tool.to_command()),
        id,
        msvc: true,
    })
}

/// `CC` when set, then `cc`, `clang` and `zig cc`: the first that runs.
#[cfg(not(windows))]
fn find() -> Result<Compiler, String> {
    let from_env = std::env::var("CC").ok().filter(|c| !c.trim().is_empty());
    let named = from_env.map(|c| c.split_whitespace().map(String::from).collect());
    let tries: Vec<Vec<String>> = named
        .into_iter()
        .chain([
            vec!["cc".into()],
            vec!["clang".into()],
            vec!["zig".into(), "cc".into()],
        ])
        .collect();
    let mut tried = Vec::new();
    for words in tries {
        let run = move || {
            let mut cmd = Command::new(&words[0]);
            cmd.args(&words[1..]);
            cmd
        };
        let version = run().arg("--version").output();
        tried.push(format!("`{}`", run().get_program().to_string_lossy()));
        if let Some(v) = version.ok().filter(|v| v.status.success()) {
            let first = String::from_utf8_lossy(&v.stdout)
                .lines()
                .next()
                .map(String::from);
            let id = format!("{:?} {}", run(), first.unwrap_or_default());
            return Ok(Compiler {
                run: Box::new(run),
                id,
                msvc: false,
            });
        }
    }
    let install = if cfg!(target_os = "macos") {
        "install Xcode's command-line tools: xcode-select --install"
    } else {
        "install one: sudo apt install build-essential (Debian, Ubuntu) or sudo dnf install gcc (Fedora)"
    };
    Err(format!(
        "can't find a C compiler, which a package's C files (`[c]` in kavach.toml) need: tried {}; {install}",
        tried.join(", ")
    ))
}
