// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `count++` and `--count`, C's steps of one: a habit from another
//! language (spec 13.6), refused with Kavach's way, `count += 1`.

use crate::Code;
use crate::lexer::Lexer;

/// `++` or `--` at the start of `rest`, `before` being the text before
/// it, where it is a step of one: `++` anywhere (Kavach has no unary
/// `+`), `--` after a name or before one, not between two values
/// (`a--b` is `a - -b`).
pub(crate) fn step_habit(before: &str, rest: &str) -> Option<&'static str> {
    if rest.starts_with("++") {
        return Some("++");
    }
    if !rest.starts_with("--") {
        return None;
    }
    let after = rest[2..].chars().next();
    let ends = after.is_none_or(|c| c.is_whitespace() || matches!(c, ')' | ']' | ',' | '}'));
    let starts = before
        .chars()
        .last()
        .is_none_or(|c| c.is_whitespace() || matches!(c, '(' | '[' | ','));
    let name_next = after.is_some_and(|c| c == '_' || c.is_alphabetic());
    (ends || (starts && name_next)).then_some("--")
}

impl Lexer<'_> {
    /// Refuses the step of one at `start`, and reads on past it, so one
    /// mistake gives one message.
    pub(crate) fn step_habit(&mut self, start: usize, op: &str) {
        self.pos += 2;
        let fix = if op == "++" { "+=" } else { "-=" };
        self.error(
            start,
            self.pos,
            Code::NotKavach,
            format!("Kavach has no `{op}`: write `count {fix} 1` (spec 1.8)"),
        );
    }
}
