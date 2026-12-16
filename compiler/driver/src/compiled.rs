// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where things are in a compiled program: the file and line of a byte
//! offset, the program's own items, and its messages rendered.

use crate::render::{display_path, render_at};
use crate::std_modules::is_builtin;
use crate::{Compiled, Severity, SourceFile};
use kavach_ast::Item;

impl Compiled {
    pub fn has_errors(&self) -> bool {
        self.messages.iter().any(|m| m.severity == Severity::Error)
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
        self.src[..offset as usize].matches('\n').count() + 1
    }
}
