// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Compiling a package's C and C++ files (spec 10.7, decisions 0182 and
//! 0208) with the system's compiler, each into an object named by a hash
//! of all that makes it, so a later build reuses it.

use crate::c_files::CFiles;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The flags every file is compiled with, and those added for C++.
const MSVC_FLAGS: [&str; 6] = ["/nologo", "/c", "/O2", "/MT", "/Gy", "/Gw"];
const MSVC_CPP: [&str; 3] = ["/TP", "/EHsc", "/std:c++17"];
const CC_FLAGS: [&str; 5] = [
    "-c",
    "-O2",
    "-fPIC",
    "-ffunction-sections",
    "-fdata-sections",
];
const CC_CPP: [&str; 1] = ["-std=c++17"];

/// Whether `source` is a C++ file.
pub(crate) fn is_cpp(source: &Path) -> bool {
    source.extension().is_some_and(|x| x == "cpp" || x == "cc")
}

/// A C or C++ compiler found on this machine.
pub(crate) struct Compiler {
    /// A command that runs it.
    run: Box<dyn Fn() -> Command>,
    /// What changes the objects it makes: its path, and its version.
    id: String,
    msvc: bool,
}

impl Compiler {
    /// `source`'s object in `dir`, compiled unless an object of the same
    /// file, headers, settings and compiler is there. `included` is a
    /// hash of the files in `package`'s include folders.
    pub(crate) fn object(
        &self,
        dir: &Path,
        package: &CFiles,
        included: u64,
        source: &Path,
    ) -> Result<PathBuf, String> {
        let text = std::fs::read(source)
            .map_err(|e| format!("can't read the C file {}: {e}", source.display()))?;
        let args = self.args(package, source);
        let mut hash = DefaultHasher::new();
        (&self.id, &args, &text, included).hash(&mut hash);
        for (name, header) in headers_beside(source) {
            (name, header).hash(&mut hash);
        }
        let mut place = DefaultHasher::new();
        source.hash(&mut place);
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        // One file's objects share this start, so a new one replaces the old.
        let start = format!("{}-{stem}-{:08x}-", package.library, place.finish() as u32);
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
        match self.msvc {
            true => cmd.arg(format!("/Fo{}", partial.display())),
            false => cmd.arg("-o").arg(&partial),
        };
        let output = cmd
            .args(&args)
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

    /// What `source` is compiled with, but where its object goes: the
    /// flags, C++'s too for a C++ file, the defines, the include folders
    /// and the file's own flags.
    fn args(&self, package: &CFiles, source: &Path) -> Vec<String> {
        let (flags, cpp, define, include): (&[&str], &[&str], _, _) = match self.msvc {
            true => (&MSVC_FLAGS, &MSVC_CPP, "/D", "/I"),
            false => (&CC_FLAGS, &CC_CPP, "-D", "-I"),
        };
        let mut args: Vec<String> = flags.iter().map(|f| f.to_string()).collect();
        if is_cpp(source) {
            args.extend(cpp.iter().map(|f| f.to_string()));
        }
        args.extend(package.defines.iter().map(|d| format!("{define}{d}")));
        let folders = package.includes.iter();
        args.extend(folders.map(|f| format!("{include}{}", f.display())));
        // This file's own flags come last, so they win.
        let own = package.flags.iter().filter(|(file, _)| file == source);
        args.extend(own.flat_map(|(_, more)| more.iter().cloned()));
        args
    }
}

/// The headers in `source`'s folder (`.h`, `.hpp`, `.hh`), by name, with
/// their contents.
fn headers_beside(source: &Path) -> Vec<(String, Vec<u8>)> {
    let folder = source.parent().unwrap_or(Path::new("."));
    let header = |p: &Path| {
        p.extension()
            .is_some_and(|x| x == "h" || x == "hpp" || x == "hh")
    };
    let mut headers: Vec<(String, Vec<u8>)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| header(&e.path()))
        .filter_map(|e| {
            let bytes = std::fs::read(e.path()).ok()?;
            Some((e.file_name().to_string_lossy().into_owned(), bytes))
        })
        .collect();
    headers.sort();
    headers
}

/// A hash of every file in `folders` and the folders inside them, by
/// path and contents: a header changed there compiles the package again.
pub(crate) fn included(folders: &[PathBuf]) -> u64 {
    let mut files = Vec::new();
    let mut todo = folders.to_vec();
    while let Some(folder) = todo.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            // A link to a folder isn't followed, so a loop of them ends.
            match entry.file_type().is_ok_and(|t| t.is_dir()) {
                true => todo.push(entry.path()),
                false => files.push(entry.path()),
            }
        }
    }
    files.sort();
    let mut hash = DefaultHasher::new();
    for file in files {
        (std::fs::read(&file).unwrap_or_default(), file).hash(&mut hash);
    }
    hash.finish()
}

/// MSVC's `cl.exe`, found as the linker is; it compiles C++ too.
#[cfg(windows)]
pub(crate) fn find(_cpp: bool) -> Result<Compiler, String> {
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

/// For C, `CC` when set, then `cc`, `clang` and `zig cc`; for C++, `CXX`
/// when set, then `c++`, `clang++` and `zig c++`: the first that runs.
#[cfg(not(windows))]
pub(crate) fn find(cpp: bool) -> Result<Compiler, String> {
    let (variable, names, language) = match cpp {
        true => ("CXX", ["c++", "clang++", "c++"], "C++"),
        false => ("CC", ["cc", "clang", "cc"], "C"),
    };
    let from_env = std::env::var(variable)
        .ok()
        .filter(|c| !c.trim().is_empty());
    let named = from_env.map(|c| c.split_whitespace().map(String::from).collect());
    let tries: Vec<Vec<String>> = named
        .into_iter()
        .chain([
            vec![names[0].into()],
            vec![names[1].into()],
            vec!["zig".into(), names[2].into()],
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
        "install one: sudo apt install build-essential (Debian, Ubuntu) or sudo dnf install gcc gcc-c++ (Fedora)"
    };
    Err(format!(
        "can't find a {language} compiler, which a package's {language} files (`[c]` in kavach.toml) need: tried {}; {install}",
        tried.join(", ")
    ))
}
