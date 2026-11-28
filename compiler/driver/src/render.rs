// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Messages rendered for a terminal, and source files' paths as messages
//! show them. Split from `lib.rs`.

use crate::std_modules::is_builtin;
use crate::{Message, Severity, relative_path};

/// Renders a message like this:
///
/// ```text
/// error: `totl` is not defined; did you mean `total`?
///  --> hello.kav:3:11
///   |
/// 3 |     print(totl)
///   |           ^^^^
/// ```
pub fn render(src: &str, path: &str, m: &Message) -> String {
    render_at(src, path, 1, m)
}

/// Like [`render`], for a file whose first line is line `first_line` of
/// `src`.
pub(crate) fn render_at(src: &str, path: &str, first_line: usize, m: &Message) -> String {
    let start = m.span.start as usize;
    let line_start = src[..start].rfind('\n').map_or(0, |i| i + 1);
    let line_end = src[start..].find('\n').map_or(src.len(), |i| start + i);
    let line_no = src[..start].matches('\n').count() + 2 - first_line;
    let col = src[line_start..start].chars().count() + 1;
    let end = (m.span.end as usize).clamp(start, line_end);
    let width = src[start..end].chars().count().max(1);
    let gutter = " ".repeat(line_no.to_string().len());
    let label = match m.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    // A `help:` line in the message goes under the code it is about.
    let (text, help) = match m.text.split_once("\nhelp: ") {
        Some((text, help)) => (text, format!("help: {help}\n")),
        None => (m.text.as_str(), String::new()),
    };
    format!(
        "{label}: {text}\n{gutter}--> {path}:{line_no}:{col}\n{gutter} |\n{line_no} | {}\n{gutter} | {}{}\n{help}\n",
        &src[line_start..line_end],
        " ".repeat(col - 1),
        "^".repeat(width)
    )
}

/// A source file as messages show it: a project's from where `kavach`
/// runs (`src/main.kav`), not from the disk's root; a standard library
/// module's as it is (`std/term.kav`).
pub fn display_path(path: &str) -> String {
    match is_builtin(path) {
        true => path.to_string(),
        false => relative_path(std::path::Path::new(path)),
    }
}
