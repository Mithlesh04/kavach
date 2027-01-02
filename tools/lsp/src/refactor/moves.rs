// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach move` of a file or a folder (spec 13.13): every `use`, name
//! written through a module, setting and embedded path follows it.

use super::own_files::{all_files, holds_more, is_test, not_own, read, refuse, shown, test_beside};
use super::programs::{Found, Program, compared, compiled, programs_of, without_errors, writes};
use super::saved::{self, Change, Swap};
use super::shifted::{Edit, Edits, edited, same_meaning};
use super::{Refused, list_of, top_folder};
use kavach_ast::{Ident, ItemKind};
use kavach_driver::{Compiled, Layout, Moves, Source, real_path, root_of};
use kavach_lexer::TokenKind;
use kavach_resolver::DefKind;
use std::path::{Path, PathBuf};

/// What a move or a delete does, by paths from the current folder.
#[derive(Debug, Default, PartialEq)]
pub struct Moved {
    /// What gets another path, and the new one.
    pub moved: Vec<(String, String)>,
    /// The other files that change, and in how many places.
    pub changed: Vec<(String, usize)>,
}

/// Moves the file or folder at `from` to `to`, and saves it when `save`.
pub fn move_files(from: &str, to: &str, save: bool) -> Result<Moved, Refused> {
    let plan = Plan::new(from, to)?;
    let programs = match &plan.root {
        Some(root) => {
            let moves_one = |all: &[Source], _: &Path| {
                plan.has_others
                    || all
                        .iter()
                        .any(|s| plan.moves.path(Path::new(&s.path)).is_some())
            };
            without_errors(compiled(programs_of(root, |s| plan.touches(s), moves_one)?))?
        }
        None => Vec::new(),
    };
    let mut edits = Edits::new();
    // Embedded files are read where they are now, so these come later.
    let mut embeds = Edits::new();
    for p in &programs {
        plan.names(&p.compiled, &mut edits);
        plan.embeds(&p.compiled, &mut embeds);
    }
    plan.check(&programs, &edits)?;
    for (path, more) in embeds {
        list_of(&mut edits, &path).extend(more);
    }
    plan.finish(edits, save)
}

/// A move, before any file is read.
pub(super) struct Plan {
    /// The project's folder, if it is in one.
    root: Option<PathBuf>,
    top: PathBuf,
    pub(super) moves: Moves,
    /// What is moved on the disk: the file or folder asked for, the tests
    /// beside it, and its found cases.
    disk: Vec<(PathBuf, PathBuf)>,
    /// Whether files that aren't Kavach's move too: they may be embedded.
    has_others: bool,
}

impl Plan {
    fn new(from: &str, to: &str) -> Result<Plan, Refused> {
        if !Path::new(from).exists() {
            return refuse(format!("there is no file or folder `{from}`"));
        }
        let top = top_folder(Some(from))?;
        // Into a folder that is there, as every `mv` does.
        let mut shown_to = to.trim_end_matches('/').to_string();
        if Path::new(to).is_dir() && !super::same_file(from, to) {
            let name = Path::new(from).file_name().unwrap_or_default();
            shown_to = format!("{shown_to}/{}", name.to_string_lossy());
        }
        let (old, new) = (real_path(Path::new(from)), real_path(Path::new(&shown_to)));
        not_own(&top, &old, from)?;
        not_own(&top, &new, &shown_to)?;
        // `Orders.kav` to `orders.kav` is one file where case is no matter.
        if new.exists() && !super::same_file(from, &shown_to) || new == old {
            return refuse(format!("{shown_to} is there already"));
        }
        if new.starts_with(&old) {
            return refuse(format!("{shown_to} is inside {from}"));
        }
        // `canonicalize` keeps the case a file has now.
        let new = match Path::new(&shown_to).file_name() {
            Some(name) => new.with_file_name(name),
            None => new,
        };
        let is_kav = |p: &Path| p.extension().is_some_and(|x| x == "kav");
        if old.is_file() && (is_kav(&old) != is_kav(&new) || is_test(&old) != is_test(&new)) {
            return refuse(format!(
                "{from} and {shown_to} are different kinds of files"
            ));
        }
        let package = |p: &Path| {
            let root = root_of(p);
            root.join("kavach.toml").is_file().then_some(root)
        };
        let root = package(&old);
        if root != package(&new) {
            return refuse(format!(
                "{from} and {shown_to} are in different packages: only a move inside one is made"
            ));
        }
        let layout = root
            .as_deref()
            .map(Layout::of)
            .transpose()
            .map_err(Refused::Asked)?;
        holds_more(&old, layout.as_ref(), from)?;
        let mut plan = Plan {
            root,
            top,
            moves: Moves::default(),
            disk: vec![(old.clone(), new.clone())],
            has_others: false,
        };
        if let Some(test) = test_beside(&old).filter(|t| t.is_file()) {
            plan.disk.push((test, new.with_extension("test.kav")));
        } else if is_test(&old) && old.is_file() {
            let module = old.to_string_lossy().replace(".test.kav", ".kav");
            if Path::new(&module).is_file() {
                return refuse(format!(
                    "{from} is the tests of the module beside it, and moves with it"
                ));
            }
        }
        plan.moves.paths = plan.disk.clone();
        if let Some(layout) = layout {
            plan.modules(&layout)?;
        }
        Ok(plan)
    }

    /// Whether the test file `s` moves, or names a module that does or the
    /// name it gets.
    fn touches(&self, s: &Source) -> bool {
        let last = |m: &str| m.rsplit('.').next().unwrap_or(m).to_string();
        let modules = self.moves.modules.iter();
        let names: Vec<String> = modules.flat_map(|(a, b)| [last(a), last(b)]).collect();
        // A library's root is named by its package.
        self.has_others
            || self
                .moves
                .modules
                .iter()
                .any(|(a, b)| a == "lib" || b == "lib")
            || self.moves.path(Path::new(&s.path)).is_some()
            || writes(s, &names)
    }

    /// Finds the modules that get another name, and their found cases.
    fn modules(&mut self, layout: &Layout) -> Result<(), Refused> {
        let files: Vec<PathBuf> = self
            .disk
            .iter()
            .flat_map(|(old, _)| all_files(old))
            .collect();
        for old in files {
            let Some(new) = self.moves.path(&old) else {
                continue;
            };
            let is_kav = old.extension().is_some_and(|x| x == "kav");
            self.has_others |= !is_kav;
            if !is_kav || is_test(&old) {
                continue;
            }
            let names = (layout.module_of(&old), layout.module_of(&new));
            if layout.holds(&new) {
                for part in names.1.split('.') {
                    if let Some(why) = crate::rename::unfit(part, false) {
                        return refuse(format!("no module can have the name `{}`: {why}", names.1));
                    }
                }
            }
            let found = (layout.found_file(&old), layout.found_file(&new));
            if found.0.is_file() && found.0 != found.1 {
                self.disk.push(found);
            }
            self.moves.modules.push(names);
        }
        Ok(())
    }

    /// The name the module of the file at `path` gets in a program that
    /// names it `module`: a dependency's has its package's name before it.
    fn module(&self, path: &str, module: &str) -> Option<(String, String)> {
        let new = self.moves.path(Path::new(path))?;
        let root = self.root.as_deref()?;
        let layout = Layout::of(root).ok()?;
        let (old, new) = (
            layout.module_of(&real_path(Path::new(path))),
            layout.module_of(&new),
        );
        module.ends_with(&old).then_some((old, new))
    }

    /// The edits that make the program `c` name its modules the new way.
    fn names(&self, c: &Compiled, edits: &mut Edits) {
        let res = &c.resolution;
        for item in c.own_items() {
            let ItemKind::Use(u) = &item.kind else {
                continue;
            };
            let segs = &u.path.segments;
            let current = res.module_at(item.span.start);
            let whole = res.module_named(current, segs);
            let (module, length) = match whole {
                Some(m) => (m, segs.len()),
                None => match res.module_named(current, &segs[..segs.len() - 1]) {
                    Some(m) => (m, segs.len() - 1),
                    None => continue,
                },
            };
            let of = &res.modules[module];
            let (path, _) = super::place(
                c,
                kavach_ast::Span::new(of.start as usize, of.start as usize),
            );
            let Some((old, new)) = self.module(&path, &of.name) else {
                continue;
            };
            if old == new {
                continue;
            }
            // What is written may have the package's name before it.
            let count = old.split('.').count();
            let Some(first) = length.checked_sub(count) else {
                continue;
            };
            let (first, last) = (&segs[first], &segs[length - 1]);
            let (from, to) = (first.span.start as usize, last.span.end as usize);
            let named = |text: &str| text.rsplit('.').next().unwrap_or(text).to_string();
            let (was, now) = (named(&old), named(&new));
            let brings = whole.is_some() && u.names.is_empty() && u.alias.is_none();
            let mut text = new.clone();
            if brings && was != now {
                if self.has_word(c, item.span.start, &now) {
                    text = format!("{new} as {was}");
                } else {
                    self.uses(c, last, &now, edits);
                }
            }
            let at = text.len() - named(&text.replace(" as ", ".")).len();
            Edit::add(
                edits,
                c,
                from..to,
                text,
                Some((last.span.start as usize, at)),
            );
        }
    }

    /// Whether the file that holds `at` has the name `word` in it.
    fn has_word(&self, c: &Compiled, at: u32, word: &str) -> bool {
        let text = crate::navigate::file_text(c, at).0;
        let lexed = kavach_lexer::lex(text);
        let is = |t: &kavach_lexer::Token| t.kind == TokenKind::Ident && t.span.text(text) == word;
        lexed.tokens.iter().any(is)
    }

    /// Writes `now` wherever the module that `brought` brings in is named.
    fn uses(&self, c: &Compiled, brought: &Ident, now: &str, edits: &mut Edits) {
        let res = &c.resolution;
        let defs = res.defs.iter().enumerate();
        let is = |(_, d): &(usize, &kavach_resolver::Def)| {
            d.kind == DefKind::Module && d.span == Some(brought.span)
        };
        for (def, _) in defs.filter(is) {
            for (at, _) in res.uses.iter().filter(|(_, d)| **d == def) {
                let at = *at as usize;
                let end = at + brought.name.len();
                if at != brought.span.start as usize && c.src.get(at..end) == Some(&brought.name) {
                    Edit::add(edits, c, at..end, now.to_string(), None);
                }
            }
        }
    }

    /// The edits that make `embed("…")` and a tag's `schema` name moved
    /// files the new way.
    fn embeds(&self, c: &Compiled, edits: &mut Edits) {
        for (span, file) in &c.embed_links {
            let Some(new) = self.moves.path(file).filter(|_| c.is_own(span.start)) else {
                continue;
            };
            let root = real_path(&root_of(file));
            if let Ok(below) = new.strip_prefix(&root) {
                let text = below.to_string_lossy().replace('\\', "/");
                let at = span.start as usize..span.end as usize;
                Edit::add(edits, c, at, format!("{text:?}"), None);
            }
        }
    }

    /// Refused when a `use` of a name, like `use shop.first`, would be the
    /// new module `shop.first` instead (spec 10.2).
    fn names_hidden(&self, c: &Compiled) -> Result<(), Refused> {
        for item in c.own_items() {
            let ItemKind::Use(u) = &item.kind else {
                continue;
            };
            let segs = &u.path.segments;
            let path: Vec<&str> = segs.iter().map(|s| s.name.as_str()).collect();
            let path = path.join(".");
            let current = c.resolution.module_at(item.span.start);
            if self.moves.modules.iter().any(|(_, new)| *new == path)
                && c.resolution.module_named(current, segs).is_none()
            {
                return refuse(format!(
                    "`use {path}` means a name already, and would mean the new module"
                ));
            }
        }
        Ok(())
    }

    /// Compiles the programs as they will be: no new error, and every name
    /// means what it did.
    fn check(&self, programs: &[Program], edits: &Edits) -> Result<(), Refused> {
        for c in programs.iter().map(|p| &p.compiled) {
            self.names_hidden(c)?;
        }
        let after = programs.iter().map(|p| {
            let sources = p.sources.iter().map(|s| {
                let mut s = edited(s, edits);
                if let Some(new) = self.moves.path(Path::new(&s.path)) {
                    if let Some((old, new)) = self.module(&s.path, &s.module) {
                        let package = s.module.len() - old.len();
                        s.module.replace_range(package.., &new);
                    }
                    s.path = shown(&new);
                }
                s
            });
            Found {
                sources: sources.collect(),
                options: self.moves.options(&p.options),
                root: None,
                apart: Vec::new(),
            }
        });
        let after = compiled(after.collect());
        for (before, after) in programs.iter().zip(after) {
            let after = compared(&before.compiled, after.compiled, &[])?;
            let to = |path: &str| match self.moves.path(Path::new(path)) {
                Some(new) => shown(&new),
                None => path.to_string(),
            };
            if let Some(name) = same_meaning(&before.compiled, &after, edits, to, None) {
                return refuse(format!(
                    "`{name}` would mean something else after the move: nothing was changed"
                ));
            }
        }
        Ok(())
    }

    /// The settings that change, then the saving.
    fn finish(self, mut edits: Edits, save: bool) -> Result<Moved, Refused> {
        let mut out = Moved::default();
        let mut swaps = Vec::new();
        for (path, list) in &mut edits {
            let real = real_path(Path::new(path));
            let text = read(&real)?;
            Edit::in_order(list);
            swaps.push(Swap {
                path: real,
                after: Some(Edit::apply(&text, list)),
                before: Some(text),
            });
            out.changed.push((shown(Path::new(path)), list.len()));
        }
        let home = self.root.as_deref().map(kavach_driver::workspace::home);
        let mut tomls: Vec<&PathBuf> = self.root.iter().chain(&home).collect();
        tomls.dedup();
        for root in tomls {
            let file = root.join("kavach.toml");
            let text = read(&file)?;
            let new = self.moves.settings(root, &text);
            if new != text {
                out.changed.push((shown(&file), 1));
                swaps.push(Swap {
                    path: real_path(&file),
                    before: Some(text),
                    after: Some(new),
                });
            }
        }
        out.moved = (self.disk.iter())
            .map(|(old, new)| (shown(old), shown(new)))
            .collect();
        if save {
            let change = Change {
                swaps,
                moves: self.disk,
                gone: Vec::new(),
            };
            saved::save(&self.top, &change).map_err(Refused::Asked)?;
        }
        Ok(out)
    }
}
