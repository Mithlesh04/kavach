// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build --lib` (spec 10.10, decisions 0026 and 0221): a library
//! package as a shared library with a C header, for other languages, and
//! with `--bind`, its bindings for each language named.

use kavach_driver::{Compiled, Severity};
use kavach_pipeline::Library;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The shared library's file name for package `name`, as each system
/// names them.
fn file_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.dll")
    } else if cfg!(target_os = "macos") {
        format!("lib{name}.dylib")
    } else {
        format!("lib{name}.so")
    }
}

/// `--bind <languages>` (or `--bind=<languages>`) taken out of a
/// `build --lib` command's arguments.
pub(crate) fn take_bind(mut args: Vec<String>) -> Result<(Vec<String>, String), String> {
    let is_flag = |a: &String| a == "--bind" || a.starts_with("--bind=");
    let at = (args.first().is_some_and(|c| c == "build"))
        .then(|| args.iter().take_while(|a| *a != "--").position(is_flag))
        .flatten();
    let Some(at) = at else {
        return Ok((args, String::new()));
    };
    let flag = args.remove(at);
    let list = match flag.strip_prefix("--bind=") {
        Some(list) => list.to_string(),
        None if at < args.len() => args.remove(at),
        None => return Err("`--bind` needs the languages: `--bind python,go`".into()),
    };
    if !args.iter().any(|a| a == "--lib") {
        return Err("`--bind` writes a library's bindings: use it with `--lib`".into());
    }
    kavach_bind::languages(&list)?;
    Ok((args, list))
}

/// Builds the library whose own file is `path` into the folder `dir`
/// (the current folder without `-o`), with its bindings for `bind`.
pub(crate) fn build_lib(path: &str, dir: Option<&str>, bind: &str) -> ExitCode {
    // A file given to `--lib` is a library: it offers `pub(out)` names.
    let compiled = match crate::read_as(path, true).and_then(crate::shown) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let stem = || {
        Path::new(path)
            .file_stem()
            .map_or("library".into(), |s| s.to_string_lossy().to_string())
    };
    let package = Some(compiled.config.package.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(stem);
    let (compiled, lib) = match wrapped(path, compiled, &package) {
        Ok(both) => both,
        Err(code) => return code,
    };
    for (name, why) in &lib.skipped {
        eprintln!("not exported: `{name}`: {why}");
    }
    if lib.exports.is_empty() {
        eprintln!("error: {path} has no `pub(out) fn` that C can call (spec 10.10)");
        return ExitCode::from(1);
    }
    let names: Vec<&str> = lib.exports.iter().map(|(k, _)| k.as_str()).collect();
    let mut program = match kavach_pipeline::lower(&compiled, &names) {
        Ok(p) => p,
        Err(u) => return crate::native::unsupported(&compiled, path, &u),
    };
    // Exported under their C names.
    for (export, (_, c_name)) in program.exports.iter_mut().zip(&lib.exports) {
        export.1 = c_name.clone();
    }
    let dir = dir.map_or_else(|| PathBuf::from("."), PathBuf::from);
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(file_name(&package));
    let mut written = vec![dir.join(format!("{package}.h"))];
    let mut texts = vec![lib.header.clone()];
    if !bind.is_empty() {
        for lang in kavach_bind::languages(bind).unwrap_or_default() {
            let (file, text) = kavach_bind::bindings(lang, &lib);
            written.push(dir.join(file));
            texts.push(text);
        }
    }
    for (file, text) in written.iter().zip(&texts) {
        if let Err(e) = std::fs::write(file, text) {
            eprintln!("error: can't write {}: {e}", file.display());
            return ExitCode::from(3);
        }
    }
    // LLVM-optimized when it can be (decision 0026), Cranelift otherwise.
    match kavach_pipeline::build_library(&program, &out, &lib.free, &lib.last_error) {
        Ok(()) => {
            let shown: Vec<String> = (written.iter())
                .map(|f| kavach_driver::relative_path(f.as_path()))
                .collect();
            eprintln!(
                "built {} and {}",
                kavach_driver::relative_path(&out),
                shown.join(", ")
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(3)
        }
    }
}

/// The library compiled with the wrappers of exports whose values cross
/// as JSON (decision 0221), and its exports. An export whose wrapper
/// doesn't compile, as a value with no JSON form makes it, isn't
/// exported: its reason is the wrapper's first error.
fn wrapped(path: &str, compiled: Compiled, package: &str) -> Result<(Compiled, Library), ExitCode> {
    let mut refused: Vec<(String, String)> = Vec::new();
    loop {
        let lib = kavach_pipeline::library(&compiled, package, &refused);
        if lib.wrappers.is_empty() {
            return Ok((compiled, lib));
        }
        let with = kavach_pipeline::check_file_with(path, true, &lib.wrappers).map_err(|e| {
            eprintln!("error: {e}");
            ExitCode::from(1)
        })?;
        let Some(first) = (with.messages.iter()).find(|m| m.severity == Severity::Error) else {
            return Ok((with, lib));
        };
        let at = first.span.start;
        let whose = with.own_items().iter().find_map(|i| match &i.kind {
            kavach_ast::ItemKind::Fn(f) if i.span.start <= at && at <= i.span.end => {
                f.name.name.strip_prefix("_kv_json_").map(str::to_string)
            }
            _ => None,
        });
        let Some(name) = whose else {
            eprint!("{}", with.render());
            return Err(ExitCode::from(1));
        };
        let why = format!("its values can't cross as JSON: {}", first.text);
        refused.push((name, why));
    }
}
