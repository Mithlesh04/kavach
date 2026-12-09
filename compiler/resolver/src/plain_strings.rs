// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A string in quotes is exactly what is written (spec 1.7, decision 0131).
//! One that looks like it wanted a template gets a warning that says to
//! write it in backticks: `"Hello, {name}"` where `name` is in scope, or
//! `"a\nb"` whose backslashes all look like escapes. Other languages'
//! ways to fill in a value get the same warning: `"$name"` and
//! `"\(name)"` in quotes, and `` `${name}` `` in a template, which fills
//! in `name` but writes the `$` too.

use crate::Diagnostic;
use crate::resolver::Resolver;
use kavach_ast::{Code, ExprKind, Span, StrPart};

impl Resolver {
    pub(crate) fn plain_string_hint(&mut self, span: Span, parts: &[StrPart]) {
        if self.plain_strings.binary_search(&span.start).is_err() {
            self.dollar_in_template(span, parts);
            return;
        }
        let [StrPart::Text(text)] = parts else {
            return;
        };
        let message = if let Some(name) = self.filled_name(text) {
            format!(
                "`{{{name}}}` in quotes is these characters: to fill in `{name}`, write the text in backticks, `` `…{{{name}}}…` `` (spec 1.7)"
            )
        } else if let Some((written, name)) = self.other_fill_in(text) {
            format!(
                "`{written}` in quotes is these characters: to fill in `{name}`, write the text in backticks, `` `…{{{name}}}…` `` (spec 1.7)"
            )
        } else if looks_escaped(text) {
            "a backslash in quotes is a backslash: for a line break or a tab, write the text in backticks, `` `first\\nsecond` `` (spec 1.7)".to_string()
        } else {
            return;
        };
        self.res.warnings.push(Diagnostic {
            code: Code::Check,
            message,
            span,
        });
    }

    /// `` `${name}` ``: JavaScript's way to fill in a value, which in
    /// Kavach fills in `name` and writes the `$` before it too.
    fn dollar_in_template(&mut self, span: Span, parts: &[StrPart]) {
        for pair in parts.windows(2) {
            if let [StrPart::Text(text), StrPart::Expr(e)] = pair
                && text.ends_with('$')
                && let ExprKind::Name(id) = &e.kind
            {
                let name = &id.name;
                self.res.warnings.push(Diagnostic {
                    code: Code::Check,
                    message: format!(
                        "`${{{name}}}` writes the `$` too, then fills in `{name}`: write `{{{name}}}` (spec 1.7)"
                    ),
                    span,
                });
                return;
            }
        }
    }

    /// The first `$name` or `\(name)` whose name is in scope, as written,
    /// with the name: Kotlin's and Swift's ways to fill in a value.
    fn other_fill_in<'t>(&self, text: &'t str) -> Option<(&'t str, &'t str)> {
        for (i, c) in text.char_indices() {
            let (start, close) = match c {
                '$' => (i + 1, false),
                '\\' if text[i + 1..].starts_with('(') => (i + 2, true),
                _ => continue,
            };
            let rest = &text[start..];
            let len = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let name = &rest[..len];
            let word = name.starts_with(|c: char| c.is_alphabetic() || c == '_');
            if !word || self.lookup(name).is_none() {
                continue;
            }
            let end = start + len;
            match close {
                false => return Some((&text[i..end], name)),
                true if text[end..].starts_with(')') => return Some((&text[i..=end], name)),
                true => {}
            }
        }
        None
    }

    /// The first `{name}` or `{name.field}`, not after a backslash, whose
    /// name is in scope.
    fn filled_name<'t>(&self, text: &'t str) -> Option<&'t str> {
        let mut rest = text;
        while let Some(i) = rest.find('{') {
            // `C:\temp\{name}`: a path, not a template.
            let after_backslash = rest[..i].ends_with('\\');
            rest = &rest[i + 1..];
            if after_backslash {
                continue;
            }
            let end = rest.find('}')?;
            let inside = &rest[..end];
            let first = inside.split('.').next().unwrap_or("");
            let word = |w: &str| {
                w.chars()
                    .next()
                    .is_some_and(|c| c.is_alphabetic() || c == '_')
                    && w.chars().all(|c| c.is_alphanumeric() || c == '_')
            };
            if inside.split('.').all(word) && self.lookup(first).is_some() {
                return Some(inside);
            }
        }
        None
    }
}

/// `"a\nb"`: every backslash is followed by `n`, `t` or `r`, and the text
/// isn't a Windows path (`C:\new`).
fn looks_escaped(text: &str) -> bool {
    let mut found = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 't' | 'r') => found = true,
                _ => return false,
            }
        }
    }
    found && !text.contains(":\\")
}
