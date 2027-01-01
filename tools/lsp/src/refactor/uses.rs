// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query callers` (spec 13.2, 13.13): the places a rename would
//! change, but for the declarations themselves.

use super::declared::Declared;
use super::programs::{Program, compiled, found_programs, without_errors};
use super::{Refused, declared, edits, here, is_called, locals, place, related};
use kavach_driver::Source;
use std::collections::BTreeSet;
use std::path::Path;

/// Where a declaration's name is used: a file, and the byte in it.
pub type Use = (String, usize);

/// What `uses` found.
pub struct Uses {
    /// The declarations the name names, in full.
    pub names: Vec<String>,
    pub uses: Vec<Use>,
    /// The files of the programs that were looked at.
    pub files: BTreeSet<String>,
}

/// Every use of each declaration `name` names, in the project's workspace
/// or in the program at `file`. A program or a test file without the name's
/// last word isn't looked at.
pub fn uses(file: Option<&str>, name: &str) -> Result<Uses, Refused> {
    let word = name.rsplit('.').next().unwrap_or(name);
    let word = locals::with_line(word).0;
    let has = |s: &Source| s.text.contains(word);
    let own = |all: &[Source], _: &Path| all.iter().any(|s| s.package.is_empty() && has(s));
    let programs = found_programs(file, has, own)?;
    let programs = without_errors(compiled(programs))?;
    let mut found = BTreeSet::new();
    let mut names: Vec<(String, (String, usize))> = Vec::new();
    let mut targets: Vec<(&Program, Declared)> = Vec::new();
    for home in &programs {
        let all = declared::all(&home.compiled).into_iter();
        targets.extend(
            all.filter(|d| is_called(&home.compiled, d, name))
                .map(|d| (home, d)),
        );
    }
    if targets.is_empty() {
        for home in &programs {
            targets.extend(locals::find(&home.compiled, name)?.map(|d| (home, d)));
        }
    }
    for (home, target) in targets {
        let old = target.simple();
        let (path, at) = place(&home.compiled, target.name);
        // A member that another one uses is in both programs.
        let one = (target.full.clone(), (full(&path), at));
        if names.contains(&one) {
            continue;
        }
        names.push(one);
        for c in programs.iter().map(|p| &p.compiled) {
            let Some(at) = here(c, &path, at) else {
                continue;
            };
            let mut declared = related::related(c, at, old).declared;
            declared.push(kavach_ast::Span::new(at as usize, at as usize));
            for (used, ..) in edits::renames(c, at, old, old) {
                let itself = declared.iter().any(|d| d.start == used);
                if !itself && c.is_own(used) {
                    let span = kavach_ast::Span::new(used as usize, used as usize);
                    let (path, at) = place(c, span);
                    found.insert((full(&path), at));
                }
            }
        }
    }
    match names.is_empty() {
        true => Err(super::nothing_named(&programs, name)),
        false => {
            let names = names.into_iter().map(|(name, _)| name).collect();
            let files = programs.iter().flat_map(|p| &p.sources);
            Ok(Uses {
                names,
                uses: found.into_iter().collect(),
                files: files.map(|s| full(&s.path)).collect(),
            })
        }
    }
}

/// `path`, the same for one file however a program names it.
pub fn full(path: &str) -> String {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.into());
    let mut out = std::path::PathBuf::new();
    for part in full.components() {
        match part {
            std::path::Component::ParentDir => drop(out.pop()),
            part => out.push(part),
        }
    }
    out.to_string_lossy().to_string()
}
