// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where things are in a compiled program: the file and line of a byte
//! offset, the program's own items, and its messages rendered.

use crate::render::{display_path, render_at};
use crate::std_modules::is_builtin;
use crate::{Compiled, Message, Severity, SourceFile};
use kavach_ast::{Code, Item};

impl Compiled {
    pub fn has_errors(&self) -> bool {
        self.messages.iter().any(|m| m.severity == Severity::Error)
    }

    /// Whether a warning stops `kavach build --release` (spec 12.7): any but
    /// the length of a file in no project, which nothing could allow (12.1).
    /// A function's length names the function; a file's has no width.
    pub fn has_release_warnings(&self) -> bool {
        let lone = self.config.root.is_none();
        let of_file = |m: &Message| m.code == Code::TooLong.as_str() && m.span.start == m.span.end;
        (self.messages.iter()).any(|m| m.severity == Severity::Warning && !(lone && of_file(m)))
    }

    /// All messages, rendered for a terminal.
    pub fn render(&self) -> String {
        self.messages
            .iter()
            .map(|m| {
                let f = self.file_at(m.span.start);
                render_at(&self.src, &display_path(&f.path), f.first_line, m)
            })
            .collect()
    }

    /// The file and line of a byte offset, the file as messages show it
    /// (`display_path`): for a panic's `at …` and `debug`.
    pub fn shown_location(&self, offset: u32) -> (String, usize) {
        let (path, line) = self.location(offset);
        (display_path(path), line)
    }

    fn file_at(&self, offset: u32) -> &SourceFile {
        let i = self
            .files
            .partition_point(|f| f.start <= offset)
            .saturating_sub(1);
        &self.files[i]
    }

    /// The items of the file the program names `path`, as it was given.
    pub fn items_in(&self, path: &str) -> &[Item] {
        let Some(k) = self.files.iter().position(|f| f.path == path) else {
            return &[];
        };
        let end = self.files.get(k + 1).map_or(u32::MAX, |f| f.start);
        let items = &self.file.items;
        let a = items.partition_point(|i| i.span.start < self.files[k].start);
        let b = items.partition_point(|i| i.span.start < end);
        &items[a..b]
    }

    /// The module whose tests `kavach test <path>` runs, and whose functions
    /// `--fn` names (spec 11.9, 10.9): the one of a project's file. `None`
    /// is the whole program: the project's main file, a library's root, and
    /// a file in no project.
    pub fn asked_module(&self, path: &str) -> Option<usize> {
        let layout = crate::Layout::of(self.config.root.as_deref()?).ok()?;
        let full = std::fs::canonicalize(path).ok()?;
        if full == layout.entry() || !(layout.holds(&full) || layout.holds_story(&full)) {
            return None;
        }
        let file = self.files.iter().find(|f| f.path == path)?;
        Some(self.resolution.module_at(file.start))
    }

    /// Why running the file at `path` would run nothing (spec 10.5): it has
    /// no `main` and no statements, or it is a module of a program that
    /// starts at another file. `None` when there is something to run.
    pub fn nothing_to_run(&self, path: &str) -> Option<String> {
        use kavach_ast::ItemKind;
        let items = self.items_in(path);
        let entry = self.files.first().is_none_or(|f| f.path == path);
        let starts = items.iter().any(|i| match &i.kind {
            ItemKind::Fn(f) => f.name.name == "main",
            ItemKind::Stmt(_) => true,
            _ => false,
        });
        if entry && (starts || items.is_empty()) {
            return None;
        }
        let tests = items.iter().any(|i| matches!(i.kind, ItemKind::Test(_)));
        let help = match (tests, entry) {
            (true, _) => "; `kavach test` runs its tests",
            (_, false) => "; `kavach run` runs the project's program",
            _ => "",
        };
        Some(format!(
            "{path} has no `fn main` and no statements, so there is nothing to run{help} (spec 10.5)"
        ))
    }

    /// The file and the line in it (1-based) of a byte offset.
    pub fn location(&self, offset: u32) -> (&str, usize) {
        let f = self.file_at(offset);
        (&f.path, self.line_of(offset) - f.first_line + 1)
    }

    /// The items of the program's own files, without the standard
    /// library modules it uses (`BUILTIN`): what tools show.
    pub fn own_items(&self) -> &[Item] {
        let n = self
            .file
            .items
            .partition_point(|i| self.is_own(i.span.start));
        &self.file.items[..n]
    }

    /// Whether the source at `offset` is in the program's own files, not
    /// in a standard library module (`BUILTIN`).
    pub fn is_own(&self, offset: u32) -> bool {
        let end = self
            .files
            .iter()
            .find(|f| is_builtin(&f.path) || f.only_counted)
            .map_or(u32::MAX, |f| f.start);
        // A dependency's code is its own package's to test (spec 10.12).
        let m = self.resolution.module_at(offset);
        let package = self.resolution.modules.get(m).map(|m| m.package.as_str());
        offset < end && package.is_none_or(str::is_empty)
    }

    /// Whether the source at `offset` is in a standard library module
    /// (`BUILTIN`): a panic there points at the program's call (5.6).
    pub fn in_std(&self, offset: u32) -> bool {
        is_builtin(&self.file_at(offset).path)
    }

    /// The 1-based line of a byte offset.
    pub fn line_of(&self, offset: u32) -> usize {
        self.line_ends.partition_point(|end| *end < offset) + 1
    }
}
