// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach delete` of a file or a folder (spec 13.13): refused while
//! something that stays uses it.

use super::own_files::{all_files, holds_more, not_own, read, shown, test_beside};
use super::programs::{Found, compared, compiled, programs_of};
use super::saved::{self, Change};
use super::{Refused, place, top_folder};
use kavach_ast::{ItemKind, Span};
use kavach_driver::{Compiled, Layout, Moves, Severity, Source, real_path, root_of};
use std::path::{Path, PathBuf};

/// Deletes the file or folder at `path`, with the tests beside a module and
/// its found cases, and saves that when `save`: every file that goes.
pub fn delete_files(path: &str, save: bool) -> Result<Vec<String>, Refused> {
    if !Path::new(path).exists() {
        return Err(Refused::Asked(format!(
            "there is no file or folder `{path}`"
        )));
    }
    let top = top_folder(Some(path))?;
    let real = real_path(Path::new(path));
    not_own(&top, &real, path)?;
    let root = Some(root_of(&real)).filter(|r| r.join("kavach.toml").is_file());
    let layout = root.as_deref().map(Layout::of).transpose();
    let layout = layout.map_err(Refused::Asked)?;
    holds_more(&real, layout.as_ref(), path)?;
    let mut gone = vec![real.clone()];
    gone.extend(test_beside(&real).filter(|t| t.is_file()));
    let mut files: Vec<PathBuf> = gone.iter().flat_map(|p| all_files(p)).collect();
    let modules: Vec<&PathBuf> = (files.iter())
        .filter(|f| f.extension().is_some_and(|x| x == "kav"))
        .collect();
    let names = (layout.iter()).flat_map(|l| modules.iter().map(|f| l.module_of(f)));
    // Where it goes is no matter: this only asks which settings name it.
    let moves = Moves {
        paths: (gone.iter())
            .map(|p| (p.clone(), top.join(".gone")))
            .collect(),
        modules: names.map(|name| (name, String::new())).collect(),
    };
    let goes = |path: &str| moves.path(Path::new(path)).is_some();
    if let Some(root) = &root {
        let mut users = Vec::new();
        for root in [root.clone(), kavach_driver::workspace::home(root)] {
            let file = root.join("kavach.toml");
            let text = read(&file)?;
            let lines = text.lines().zip(1..).zip(
                moves
                    .settings(&root, &text)
                    .lines()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            );
            for ((was, n), now) in lines {
                let user = format!("{}:{n}: {}", shown(&file), was.trim());
                if was != now && !users.contains(&user) {
                    users.push(user);
                }
            }
        }
        // Any file may embed one that isn't Kavach's. A module is used
        // only where its name is written.
        let names: Vec<&str> = (moves.modules.iter())
            .filter_map(|(m, _)| m.rsplit('.').next())
            .collect();
        // A library's root is named by its package.
        let embedded = files.len() > modules.len() || names.contains(&"lib");
        let has = |s: &Source| goes(&s.path) || names.iter().any(|n| s.text.contains(n));
        let keep = |s: &Source| embedded || has(s);
        let before = programs_of(root, keep, |all, _| embedded || all.iter().any(has))?;
        let programs = compiled(before);
        for p in &programs {
            unread(&p.compiled, goes)?;
            used(&p.compiled, goes, &mut users);
        }
        if !users.is_empty() {
            users.dedup();
            return Err(Refused::Asked(format!(
                "{path} is used, so nothing was deleted:\n{}",
                users.join("\n")
            )));
        }
        let after = programs.iter().map(|p| Found {
            sources: (p.sources.iter())
                .filter(|s| !goes(&s.path))
                .cloned()
                .collect(),
            options: p.options.clone(),
            root: None,
            apart: Vec::new(),
        });
        for (p, after) in programs.iter().zip(compiled(after.collect())) {
            compared(&p.compiled, after.compiled, &[])?;
        }
    }
    if let Some(layout) = &layout {
        let found: Vec<PathBuf> = (modules.iter().map(|f| layout.found_file(f)))
            .filter(|f| f.is_file() && !files.contains(f))
            .collect();
        gone.extend(found.iter().cloned());
        files.extend(found);
    }
    if save {
        let change = Change {
            gone,
            ..Change::default()
        };
        saved::save(&top, &change).map_err(Refused::Asked)?;
    }
    files.sort();
    files.dedup();
    Ok(files.iter().map(|f| shown(f)).collect())
}

/// Refused when a file that stays has a syntax error, which may hide a
/// `use`. Other errors don't matter: the file deleted may be their cause.
fn unread(c: &Compiled, goes: impl Fn(&str) -> bool) -> Result<(), Refused> {
    let broken = c.messages.iter().find(|m| {
        let (path, _) = place(c, m.span);
        m.severity == Severity::Error && m.code == "syntax" && !goes(&path)
    });
    match broken {
        Some(m) => Err(Refused::Asked(format!(
            "{} has a syntax error, so not every use can be found: fix it first",
            at(c, m.span)
        ))),
        None => Ok(()),
    }
}

/// Adds the lines of `c` that stay and use something that `goes`.
fn used(c: &Compiled, goes: impl Fn(&str) -> bool, out: &mut Vec<String>) {
    let file = |at: u32| place(c, Span::new(at as usize, at as usize)).0;
    let res = &c.resolution;
    let mut lines = Vec::new();
    for item in c.own_items() {
        let ItemKind::Use(u) = &item.kind else {
            continue;
        };
        let (segs, current) = (&u.path.segments, res.module_at(item.span.start));
        let module = (res.module_named(current, segs))
            .or_else(|| res.module_named(current, &segs[..segs.len() - 1]));
        if module.is_some_and(|m| goes(&file(res.modules[m].start))) {
            lines.push(item.span);
        }
    }
    let embeds = c
        .embed_links
        .iter()
        .filter(|(span, _)| c.is_own(span.start));
    lines.extend(
        embeds
            .filter(|(_, f)| goes(&f.to_string_lossy()))
            .map(|(span, _)| *span),
    );
    for span in lines.into_iter().filter(|s| !goes(&file(s.start))) {
        let text = c.src[span.start as usize..span.end as usize].lines().next();
        let user = format!("{}: {}", at(c, span), text.unwrap_or(""));
        if !out.contains(&user) {
            out.push(user);
        }
    }
}

/// `src/main.kav:3`.
fn at(c: &Compiled, span: Span) -> String {
    let (path, at) = place(c, span);
    let text = crate::navigate::file_text(c, span.start).0;
    let line = text.get(..at).unwrap_or("").matches('\n').count() + 1;
    format!("{}:{line}", shown(Path::new(&path)))
}
