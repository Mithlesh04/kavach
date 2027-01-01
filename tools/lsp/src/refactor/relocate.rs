// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach move` of a declaration to another module (spec 13.13): its
//! text, the `use`s it needs there, and every place that names it.

use super::item_text::{file_of, item_named, place_for_use, trimmed_end};
use super::own_files::{moved_found, read, refuse, shown};
use super::programs::{Found, Program, compared, compiled, programs_of, without_errors, writes};
use super::saved::{self, Change, Swap};
use super::shifted::{Edit, Edits, Relocated, edited, same_meaning, with_ends};
use super::{Moved, Refused, declared_in, place, same_file, top_folder};
use kavach_driver::{Compiled, Layout, Moves, Source, SourceFile, real_path, root_of};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Moves the declaration `full`, as `declared` names it, of the file `from`
/// to the end of the file `to`, which is made when it isn't there.
pub fn move_declaration(
    full: &str,
    from: &str,
    to: &str,
    save: bool,
) -> Result<(Moved, Vec<String>), Refused> {
    let root = root_of(Path::new(from));
    if !root.join("kavach.toml").is_file() || root != root_of(Path::new(to)) {
        return refuse(format!("{from} and {to} are not in one project"));
    }
    let layout = Layout::of(&root).map_err(Refused::Asked)?;
    if !layout.holds(&root_path(to)) || !to.ends_with(".kav") || to.ends_with(".test.kav") {
        return refuse(format!("{to} is no module of the project"));
    }
    if same_file(from, to) {
        return refuse(format!("`{full}` is in it already"));
    }
    // A test file that names none of these can't see the move.
    let stem = |path: &str| {
        Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
    };
    let simple = full.rsplit('.').next().map(str::to_string);
    let names: Vec<String> = [simple, stem(from), stem(to)]
        .into_iter()
        .flatten()
        .collect();
    let has = |s: &Source| writes(s, &names);
    let of_it = |all: &[Source], _: &Path| all.iter().any(|s| same_file(&s.path, from));
    let programs = without_errors(compiled(programs_of(&root, has, of_it)?))?;
    let is_home = |p: &Program| {
        let mut sources = p.sources.iter();
        sources.any(|s| s.package.is_empty() && same_file(&s.path, from))
    };
    let Some(home) = programs.iter().find(|p| is_home(p)) else {
        return refuse(format!("{from} is in no program here"));
    };
    let mut go = Relocation::new(home, full, from, to, &layout)?;
    go.arrive(&home.compiled)?;
    for p in &programs {
        go.users(&p.compiled)?;
    }
    go.leave(&home.compiled)?;
    go.make_pub(&home.compiled);
    go.check(&programs)?;
    go.finish(&layout, save)
}

/// Whether `a` and `b` are one file, which may not be there yet.
fn same_path(a: &str, b: &str) -> bool {
    real_path(Path::new(a)) == real_path(Path::new(b))
}

fn root_path(path: &str) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.into())
}

pub(super) struct Relocation {
    /// The declaration's name.
    pub(super) name: String,
    pub(super) from: String,
    pub(super) to: String,
    /// Its bytes in the file `from`, and the text there.
    pub(super) at: (usize, usize),
    pub(super) text: String,
    /// Where its name is in `from`.
    pub(super) named: usize,
    /// The new module, as its own package names it.
    pub(super) module: String,
    pub(super) edits: Edits,
    /// The edits inside the declaration.
    pub(super) inner: Vec<Edit>,
    /// The `use` lines each file gets.
    pub(super) added: BTreeMap<String, Vec<String>>,
    /// Whether it must be `pub`, and is.
    pub(super) needs_pub: bool,
    pub(super) is_pub: bool,
    /// Whether it goes above the other declarations: a constant is worked
    /// out before those below it (spec 1.13).
    pub(super) top: bool,
    /// The names that are `pub` now and weren't.
    pub(super) made_pub: Vec<String>,
}

impl Relocation {
    fn new(
        home: &Program,
        full: &str,
        from: &str,
        to: &str,
        layout: &Layout,
    ) -> Result<Self, Refused> {
        let c = &home.compiled;
        let Some((item, name)) = item_named(c, full, from) else {
            return refuse(format!(
                "only a whole declaration of a module moves to another: a function, a type, a constant, an interface, a capability, an agent or a literal; `{full}` is none"
            ));
        };
        let simple = name.text(&c.src).to_string();
        if simple == "main" {
            return refuse("`main` stays where the program starts (spec 10.3)");
        }
        let there = std::fs::read_to_string(to).unwrap_or_default();
        let there = declared_in(&kavach_parser::parse(&there).file.items, "");
        if there.iter().any(|d| d.full == format!(".{simple}")) {
            return refuse(format!("{to} has a `{simple}` already"));
        }
        let base = item.span.start as usize - place(c, item.span).1;
        let end = trimmed_end(c, item.span);
        Ok(Relocation {
            name: simple,
            from: file_of(c, item.span.start),
            to: match Self::bytes(c, to) {
                Some(_) => (c.files.iter().find(|f| same_file(&f.path, to)))
                    .map_or_else(|| to.to_string(), |f| f.path.clone()),
                None => to.to_string(),
            },
            at: (item.span.start as usize - base, end - base),
            text: c.src[item.span.start as usize..end].to_string(),
            named: name.start as usize - base,
            module: match same_file(&layout.lib.to_string_lossy(), to) {
                true => kavach_driver::deps::own_name(&layout.root).unwrap_or_default(),
                false => layout.module_of(&root_path(to)),
            },
            edits: Edits::new(),
            inner: Vec::new(),
            added: BTreeMap::new(),
            needs_pub: false,
            is_pub: item.is_pub,
            top: matches!(item.kind, kavach_ast::ItemKind::Stmt(_)),
            made_pub: Vec::new(),
        })
    }

    /// The bytes of the file `path` in `c`, if `c` has it.
    pub(super) fn bytes(c: &Compiled, path: &str) -> Option<Range<usize>> {
        let named = |f: &SourceFile| !f.only_counted && f.path == path;
        let is = |f: &SourceFile| !f.only_counted && same_file(&f.path, path);
        let i = (c.files.iter().position(named)).or_else(|| c.files.iter().position(is))?;
        let end = c.files.get(i + 1).map_or(c.src.len(), |f| f.start as usize);
        Some(c.files[i].start as usize..end)
    }

    /// The bytes of the module the file `path` is of: a module and its
    /// tests share their names and their `use`s (spec 11.8).
    pub(super) fn module_bytes(c: &Compiled, path: &str) -> Range<usize> {
        let Some(at) = Self::start(c, path) else {
            return 0..0;
        };
        let m = &c.resolution.modules[c.resolution.module_at(at as u32)];
        m.start as usize..m.end as usize
    }

    /// Where the file `path` of `c` starts, if `c` has it.
    pub(super) fn start(c: &Compiled, path: &str) -> Option<usize> {
        Some(Self::bytes(c, path)?.start)
    }

    /// Its bytes in `c`, none where `c` hasn't its file. Worked out once for
    /// many names, as finding the file asks the system.
    pub(super) fn held(&self, c: &Compiled) -> Range<usize> {
        Self::start(c, &self.from).map_or(0..0, |base| self.at.0 + base..self.at.1 + base)
    }

    /// The new module's name in the program `c`, where its package may be a
    /// dependency's.
    pub(super) fn module_in(&self, c: &Compiled) -> String {
        let at = Self::start(c, &self.from).unwrap_or(0);
        let of = &c.resolution.modules[c.resolution.module_at(at as u32)];
        match of.package.is_empty() || self.module == of.package {
            true => self.module.clone(),
            false => format!("{}.{}", of.package, self.module),
        }
    }

    pub(super) fn add(&mut self, path: &str, line: String) {
        let known = self.added.keys().find(|k| same_file(k, path)).cloned();
        let lines = self
            .added
            .entry(known.unwrap_or_else(|| path.to_string()))
            .or_default();
        if !lines.contains(&line) {
            lines.push(line);
        }
    }

    /// Every edit: the declaration out of its file and into the other, and
    /// the `use` lines.
    fn all_edits(&self) -> Result<(Edits, Relocated), Refused> {
        let mut edits = self.edits.clone();
        let mut put = |path: &str, edit: Edit| {
            let known = edits.keys().find(|k| same_file(k, path)).cloned();
            let list = edits
                .entry(known.unwrap_or_else(|| path.to_string()))
                .or_default();
            list.push(edit);
        };
        let plain = |from: usize, to: usize, text: String| Edit {
            from,
            to,
            text,
            name: None,
        };
        let to_text = std::fs::read_to_string(&self.to).unwrap_or_default();
        let (to_at, to_first) = match self.top {
            true => place_for_use(&to_text),
            false => (to_text.trim_end().len(), false),
        };
        let mut with_code = String::new();
        for (path, lines) in &self.added {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let (at, first) = place_for_use(&text);
            let lines: String = lines.iter().map(|l| format!("{l}\n")).collect();
            // In a file with nothing below its `use`s, one text goes in.
            if same_path(path, &self.to) && (self.top || text[at..].trim().is_empty()) {
                with_code = lines;
                continue;
            }
            let blank = if first { "\n" } else { "" };
            let text = with_ends(&format!("{lines}{blank}"), text.contains("\r\n"));
            put(path, plain(at, at, text));
        }
        let from_text = read(Path::new(&self.from))?;
        let (start, mut end) = self.at;
        // Its line end, and the blank line after it, or the one before.
        let line_end = |at: usize| {
            let rest = &from_text[at..];
            rest.find('\n')
                .filter(|i| rest[..*i].trim().is_empty())
                .map_or(at, |i| at + i + 1)
        };
        let after = line_end(end);
        end = if after > end { line_end(after) } else { after };
        let rest = from_text[end..].trim().is_empty();
        let start_line = match rest {
            true => {
                from_text[..start].trim_end().len()
                    + usize::from(!from_text[..start].trim().is_empty())
            }
            false => start,
        };
        put(&self.from, plain(start_line.min(start), end, String::new()));
        let code = Edit::apply(&self.text, &self.inner);
        let windows = to_text.contains("\r\n");
        // Below the `use`s, above the first declaration, or last of all.
        let alone = to_text.trim().is_empty();
        let (before, after, end) = match self.top {
            _ if alone => ("", "", to_text.len()),
            true if to_first => ("", "\n", to_at),
            true => ("", "", to_at),
            false => ("\n", "", to_text.len()),
        };
        let blank = match with_code.is_empty() && (alone || to_first) {
            true => "",
            false => "\n",
        };
        let head = with_ends(&format!("{before}{with_code}{blank}"), windows);
        let text = with_ends(&format!("{code}\n{after}"), windows);
        put(&self.to, plain(to_at, end, format!("{head}{text}")));
        let relocated = Relocated {
            from: self.from.clone(),
            at: self.at,
            to: self.to.clone(),
            code,
            inner: self.inner.clone(),
            edit: (to_at, head.len()),
            windows,
        };
        Ok((edits, relocated))
    }

    fn check(&self, programs: &[Program]) -> Result<(), Refused> {
        let (edits, relocated) = self.all_edits()?;
        let is_new = !Path::new(&self.to).is_file();
        let after = programs.iter().map(|p| {
            let mut sources: Vec<Source> = p.sources.iter().map(|s| edited(s, &edits)).collect();
            if let (true, Some(old)) = (
                is_new,
                sources.iter().find(|s| same_file(&s.path, &self.from)),
            ) {
                let text = edits.iter().find(|(path, _)| **path == self.to);
                let new = Source {
                    path: self.to.clone(),
                    module: self.module_in(&p.compiled),
                    text: text.map_or(String::new(), |(_, list)| Edit::apply("", list)),
                    package: old.package.clone(),
                };
                kavach_driver::add_source(&mut sources, new);
            }
            Found {
                sources,
                options: p.options.clone(),
                root: None,
            }
        });
        for (p, after) in programs.iter().zip(compiled(after.collect())) {
            let after = compared(&p.compiled, after.compiled, &[])?;
            let same = |path: &str| path.to_string();
            if let Some(name) = same_meaning(&p.compiled, &after, &edits, same, Some(&relocated)) {
                return refuse(format!(
                    "`{name}` would mean something else after the move: nothing was changed"
                ));
            }
        }
        Ok(())
    }

    fn finish(self, layout: &Layout, save: bool) -> Result<(Moved, Vec<String>), Refused> {
        let (edits, _) = self.all_edits()?;
        let mut out = Moved::default();
        let mut swaps = Vec::new();
        for (path, mut list) in edits {
            let real = real_path(Path::new(&path));
            let before = real.is_file().then(|| read(&real)).transpose()?;
            Edit::in_order(&mut list);
            out.changed.push((shown(&real), list.len()));
            swaps.push(Swap {
                path: real,
                after: Some(Edit::apply(before.as_deref().unwrap_or(""), &list)),
                before,
            });
        }
        swaps.extend(moved_found(layout, &self.from, &self.to, &self.name)?);
        let old = layout.module_of(&root_path(&self.from));
        let moves = Moves {
            paths: Vec::new(),
            modules: vec![(
                format!("{old}.{}", self.name),
                format!("{}.{}", self.module, self.name),
            )],
        };
        let file = layout.root.join("kavach.toml");
        let text = read(&file)?;
        let new = moves.settings(&layout.root, &text);
        if new != text {
            out.changed.push((shown(&file), 1));
            swaps.push(Swap {
                path: real_path(&file),
                before: Some(text),
                after: Some(new),
            });
        }
        out.moved.push((
            format!("{old}.{}", self.name),
            format!("{}.{}", self.module, self.name),
        ));
        if save {
            let change = Change {
                swaps,
                ..Change::default()
            };
            saved::save(&top_folder(Some(&self.from))?, &change).map_err(Refused::Asked)?;
        }
        Ok((out, self.made_pub))
    }
}
