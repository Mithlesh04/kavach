// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query find` (spec 13.2, 13.13): one short line a
//! hit, its place first.

use crate::files::{FILES, SourceFile, files};
use crate::pattern::Wanted;
use crate::places::{bare, is_end, name_of, text_of};
use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{Ident, Item, ItemKind, Pattern, PatternKind, Stmt, StmtKind};
use kavach_lexer::TokenKind;
use kavach_lsp::each;
use kavach_lsp::{Declared, declared_in};

/// How many hits an answer lists, without `--all`.
const MOST: usize = 50;

/// How many characters of a line of code a hit shows.
pub(crate) const LONG: usize = 100;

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
pub(crate) fn at(files: &[SourceFile], f: &SourceFile, (first, last): (usize, usize)) -> String {
    match first == last {
        true => format!("{}:{first}", name_of(files, f)),
        false => format!("{}:{first}-{last}", name_of(files, f)),
    }
}

/// The lines of the bytes `from..to` of a text, from 1.
pub(crate) struct Lines(Vec<usize>);

impl Lines {
    pub(crate) fn of(text: &str) -> Lines {
        Lines(text.match_indices('\n').map(|(i, _)| i).collect())
    }

    pub(crate) fn line(&self, at: usize) -> usize {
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
pub(crate) fn within(declared: &[Declared], at: u32) -> String {
    let mut around = declared.iter().filter(|d| {
        d.item.is_some_and(|i| i.start <= at && at < i.end)
            && !matches!(d.kind, "const" | "literal")
    });
    around
        .next_back()
        .map_or(String::new(), |d| format!(" in {}", &d.full[1..]))
}

/// The names `let`, `const` and `for` give inside functions.
pub(crate) fn variables(items: &[Item]) -> Vec<Ident> {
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
