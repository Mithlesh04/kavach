// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query callers` (spec 13.2, 13.13): the places a rename would
//! change, but for the declarations themselves.

use super::programs::{compiled, found_programs, without_errors};
use super::{Refused, declared, edits, here, place, related};
use kavach_driver::Source;
use std::collections::BTreeSet;
use std::path::Path;

/// Where a declaration's name is used: a file, and the byte in it.
pub type Use = (String, usize);

/// Every use of each declaration `name` names, in the project's workspace
/// or in the program at `file`; and those declarations' full names.
pub fn uses(file: Option<&str>, name: &str) -> Result<(Vec<String>, Vec<Use>), Refused> {
    let word = name.rsplit('.').next().unwrap_or(name);
    let has = |s: &Source| s.text.contains(word);
    let own = |all: &[Source], _: &Path| all.iter().any(|s| s.package.is_empty() && has(s));
    let programs = found_programs(file, has, own)?;
    let programs = without_errors(compiled(programs))?;
    let mut found = BTreeSet::new();
    let mut names: Vec<(String, (String, usize))> = Vec::new();
    for home in &programs {
        for target in declared::all(&home.compiled) {
            if !target.is_named(name) {
                continue;
            }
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
    }
    match names.is_empty() {
        true => Err(super::nothing_named(&programs, name)),
        false => {
            let names = names.into_iter().map(|(name, _)| name).collect();
            Ok((names, found.into_iter().collect()))
        }
    }
}

/// `path`, the same for one file however a program names it.
fn full(path: &str) -> String {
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
