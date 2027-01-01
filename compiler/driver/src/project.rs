// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Projects with several files (spec 10.1–10.3). All files are parsed as
//! one source, so every later stage keeps working on one tree; the file
//! table maps positions back to files, and `orders.total` is rewritten
//! to the name `total` once the resolver has linked it.

use crate::Layout;
use kavach_ast::visit::{VisitMut, walk_expr, walk_type};
use kavach_ast::{Expr, ExprKind, File, TypeExpr, TypeKind};
use kavach_resolver::{DefKind, Diagnostic, MODULES_ARE, Resolution};
use std::path::{Path, PathBuf};

/// One file of a program: its path, its module name and its text, and
/// the package it belongs to: empty for the program's own files, else a
/// dependency's name (spec 10.12).
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub path: String,
    pub module: String,
    pub text: String,
    pub package: String,
}

impl Source {
    /// The file at `path` with the text `text`, as a program of its own:
    /// its module is named after the file.
    pub fn single(path: &str, text: &str) -> Source {
        let module = Path::new(path)
            .file_stem()
            .map_or("main".into(), |s| s.to_string_lossy().to_string());
        Source {
            path: path.to_string(),
            module,
            text: text.to_string(),
            package: String::new(),
        }
    }
}

/// Where a file starts in the combined source.
#[derive(Clone, Debug)]
pub struct SourceFile {
    pub path: String,
    pub start: u32,
    /// The combined source's line where this file's first line is.
    pub first_line: usize,
    /// No part of the program: another file that is longer than `[limits]`
    /// allows (spec 12.1), after every file of it.
    pub only_counted: bool,
}

/// What a project's files are read for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The program, as `run`, `build` and `check` take it.
    Program,
    /// The library alone, as `build --lib` takes it: the file asked for is
    /// its root, and the main file is left out, as in a dependency (10.12).
    Library,
    /// The program and its stories, as `kavach test` takes it (spec 11.9).
    Tests,
}

/// The files of the program the file at `asked` belongs to, its entry
/// first: every `.kav` file in the project's source folder (`Layout`, spec
/// 10.3), and `asked` itself when it is a story in the tests folder (spec
/// 11.8). `None` if it is in neither.
pub fn project_sources(asked: &Path) -> Option<Vec<Source>> {
    sources_for(asked, Part::Program)
}

/// As `project_sources`, for `part` of the project.
pub fn sources_for(asked: &Path, part: Part) -> Option<Vec<Source>> {
    let full = std::fs::canonicalize(asked).ok()?;
    let root = full.ancestors().find(|d| d.join("kavach.toml").is_file())?;
    let layout = Layout::of(root).ok()?;
    let story = layout.holds_story(&full);
    if !story && !layout.holds(&full) {
        return None;
    }
    // An application starts at its main file, whichever is asked for (spec
    // 10.3). Without one, the file asked for may be a program of its own.
    let entry = match part {
        Part::Library => &full,
        _ if layout.main.is_file() => &layout.main,
        _ if story => layout.entry(),
        _ => &full,
    };
    let mut files = layout.sources();
    files.retain(|f| f != entry && (part != Part::Library || *f != layout.main));
    if entry.is_file() {
        files.insert(0, entry.to_path_buf());
    }
    let source = |f: &PathBuf| {
        Some(Source {
            path: match *f == full {
                true => asked.to_string_lossy().to_string(),
                false => named_as(asked, &full, root, f)?.replace('\\', "/"),
            },
            module: layout.module_of(f),
            text: std::fs::read_to_string(f).ok()?,
            package: String::new(),
        })
    };
    let mut sources = with_tests_beside(files.iter().map(source).collect::<Option<_>>()?);
    // A library's root is named after its package, as it is where the
    // package is a dependency, so `use shapes` means the same in both.
    if let (true, Some(name)) = (layout.lib.is_file(), crate::deps::own_name(root)) {
        let lib = layout.module_of(&layout.lib);
        for s in sources.iter_mut().filter(|s| s.module == lib) {
            s.module.clone_from(&name);
        }
    }
    let stories = match part {
        Part::Tests if full == layout.entry() => layout.stories(),
        _ if story => beside(&full),
        _ => Vec::new(),
    };
    sources.extend(with_tests_beside(
        stories.iter().map(source).collect::<Option<_>>()?,
    ));
    sources.extend(crate::deps::sources(root));
    Some(sources)
}

/// Puts `new`, a file of the project that isn't on the disk yet, among
/// `sources`, the project's (`sources_for`).
pub fn add_source(sources: &mut Vec<Source>, new: Source) {
    let own = sources.iter().take_while(|s| s.package.is_empty()).count();
    let deps = sources.split_off(own);
    sources.push(new);
    *sources = with_tests_beside(std::mem::take(sources));
    sources.extend(deps);
}

/// The path of the file `f` of the project at `root`, written as `asked` is,
/// which names `full`: from the same place, so that a message says
/// `src/orders.kav` whichever file was asked for.
fn named_as(asked: &Path, full: &Path, root: &Path, f: &Path) -> Option<String> {
    let (rel, of_root) = (full.strip_prefix(root).ok()?, f.strip_prefix(root).ok()?);
    let depth = rel.components().count();
    let folder = asked.parent().unwrap_or(Path::new(""));
    let path = match f.strip_prefix(full.parent()?) {
        _ if asked.ends_with(rel) => asked.ancestors().nth(depth)?.join(of_root),
        Ok(below) => folder.join(below),
        Err(_) if asked.is_absolute() => f.to_path_buf(),
        Err(_) => folder.join("../".repeat(depth - 1)).join(of_root),
    };
    Some(path.to_string_lossy().to_string())
}

/// The file at `path` and its module's other one: `orders.test.kav` beside
/// `orders.kav`.
fn beside(path: &Path) -> Vec<PathBuf> {
    let name = path.to_string_lossy();
    let stem = name.strip_suffix(".test.kav");
    let stem = stem.unwrap_or(name.strip_suffix(".kav").unwrap_or(&name));
    ["kav", "test.kav"]
        .map(|end| PathBuf::from(format!("{stem}.{end}")))
        .into_iter()
        .filter(|f| f.is_file())
        .collect()
}

/// `sources` with each test file right after its module's file, so the two
/// make one range of the source (`compile_sources`).
fn with_tests_beside(sources: Vec<Source>) -> Vec<Source> {
    let is_test = |s: &Source| s.path.ends_with(".test.kav");
    let (tests, mut ordered): (Vec<Source>, Vec<Source>) = sources.into_iter().partition(is_test);
    for t in tests {
        match ordered.iter().position(|s| s.module == t.module) {
            Some(i) => ordered.insert(i + 1, t),
            None => ordered.push(t),
        }
    }
    ordered
}

/// Says how to bring in a module the program at `entry` doesn't have,
/// where the resolver can't tell: a standard one used without its `use`
/// (`ai.spent(…)`) or named without its `std.`, and any other in a file of no project, whose neighbours are not its
/// modules (spec 10.1, 10.3).
pub(crate) fn missing_modules(errors: &mut [Diagnostic], src: &str, entry: &str) {
    let entry = Path::new(entry);
    for e in errors {
        let path = &src[e.span.start as usize..e.span.end as usize];
        let name = path.split('.').next().unwrap_or(path);
        let beside = entry.with_file_name(format!("{name}.kav")).is_file();
        let standard = crate::std_module_names().contains(&format!("std.{name}"));
        let used = src[e.span.end as usize..].starts_with('.');
        if used && standard && !beside && e.message == format!("`{name}` is not defined") {
            e.message += &format!(
                ": for the standard library's module, write `use std.{name}` at the top of the file (spec 10.2)"
            );
            continue;
        }
        // A standard module is meant before one with a name close to it.
        let near = (standard && !beside)
            .then(|| e.message.find(": did you mean `use "))
            .flatten();
        let head = match near {
            Some(at) => &e.message[..at + 2],
            None => match e.message.strip_suffix(MODULES_ARE) {
                Some(head) => head,
                None => continue,
            },
        };
        let why = if standard && !beside {
            format!("for the standard library's, write `use std.{path}` (spec 10.2)")
        } else if !crate::root_of(entry).join("kavach.toml").is_file() {
            "this file is in no project (no folder above it has a `kavach.toml`), so it can use only `std` modules. Run `kavach new my-app`, put your files in `my-app/src/`, this one as `main.kav`, and mark what the others offer `pub` (spec 10.3)".to_string()
        } else {
            continue;
        };
        e.message = format!("{head}{why}");
    }
}

/// The resolver's messages name the usual files, `src/main.kav`: those of
/// the project at `entry`, when its `[layout]` says others (spec 10.3).
pub(crate) fn name_the_layout(errors: &mut [Diagnostic], entry: &str) {
    if errors.iter().all(|e| !e.message.contains("`src/")) {
        return;
    }
    let root = crate::root_of(Path::new(entry));
    let (Ok(own), usual) = (Layout::of(&root), Layout::usual(&root)) else {
        return;
    };
    let modules = match own.shown(&own.source) {
        folder if folder.is_empty() => "beside `kavach.toml`".to_string(),
        folder => format!("in `{folder}/`"),
    };
    let main = format!("`{}`", own.shown(&own.main));
    if own != usual {
        for e in errors {
            e.message = (e.message)
                .replace("in `src/`", &modules)
                .replace("`src/main.kav`", &main);
        }
    }
}

/// Rewrites `orders.total` and `orders.Order` (in values and in types) to
/// the plain names, which the resolver has already linked.
struct Qualified<'r> {
    res: &'r Resolution,
}

impl Qualified<'_> {
    fn is_module(&self, ident: &kavach_ast::Ident) -> bool {
        self.res
            .uses
            .get(&ident.span.start)
            .is_some_and(|d| self.res.defs[*d].kind == DefKind::Module)
    }

    /// `math.gcd` where `use std.math` names a standard library module
    /// written in Kavach that has `gcd` (the resolver linked it); not
    /// `math.sqrt`, which the runtime provides.
    fn is_std_member(&self, module: &kavach_ast::Ident, name: &kavach_ast::Ident) -> bool {
        let std = self.res.uses.get(&module.span.start);
        std.is_some_and(|d| self.res.module_defs.contains_key(d))
            && self.res.uses.contains_key(&name.span.start)
    }
}

impl VisitMut for Qualified<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Field { base, name, .. } = &e.kind
            && let ExprKind::Name(id) = &base.kind
            && (self.is_module(id) || self.is_std_member(id, name))
            // `shop.members()` (spec 14.32), when `shop` declares no
            // `members`: left for the checker to answer.
            && (name.name != "members" || self.res.uses.contains_key(&name.span.start))
        {
            e.kind = ExprKind::Name(name.clone());
            return;
        }
        walk_expr(self, e);
    }

    fn type_expr(&mut self, t: &mut TypeExpr) {
        if let TypeKind::Named { path, .. } = &mut t.kind
            && path.segments.len() > 1
            && self.is_module(&path.segments[0])
        {
            let last = path.segments.pop().expect("a name");
            path.segments = vec![last];
        }
        walk_type(self, t);
    }
}

pub(crate) fn unqualify(file: &mut File, res: &Resolution) {
    kavach_ast::visit::walk_file(&mut Qualified { res }, file);
}

/// Which file is the root of the library being compiled (spec 10.3): its
/// module has the package's name, and the others may be written after it
/// (10.12).
pub(crate) struct LibraryRoot(Option<PathBuf>);

impl LibraryRoot {
    pub fn of(entry: &str, library: bool) -> LibraryRoot {
        let root = crate::root_of(Path::new(entry));
        let layout = library.then(|| Layout::of(&root).ok()).flatten();
        LibraryRoot(layout.map(|l| l.lib))
    }

    pub fn is(&self, s: &Source) -> bool {
        let path = Path::new(&s.path);
        let usual = path.file_name() == Some("lib.kav".as_ref()) && !s.module.contains('.');
        let named = || std::path::absolute(path).is_ok_and(|p| self.0.as_ref() == Some(&p));
        s.package.is_empty() && (usual || named())
    }
}
