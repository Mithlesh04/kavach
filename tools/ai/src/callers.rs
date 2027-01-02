// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach callers` (spec 13.2, 13.13): every use of a name, in the words
//! of an answer.

use crate::files::{FILES, SourceFile, files, shown, walk};
use crate::find::{LONG, Lines, at, is_in, limited, variables, within};
use crate::places::{bare, close, is_end, text_of};
use kavach_ast::ItemKind;
use kavach_lexer::TokenKind;
use kavach_lsp::each;
use kavach_lsp::{Declared, declared_in};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Every use of what `name` names in the file or folder `given`, or in the
/// whole project, by a rename's rules, one line of code a hit.
pub fn callers(given: Option<&str>, name: &str, all: bool) -> Result<String, String> {
    let name = bare(name);
    // Said from the syntax, before the compiler looks at every program.
    let mut known = files(given)?;
    let word = name.rsplit('.').next().unwrap_or(name);
    // `total.sum:12`: the variable declared on that line.
    let word = word.split(':').next().unwrap_or(word);
    let declares = |f: &SourceFile| {
        let code = text_of(f).unwrap_or_default();
        code.contains(word) && {
            let items = kavach_parser::parse(&code).file.items;
            (declared_in(&items, &f.module).iter()).any(|d| is_end(&d.full, name))
                || variables(&items).iter().any(|v| v.name == word)
        }
    };
    let declared = |known: &[SourceFile]| each(known, FILES, declares).contains(&true);
    let mut from = given.map(PathBuf::from);
    let mut is_declared = declared(&known);
    // A file beside the project's sources may use what the project declares.
    if let (false, Some(folder)) = (is_declared, given.and_then(project_folder)) {
        let all = files(folder.to_str())?;
        if declared(&all) {
            (known, from, is_declared) = (all, Some(folder), true);
        }
    }
    if !is_declared {
        if let Some(uses) = uses_of_module(&known, given, name)? {
            return Ok(limited(uses, all, format!("nothing uses `{name}`\n")));
        }
        return Err(format!("nothing is named `{name}`{}", close(&known, name)));
    }
    let found = kavach_lsp::uses(from.as_ref().and_then(|f| f.to_str()), name).map_err(|r| {
        let shown = r.shown();
        shown.trim_start_matches("error: ").trim_end().to_string()
    })?;
    let mut hits: Vec<String> = Vec::new();
    let mut now: Option<(String, SourceFile, String, Vec<Declared>)> = None;
    for (path, used) in found.uses {
        if now.as_ref().is_none_or(|n| n.0 != path) {
            let same =
                |f: &&SourceFile| std::path::absolute(&f.path).is_ok_and(|p| p == Path::new(&path));
            let file = known.iter().find(same).cloned();
            let file = file.unwrap_or_else(|| SourceFile::alone(&path));
            // The compiler's places count the `\r` of a line end.
            let code =
                std::fs::read_to_string(&path).map_err(|e| format!("can't read {path}: {e}"))?;
            let items = kavach_parser::parse(&code).file.items;
            now = Some((path.clone(), file, code, declared_in(&items, "")));
        }
        let Some((_, file, code, declared)) = &now else {
            continue;
        };
        if !is_in(&file.path, given) {
            continue;
        }
        let line = code[..used].matches('\n').count() + 1;
        let within = within(declared, used as u32);
        let start = code[..used].rfind('\n').map_or(0, |i| i + 1);
        let text = around(&code[start..], used - start);
        let hit = format!("{}{within}: {text}", at(&known, file, (line, line)));
        if hits.last() != Some(&hit) {
            hits.push(hit);
        }
    }
    let mut paths = Vec::new();
    match given.map(Path::new) {
        Some(given) if given.is_dir() => walk(given, &mut paths),
        Some(given) => paths.push(given.to_path_buf()),
        // Samples in a tests folder, each a program of its own.
        None => {
            let samples = known.iter().filter(|f| f.module.starts_with("tests/"));
            paths.extend(samples.map(|f| PathBuf::from(&f.path)));
        }
    }
    let by_word = in_no_program(paths, word, &found.files)?;
    let there = given.map_or("", |_| "there ");
    let mut out = match hits.is_empty() && !by_word.is_empty() {
        true => String::new(),
        false => limited(hits, all, format!("nothing {there}uses `{name}`\n")),
    };
    if !by_word.is_empty() {
        out += &format!("in files of no program, where `{word}` may be another one:\n");
        out += &limited(by_word, all, String::new());
    }
    Ok(match found.names.len() {
        1 => out,
        _ => format!("`{name}` is several: {}\n{out}", found.names.join(", ")),
    })
}

/// The folder of the file `given`, when it is in a project.
fn project_folder(given: &str) -> Option<PathBuf> {
    let full = std::path::absolute(given).ok().filter(|f| f.is_file())?;
    let mut above = full.ancestors().skip(1);
    above.find(|d| d.join("kavach.toml").is_file())?;
    full.parent().map(Path::to_path_buf)
}

/// The lines with the name `word` in those of `paths` that are in none of
/// the programs, whose files are `known`: the compiler can't say what
/// the name means there.
fn in_no_program(
    paths: Vec<PathBuf>,
    word: &str,
    known: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let mut hits = Vec::new();
    for path in paths {
        let fetched = path.iter().any(|part| part == "kavach_modules");
        if fetched || known.contains(&kavach_lsp::full_path(&path.to_string_lossy())) {
            continue;
        }
        let file = SourceFile::alone(&shown(&path));
        let code = text_of(&file)?;
        let lines = Lines::of(&code);
        for t in &kavach_lexer::lex(&code).tokens {
            // A template is one token, with the names in its `{…}`.
            let has =
                |at: usize| !matches!(t.kind, TokenKind::DocComment(_)) && is_word(&code, at, word);
            let text = t.span.text(&code);
            let first = text
                .match_indices(word)
                .map(|(i, _)| t.span.start as usize + i);
            for at in first.filter(|at| has(*at)) {
                let line = lines.line(at);
                let start = code[..at].rfind('\n').map_or(0, |i| i + 1);
                let hit = format!(
                    "{}:{line}: {}",
                    file.path,
                    around(&code[start..], at - start)
                );
                if hits.last() != Some(&hit) {
                    hits.push(hit);
                }
            }
        }
    }
    Ok(hits)
}

/// Whether `word`, at `at` in `code`, is a whole name.
fn is_word(code: &str, at: usize, word: &str) -> bool {
    let of_name = |c: char| c.is_alphanumeric() || c == '_';
    !code[..at].ends_with(of_name) && !code[at + word.len()..].starts_with(of_name)
}

/// The `use` lines of the module `name`, and of what is in it; `None` when
/// no file is that module and none uses it.
fn uses_of_module(
    known: &[SourceFile],
    given: Option<&str>,
    name: &str,
) -> Result<Option<Vec<String>>, String> {
    let mut there = known.iter().any(|f| is_end(&f.module, name));
    let mut hits = Vec::new();
    for f in known {
        let code = text_of(f)?;
        let lines = Lines::of(&code);
        for item in kavach_parser::parse(&code).file.items {
            let ItemKind::Use(u) = &item.kind else {
                continue;
            };
            let path: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
            let (path, above) = (path.join("."), path[..path.len().max(1) - 1].join("."));
            if !is_end(&path, name) && !is_end(&above, name) {
                continue;
            }
            there = true;
            if is_in(&f.path, given) {
                let line = lines.line(item.span.start as usize);
                let text = item.span.text(&code);
                hits.push(format!("{}: {text}", at(known, f, (line, line))));
            }
        }
    }
    Ok(there.then_some(hits))
}

/// The first line of `text`, trimmed; of a long one, what is around `at`.
fn around(text: &str, at: usize) -> String {
    let line = text.lines().next().unwrap_or("");
    let before: Vec<char> = line[..at].trim_start().chars().collect();
    let after: Vec<char> = line[at..].trim_end().chars().collect();
    if before.len() + after.len() <= LONG {
        return before.into_iter().chain(after).collect();
    }
    // As much before it as after it, or more where the other side is short.
    let first = before
        .len()
        .saturating_sub((LONG / 2).max(LONG.saturating_sub(after.len())));
    let last = after.len().min(LONG - (before.len() - first));
    let shown: String = before[first..].iter().chain(&after[..last]).collect();
    let cut = if first > 0 { "…" } else { "" };
    let more = if last < after.len() { "…" } else { "" };
    format!("{cut}{shown}{more}")
}
