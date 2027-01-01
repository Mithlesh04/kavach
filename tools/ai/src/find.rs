// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query find` and `callers` (spec 13.2, 13.13): one short line a
//! hit, its place first.

use crate::files::{FILES, SourceFile, files};
use crate::pattern::Wanted;
use crate::places::{bare, close, is_end, name_of, text_of};
use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{Ident, Item, ItemKind, Pattern, PatternKind, Stmt, StmtKind};
use kavach_lexer::TokenKind;
use kavach_lsp::each;
use kavach_lsp::{Declared, declared_in};
use std::path::Path;

/// How many hits an answer lists, without `--all`.
const MOST: usize = 50;

/// How many characters of a line of code a hit shows.
const LONG: usize = 100;

/// What was found, in the order it is shown.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Module,
    Declared,
    Test,
    Param,
    Variable,
}

/// `lines`, at most 50 of them unless `all`.
pub(crate) fn limited(mut lines: Vec<String>, all: bool, none: String) -> String {
    let more = lines.len().saturating_sub(MOST);
    if !all && more > 0 {
        lines.truncate(MOST);
        lines.push(format!("{more} more: --all lists them"));
    }
    match lines.is_empty() {
        true => none,
        false => lines.join("\n") + "\n",
    }
}

/// `orders:12-14`, or `orders:12` for one line.
fn at(files: &[SourceFile], f: &SourceFile, (first, last): (usize, usize)) -> String {
    match first == last {
        true => format!("{}:{first}", name_of(files, f)),
        false => format!("{}:{first}-{last}", name_of(files, f)),
    }
}

/// The lines of the bytes `from..to` of a text, from 1.
struct Lines(Vec<usize>);

impl Lines {
    fn of(text: &str) -> Lines {
        Lines(text.match_indices('\n').map(|(i, _)| i).collect())
    }

    fn line(&self, at: usize) -> usize {
        self.0.partition_point(|end| *end < at) + 1
    }
}

/// What `work` finds in each of the files `known` that is in `given`.
fn in_each<T: Send>(
    known: &[SourceFile],
    given: Option<&str>,
    work: impl Fn(&SourceFile) -> Result<Vec<T>, String> + Sync,
) -> Result<Vec<T>, String> {
    let asked: Vec<&SourceFile> = known.iter().filter(|f| is_in(&f.path, given)).collect();
    let found: Result<Vec<Vec<T>>, String> = each(&asked, FILES, |f| work(f)).into_iter().collect();
    Ok(found?.into_iter().flatten().collect())
}

/// What declares a name that contains `text`, whatever its case, in the
/// file or folder `given`, or the whole project: declarations first, then
/// tests, parameters and variables. From the syntax alone.
pub fn find(given: Option<&str>, text: &str, all: bool) -> Result<String, String> {
    let known = files(given)?;
    let wanted = text.to_lowercase();
    // `Order.am` is looked for in whole names: a field's has its type's.
    let dotted = wanted.contains('.');
    let pattern = Wanted::new(text);
    let has = |name: &str| pattern.is_in(name);
    // The whole name first, then the program before its tests.
    type Hits = Vec<((bool, bool, Rank), String)>;
    let in_file = |f: &SourceFile| -> Result<Hits, String> {
        let mut hits: Hits = Vec::new();
        let code = text_of(f)?;
        if f.module
            .rsplit('.')
            .next()
            .is_some_and(|m| m.to_lowercase() == wanted)
        {
            let whole = (1, code.trim_end().matches('\n').count() + 1);
            hits.push((
                (false, false, Rank::Module),
                format!("{} module", at(&known, f, whole)),
            ));
        }
        let last = wanted.rsplit('.').next().unwrap_or(&wanted);
        if !pattern.is_pattern() && !code.to_lowercase().contains(last) {
            return Ok(hits);
        }
        let lines = Lines::of(&code);
        let in_tests = f.module.starts_with("tests/") || f.module.ends_with(".test");
        let mut put = |rank: Rank, name: &str, from: u32, to: u32, what: String| {
            let rank = (name.to_lowercase() != wanted, in_tests, rank);
            let range = (lines.line(from as usize), lines.line(to as usize));
            hits.push((rank, format!("{} {what}", at(&known, f, range))));
        };
        let items = kavach_parser::parse(&code).file.items;
        let declared = declared_in(&items, "");
        for d in declared.iter().filter(|d| match pattern.is_pattern() {
            true => has(d.simple()) || dotted && has(&d.full[1..]),
            false => has(if dotted { &d.full } else { d.simple() }),
        }) {
            let written = code.get(d.name.start as usize..d.name.end as usize);
            if !written.is_some_and(|w| is_end(w, d.simple())) {
                continue; // Made, not written.
            }
            let from = d.item.map_or(d.name.start, |i| i.start);
            let rank = match d.is_param() {
                true => Rank::Param,
                false => Rank::Declared,
            };
            put(
                rank,
                d.simple(),
                from,
                d.end,
                format!("{} {}", d.kind, &d.full[1..]),
            );
        }
        for item in &items {
            if let ItemKind::Test(t) = &item.kind {
                let name = t.name.span.text(&code);
                if has(name) {
                    put(
                        Rank::Test,
                        name,
                        item.span.start,
                        item.span.end,
                        format!("test {name}"),
                    );
                }
            }
        }
        for v in variables(&items) {
            if has(&v.name) && !declared.iter().any(|d| d.name == v.span) {
                let within = within(&declared, v.span.start);
                put(
                    Rank::Variable,
                    &v.name,
                    v.span.start,
                    v.span.end,
                    format!("let {}{within}", v.name),
                );
            }
        }
        Ok(hits)
    };
    let mut hits: Hits = in_each(&known, given, in_file)?;
    // `fn total` and `total()`, as a text search would ask for it.
    if hits.is_empty() && bare(text) != text {
        return find(given, bare(text), all);
    }
    hits.sort_by_key(|h| h.0);
    let lines = hits.into_iter().map(|(_, line)| line).collect();
    Ok(limited(lines, all, format!("no name has `{text}` in it\n")))
}

/// The comments that contain `text`, whatever its case, a line each.
pub fn find_comments(given: Option<&str>, text: &str, all: bool) -> Result<String, String> {
    let known = files(given)?;
    let wanted = Wanted::new(text);
    let in_file = |f: &SourceFile| {
        let mut hits = Vec::new();
        let code = text_of(f)?;
        let lines = Lines::of(&code);
        for (from, comment) in comments(&code) {
            if wanted.is_in(comment) {
                let line = lines.line(from);
                hits.push(format!(
                    "{} {}",
                    at(&known, f, (line, line)),
                    comment.trim()
                ));
            }
        }
        Ok(hits)
    };
    let hits = in_each(&known, given, in_file)?;
    Ok(limited(
        hits,
        all,
        format!("no comment has `{text}` in it\n"),
    ))
}

/// Every use of what `name` names in the file or folder `given`, or in the
/// whole project, by a rename's rules, one line of code a hit.
pub fn callers(given: Option<&str>, name: &str, all: bool) -> Result<String, String> {
    let name = bare(name);
    // Said from the syntax, before the compiler looks at every program.
    let known = files(given)?;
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
    if !each(&known, FILES, declares).contains(&true) {
        if let Some(uses) = uses_of_module(&known, given, name)? {
            return Ok(limited(uses, all, format!("nothing uses `{name}`\n")));
        }
        return Err(format!("nothing is named `{name}`{}", close(&known, name)));
    }
    let (names, uses) = kavach_lsp::uses(given, name).map_err(|r| {
        let shown = r.shown();
        shown.trim_start_matches("error: ").trim_end().to_string()
    })?;
    let mut hits: Vec<String> = Vec::new();
    let mut now: Option<(String, SourceFile, String, Vec<Declared>)> = None;
    for (path, used) in uses {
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
    let there = given.map_or("", |_| "there ");
    let out = limited(hits, all, format!("nothing {there}uses `{name}`\n"));
    Ok(match names.len() {
        1 => out,
        _ => format!("`{name}` is several: {}\n{out}", names.join(", ")),
    })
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

/// Whether the file at `path` is the file, or in the folder, `given`.
pub(crate) fn is_in(path: &str, given: Option<&str>) -> bool {
    given.is_none_or(
        |g| match (std::fs::canonicalize(path), std::fs::canonicalize(g)) {
            (Ok(f), Ok(g)) => f.starts_with(g),
            _ => false,
        },
    )
}

/// ` in Order.total`, the innermost function around byte `at`.
fn within(declared: &[Declared], at: u32) -> String {
    let mut around = declared.iter().filter(|d| {
        d.item.is_some_and(|i| i.start <= at && at < i.end)
            && !matches!(d.kind, "const" | "literal")
    });
    around
        .next_back()
        .map_or(String::new(), |d| format!(" in {}", &d.full[1..]))
}

/// The names `let`, `const` and `for` give inside functions.
fn variables(items: &[Item]) -> Vec<Ident> {
    struct Names {
        found: Vec<Ident>,
        taking: bool,
    }
    impl VisitMut for Names {
        fn stmt(&mut self, s: &mut Stmt) {
            if let StmtKind::Let { pattern, .. } | StmtKind::For { pattern, .. } = &mut s.kind {
                self.taking = true;
                self.pattern(pattern);
                self.taking = false;
            }
            visit::walk_stmt(self, s);
        }

        fn pattern(&mut self, p: &mut Pattern) {
            if let (true, PatternKind::Binding(n) | PatternKind::Typed(n, _)) =
                (self.taking, &p.kind)
            {
                self.found.push(n.clone());
            }
            visit::walk_pattern(self, p);
        }
    }
    let mut names = Names {
        found: Vec::new(),
        taking: false,
    };
    for item in items {
        visit::walk_item(&mut names, &mut item.clone());
    }
    names.found
}

/// Each comment of `code`, and where it starts: what is between two tokens,
/// and doc comments.
pub(crate) fn comments(code: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut last = 0;
    let line = |from: usize| {
        let rest = &code[from..];
        rest.lines().next().unwrap_or("")
    };
    for t in &kavach_lexer::lex(code).tokens {
        let (from, to) = (t.span.start as usize, t.span.end as usize);
        let mut at = last;
        while let Some(i) = code.get(at..from).and_then(|gap| gap.find("//")) {
            out.push((at + i, line(at + i)));
            at += i + line(at + i).len();
        }
        if let TokenKind::DocComment(_) = t.kind {
            out.push((from, line(from)));
        }
        last = last.max(to);
    }
    out
}
