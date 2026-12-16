// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code that never runs, taken out (spec 4.7): the `match` arm that can't
//! match, or the `else if` that can't be true. It is found in the
//! compile's syntax tree, and only it goes: what else is on its lines
//! stays (spec 12.7).

use crate::fixes::Edit;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::*;
use kavach_driver::Compiled;

const BLANK: [char; 2] = [' ', '\t'];

/// The fix for the warning `message` at byte `at` of the file `text`,
/// which starts at byte `base` of the source, if it is about such code.
pub(crate) fn remove(
    c: &Compiled,
    base: usize,
    text: &str,
    message: &str,
    at: usize,
) -> Option<Edit> {
    let arm = message.starts_with("this arm never matches");
    if !arm && !message.starts_with("this condition is never true here") {
        return None;
    }
    let mut find = Find {
        at: (base + at) as u32,
        arm: None,
        branch: None,
    };
    walk_file(&mut find, &mut c.file.clone());
    let local = |x: u32| (x as usize).checked_sub(base);
    let (title, (from, to)) = match arm {
        true => {
            let (start, end) = find.arm?;
            (
                "Remove this arm",
                whole_arm(text, local(start)?, local(end)?),
            )
        }
        false => {
            let b = find.branch?;
            let next = match b.next {
                Some(next) => Some(local(next)?),
                None => None,
            };
            let parts = (local(b.before)?, local(b.start)?, local(b.end)?);
            ("Remove this branch", whole_branch(text, parts, next)?)
        }
    };
    Some(Edit {
        title: title.to_string(),
        from,
        to,
        text: String::new(),
        safe: true,
    })
}

/// The bytes to take out for the arm at `start..end`: its lines, with a
/// comment after it, when nothing else is on them; otherwise the arm
/// alone, with one comma.
fn whole_arm(text: &str, start: usize, end: usize) -> (usize, usize) {
    let line = text[..start].rfind('\n').map_or(0, |n| n + 1);
    let comma = text[end..].trim_start_matches(BLANK).strip_prefix(',');
    let to = comma.map_or(end, |rest| text.len() - rest.len());
    let first = text[line..start].trim().is_empty();
    let after = text[to..].trim_start_matches(BLANK);
    let last = after.is_empty() || after.starts_with(['\n', '\r']) || after.starts_with("//");
    if first && last {
        let next = text[to..].find('\n').map_or(text.len(), |n| to + n + 1);
        return (line, next);
    }
    if first || !(last || after.starts_with('}')) {
        // The arm after it, or the closing brace, takes its place.
        return (start, text.len() - after.len());
    }
    // The last arm of its line: the spaces before it go, and the comma
    // before it when it had none of its own.
    let before = text[..start].trim_end_matches(BLANK);
    let from = match before.strip_suffix(',') {
        Some(b) if comma.is_none() => b.len(),
        _ => before.len(),
    };
    (from, to)
}

/// The bytes to take out for an `else if` from its `if` to the end of its
/// block, `(before, start, end)` with the end of the block before it, so
/// the `else` at or before `next`, if there is one, joins that block.
/// `None` with a comment around its `else`, which would be lost.
fn whole_branch(
    text: &str,
    (before, start, end): (usize, usize, usize),
    next: Option<usize>,
) -> Option<(usize, usize)> {
    let only_else = |from: usize, to: usize| {
        let between = text.get(from..to)?;
        (between.trim() == "else").then(|| from + between.len() - between.trim_start().len())
    };
    let from = only_else(before, start)?;
    // With a comment before the next `else`, that comment stays.
    match next.and_then(|n| only_else(end, n)) {
        Some(to) => Some((from, to)),
        None => Some((before, end)),
    }
}

/// An `else if`: where the block before it ends, where its `if` starts
/// and its block ends, and where what its own `else` gives starts.
struct Branch {
    before: u32,
    start: u32,
    end: u32,
    next: Option<u32>,
}

/// The arm whose pattern starts at `at`, and the `else if` whose condition
/// does.
struct Find {
    at: u32,
    arm: Option<(u32, u32)>,
    branch: Option<Branch>,
}

impl VisitMut for Find {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Match { arms, .. } => {
                if let Some(a) = arms.iter().find(|a| a.pattern.span.start == self.at) {
                    self.arm = Some((a.pattern.span.start, a.body.span.end));
                }
            }
            ExprKind::If {
                then: before,
                otherwise: Some(next),
                ..
            } => {
                if let ExprKind::If {
                    cond,
                    then,
                    otherwise,
                } = &next.kind
                    && cond.span.start == self.at
                {
                    self.branch = Some(Branch {
                        before: before.span.end,
                        start: next.span.start,
                        end: then.span.end,
                        next: otherwise.as_ref().map(|o| o.span.start),
                    });
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}

#[cfg(test)]
mod tests {
    use super::{whole_arm, whole_branch};

    /// `text` without the arm between its two `|`.
    fn without_arm(text: &str) -> String {
        let start = text.find('|').unwrap();
        let end = text.rfind('|').unwrap() - 1;
        let text = text.replace('|', "");
        let (from, to) = whole_arm(&text, start, end);
        format!("{}{}", &text[..from], &text[to..])
    }

    /// Only the arm goes, with one comma: its whole lines when it is
    /// alone on them.
    #[test]
    fn an_arm_goes_and_nothing_beside_it() {
        let cases = [
            ("a { 1 => x, |2 => y|, _ => z }", "a { 1 => x, _ => z }"),
            ("a { _ => z, |2 => y| }", "a { _ => z }"),
            ("a { _ => z, |2 => y|, }", "a { _ => z, }"),
            ("a { |2 => y|, _ => z }", "a { _ => z }"),
            (
                "a {\n    1 => x,\n    |2 => y|, // two\n    _ => z\n}",
                "a {\n    1 => x,\n    _ => z\n}",
            ),
            (
                "a {\n    1 => x, |2 => y|, // both\n    _ => z\n}",
                "a {\n    1 => x, // both\n    _ => z\n}",
            ),
            (
                "a {\n    |2 => {\n        y\n    }|, 3 => x\n}",
                "a {\n    3 => x\n}",
            ),
            ("a {\n    1 => x\n    |2 => y|\n}\n", "a {\n    1 => x\n}\n"),
            ("a {\n    1 => x\n    |2 => y| }", "a {\n    1 => x\n    }"),
            (
                "a { 1 => x, |2 => y|, /* z */ _ => z }",
                "a { 1 => x, /* z */ _ => z }",
            ),
        ];
        for (before, want) in cases {
            assert_eq!(without_arm(before), want, "{before}");
        }
    }

    /// Only the branch goes: a comment beside it stays, and one beside its
    /// own `else` means a person takes it out.
    #[test]
    fn a_branch_goes_and_nothing_beside_it() {
        let cases = [
            (
                "if a { 1 } else if b { 2 } else { 3 } + 4",
                Some("if a { 1 } else { 3 } + 4"),
            ),
            ("if a { 1 } else if b { 2 } + 4", Some("if a { 1 } + 4")),
            (
                "if a {\n}\nelse if b {\n}\nelse {\n}\n",
                Some("if a {\n}\nelse {\n}\n"),
            ),
            (
                "if a { 1 } else if b { 2 } // c\nelse { 3 }",
                Some("if a { 1 } // c\nelse { 3 }"),
            ),
            ("if a { 1 } // c\nelse if b { 2 }", None),
        ];
        for (text, want) in cases {
            let before = text.find('}').unwrap() + 1;
            let start = text.find("if b").unwrap();
            let end = start + text[start..].find('}').unwrap() + 1;
            let next = text[end..].find("else {").map(|n| end + n + 5);
            let cut = whole_branch(text, (before, start, end), next);
            let got = cut.map(|(from, to)| format!("{}{}", &text[..from], &text[to..]));
            assert_eq!(got.as_deref(), want, "{text}");
        }
    }
}
