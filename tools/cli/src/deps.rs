// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach add` and `kavach update` (spec 10.12). Fetching what a
//! project depends on before it is compiled is in
//! `kavach_pipeline::check_file`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The folder of the project in or above the current folder.
fn project_root() -> Result<PathBuf, ExitCode> {
    let here = std::env::current_dir().map_err(|_| ExitCode::from(2))?;
    here.ancestors()
        .find(|d| d.join("kavach.toml").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            eprintln!("error: no kavach.toml here or above: run this in a project");
            ExitCode::from(2)
        })
}

/// `kavach update`: every git dependency fetched again at the tag, branch
/// or commit `kavach.toml` asks for, and `kavach.lock` rewritten. Members of
/// a workspace share one lock (spec 10.14), so all of them are updated.
pub fn update() -> ExitCode {
    let root = match project_root() {
        Ok(r) => r,
        Err(code) => return code,
    };
    let home = kavach_driver::workspace::home(&root);
    let lock = home.join("kavach.lock");
    let old = std::fs::read(&lock);
    let _ = std::fs::remove_file(&lock);
    match update_all(&home) {
        Ok(found) => {
            match found.len() {
                0 => eprintln!("no dependencies"),
                1 => eprintln!("1 dependency, kavach.lock written"),
                n => eprintln!("{n} dependencies, kavach.lock written"),
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            // As it was: the versions it holds are still the right ones.
            if let Ok(old) = old {
                let _ = std::fs::write(&lock, old);
            }
            crate::problem(&e)
        }
    }
}

/// The names of the dependencies of the project at `home` and of each
/// member of its workspace, fetched, with `kavach.lock` written.
fn update_all(home: &Path) -> Result<BTreeSet<String>, String> {
    let mut roots = vec![home.to_path_buf()];
    roots.extend(kavach_driver::workspace::members(home)?);
    let mut names = BTreeSet::new();
    for root in roots {
        let found = kavach_driver::deps::resolve(&root, true)?;
        names.extend(found.into_iter().map(|p| p.name));
    }
    Ok(names)
}

/// `kavach add <name> --path <folder>` or `kavach add <name> --git <url>
/// [--tag T | --branch B | --rev C] [--dir D] [--unsafe]`: the entry added to
/// `[dependencies]`, then fetched.
pub fn add(args: &[&str]) -> ExitCode {
    let usage = || {
        eprintln!(
            "usage: kavach add <name> --path <folder> | --git <url> [--tag T | --branch B | --rev C] [--dir <folder in it>] [--unsafe]"
        );
        ExitCode::from(2)
    };
    let [name, rest @ ..] = args else {
        return usage();
    };
    let mut parts = Vec::new();
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--unsafe" => parts.push("unsafe = true".to_string()),
            "--path" | "--git" | "--tag" | "--branch" | "--rev" | "--dir" => match it.next() {
                Some(v) => parts.push(format!("{} = \"{}\"", &flag[2..], v.replace('\\', "/"))),
                None => return usage(),
            },
            _ => return usage(),
        }
    }
    let given = |keys: &[&str]| {
        let key = |p: &String| p.split(' ').next().unwrap_or("").to_string();
        parts.iter().filter(|p| keys.contains(&&*key(p))).count()
    };
    // One place to get it from, and at most one version of it.
    let versions = given(&["tag", "branch", "rev"]);
    let git = given(&["git"]);
    if given(&["path", "git"]) != 1 || versions > git || given(&["dir"]) > git {
        return usage();
    }
    let root = match project_root() {
        Ok(r) => r,
        Err(code) => return code,
    };
    let file = root.join("kavach.toml");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let entry = format!("{name} = {{ {} }}", parts.join(", "));
    let new = match text.find("[dependencies]") {
        Some(at) => {
            let end = text[at..].find('\n').map_or(text.len(), |n| at + n + 1);
            format!("{}{entry}\n{}", &text[..end], &text[end..])
        }
        None => format!("{}\n\n[dependencies]\n{entry}\n", text.trim_end()),
    };
    if std::fs::write(&file, &new).is_err() {
        eprintln!("error: can't write {}", file.display());
        return ExitCode::from(1);
    }
    match kavach_driver::deps::resolve(&root, true) {
        Ok(found) => {
            // What it uses goes into its `can`, for the person adding it
            // to see (spec 10.12).
            let added = found.iter().find(|p| p.name == *name);
            let lib = added.map(|p| crate::project::layout(&p.root).lib);
            let caps = lib.map(|l| uses_of(&l)).unwrap_or_default();
            // `can` is no limit on its unsafe code and C: said plainly.
            if added.is_some_and(|p| p.allow_unsafe) {
                eprintln!("{}", crate::audit::may_do_anything(name));
            }
            if caps.is_empty() {
                eprintln!("added `{name}`: it uses no capabilities");
                return ExitCode::SUCCESS;
            }
            let quoted: Vec<String> = caps.iter().map(|c| format!("\"{c}\"")).collect();
            let granted = format!(
                "{name} = {{ {}, can = [{}] }}",
                parts.join(", "),
                quoted.join(", ")
            );
            if std::fs::write(&file, new.replacen(&entry, &granted, 1)).is_err() {
                eprintln!("error: can't write {}", file.display());
                return ExitCode::from(1);
            }
            eprintln!(
                "added `{name}`: it uses {}, granted in its `can` in kavach.toml",
                caps.join(", ")
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            // Leave kavach.toml as it was.
            let _ = std::fs::write(&file, &text);
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// The capabilities the code of the library `lib` (its `src/lib.kav`), and
/// of the packages it uses, uses anywhere, by name, sorted. What the
/// standard library's own functions use is no use of the package's.
fn uses_of(lib: &Path) -> Vec<String> {
    let Ok(options) = kavach_pipeline::options(lib) else {
        return Vec::new();
    };
    let Some(sources) = kavach_driver::sources_for(lib, kavach_driver::Part::Library) else {
        return Vec::new();
    };
    // The front end alone: what it uses is known once it is checked.
    let compiled = kavach_driver::compile_sources(sources, options);
    let res = &compiled.resolution;
    let of_std = |def: &usize| {
        let at = res.defs[*def].span.map(|s| res.module_at(s.start));
        (at.and_then(|m| res.modules.get(m)))
            .is_some_and(|m| m.name == "std" || m.name.starts_with("std."))
    };
    let uses = compiled.uses.iter().filter(|(def, _)| !of_std(def));
    let mut caps: Vec<String> = uses
        .flat_map(|(_, caps)| caps)
        .map(|c| {
            c.split_once('.')
                .map_or(c.as_str(), |(base, _)| base)
                .to_string()
        })
        .collect();
    caps.sort();
    caps.dedup();
    caps
}
