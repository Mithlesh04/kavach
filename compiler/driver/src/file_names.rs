// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Files in the source folder that no file can `use`, as their names can't
//! be a module's (spec 10.1): `my-orders.kav`, `2nd.kav`, `agent.kav`; and
//! test files with no module beside them (spec 11.8).

use crate::project::Source;
use crate::{Layout, Message, Severity, SourceFile, is_name, root_of};
use kavach_ast::{Code, Span};
use kavach_lexer::{Keyword, letter_first};
use std::path::Path;

/// A warning at the start of each such file, with the name to give it. A
/// folder's name is told once. The file a program starts at and a library's
/// root need no name, and a test file (11.8) has its module's.
pub(crate) fn check(files: &[SourceFile], sources: &[Source]) -> Vec<Message> {
    let mut told: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for (f, s) in files.iter().zip(sources).skip(1) {
        let own = s.package.is_empty() && !s.module.contains('/');
        let wrong = || s.module.split('.').find(|part| !is_name(part));
        if !own || s.path.ends_with(".test.kav") {
            continue;
        }
        let Some(wrong) = wrong().filter(|_| !is_entry(&s.path)) else {
            continue;
        };
        let last = s.module.rsplit('.').next() == Some(wrong);
        if !last && told.contains(&wrong) {
            continue;
        }
        told.push(wrong);
        let (what, better) = (reason(wrong), better(wrong));
        let text = match last {
            true => format!(
                "no file can `use` `{wrong}.kav`: {what}, so it can't name a module. Rename it, as `{better}.kav` (spec 10.1)"
            ),
            false => format!(
                "no file can `use` the modules in the folder `{wrong}`: {what}, so it can't be part of a module's name. Rename it, as `{better}` (spec 10.1)"
            ),
        };
        out.push(Message {
            severity: Severity::Warning,
            code: Code::Style.as_str(),
            text,
            span: Span::new(f.start as usize, f.start as usize),
        });
    }
    out
}

/// Whether the file at `path` is its project's main file or its root.
fn is_entry(path: &str) -> bool {
    let path = Path::new(path);
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    Layout::of(&root_of(&full)).is_ok_and(|l| full == l.main || full == l.lib)
}

/// What is wrong with `name` (spec 1.5, 1.6).
fn reason(name: &str) -> String {
    if Keyword::lookup(name).is_some() {
        return format!("`{name}` is a keyword");
    }
    match name.chars().find(|c| !is_name(&format!("_{c}"))) {
        Some(' ') => "its name has a space".to_string(),
        Some(c) => format!("its name has a `{c}`"),
        None => "its name starts with a digit".to_string(),
    }
}

/// The name closest to `name` that can be a module's: `my_orders`.
fn better(name: &str) -> String {
    let fits = |c: char| match is_name(&format!("_{c}")) {
        true => c,
        false => '_',
    };
    let text: String = name.chars().map(fits).collect();
    let parts: Vec<&str> = text.split('_').filter(|p| !p.is_empty()).collect();
    let text = match parts.is_empty() {
        true => "module".to_string(),
        false => parts.join("_"),
    };
    let text = match text.starts_with(|c: char| c.is_numeric()) {
        true => letter_first(&text),
        false => text,
    };
    match is_name(&text) {
        true => text,
        false => format!("my_{text}"),
    }
}

/// An error for each test file with no module beside it (spec 11.8).
pub(crate) fn lone_tests(files: &[SourceFile], sources: &[Source]) -> Vec<Message> {
    let mut out = Vec::new();
    for (f, s) in files.iter().zip(sources) {
        let Some(stem) = s.path.strip_suffix(".test.kav") else {
            continue;
        };
        if sources
            .iter()
            .any(|o| o.module == s.module && !o.path.ends_with(".test.kav"))
        {
            continue;
        }
        let name = stem.rsplit(['/', '\\']).next().unwrap_or(stem);
        out.push(Message {
            severity: Severity::Error,
            code: Code::Check.as_str(),
            text: format!(
                "`{name}.test.kav` holds the tests of `{name}.kav`, but there is no `{name}.kav` beside it: name it after the module it tests (spec 11.8)"
            ),
            span: Span::new(f.start as usize, f.start as usize),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{better, reason};

    #[test]
    fn a_wrong_name_has_a_better_one() {
        for (name, want, why) in [
            ("my-orders", "my_orders", "its name has a `-`"),
            ("a  b", "a_b", "its name has a space"),
            ("2nd", "n2nd", "its name starts with a digit"),
            ("2nd-order", "order_2nd", "its name has a `-`"),
            ("agent", "my_agent", "`agent` is a keyword"),
            ("!", "module", "its name has a `!`"),
            ("café+", "café", "its name has a `+`"),
        ] {
            assert_eq!((better(name), reason(name)), (want.into(), why.into()));
        }
    }
}
