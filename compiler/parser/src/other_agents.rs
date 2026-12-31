// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What other agent frameworks write in an agent (spec 8.3, 13.6): tools,
//! prompts, fields and schedules. Each message says where Kavach has it.

use crate::parser::Parser;
use kavach_lexer::{Keyword, TokenKind};

/// `limit cost <= 5.00`: a total where the capability's name goes.
pub(crate) fn is_total(name: &str) -> bool {
    matches!(
        name,
        "cost" | "tokens" | "count" | "spend" | "budget" | "calls"
    )
}

impl Parser<'_> {
    /// `limit Ai to 100 per day`, `limit Ai: 100`: rules with no braces.
    pub(crate) fn limit_without_braces(&self) -> Option<&'static str> {
        let plain = matches!(
            self.kind(),
            TokenKind::Colon | TokenKind::Eq | TokenKind::Le | TokenKind::Lt | TokenKind::Int(_)
        );
        (plain || self.at_word("to")).then_some(
            "a limit's rules go in braces: `limit Ai { count <= 100 per day }` (spec 8.3)",
        )
    }

    /// `max 100 per day`, `100 per day`: a rule that doesn't say what it
    /// counts.
    pub(crate) fn limit_word(&self) -> Option<&'static str> {
        let word = matches!(self.text(), "max" | "maximum" | "at_most" | "up_to");
        let number = |t: &TokenKind| matches!(t, TokenKind::Int(_) | TokenKind::Float);
        let per = |n: usize| self.nth_text(n) == "per";
        (word && number(self.nth(1)) || number(self.kind()) && per(1)).then_some(
            "a limit's rule compares what it counts: `count <= 100 per day`, `cost <= 5.00 per day` or `amount <= 50` (spec 8.3)",
        )
    }

    /// `with Ai = fake` as a line of a test (spec 11.8).
    pub(crate) fn with_line(&self) -> bool {
        let mut at = 1;
        while *self.nth(at) == TokenKind::Ident && *self.nth(at + 1) == TokenKind::Dot {
            at += 2;
        }
        self.at_kw(Keyword::With)
            && *self.nth(at) == TokenKind::Ident
            && *self.nth(at + 1) == TokenKind::Eq
    }

    /// What a line of an agent that isn't one of its clauses was meant to
    /// be: a variable, a function, or another framework's word.
    pub(crate) fn agent_habit(&self) -> Option<&'static str> {
        let next = self.nth(1);
        Some(match self.kind() {
            TokenKind::Keyword(Keyword::Let | Keyword::Const | Keyword::Var) => {
                "an agent has no variables of its own: make a `Shared` in `main` and give it to the handler as an argument (spec 6.2, 8.3)"
            }
            TokenKind::Ident
                if *next == TokenKind::Colon
                    && !matches!(
                        self.text(),
                        "tools" | "tool" | "prompt" | "system" | "instructions" | "goal" | "role"
                    ) =>
            {
                "an agent has no fields: make a `Shared` in `main` and give it to the handler as an argument (spec 6.2, 8.3)"
            }
            TokenKind::Keyword(Keyword::Fn) => {
                "an agent holds no functions: what the program calls on it is a handler, `on name(…)`, and a helper goes outside the agent (spec 8.3)"
            }
            TokenKind::Ident => match self.text() {
                "tools" | "tool" | "allow" | "permissions" | "capabilities" => {
                    "what an agent may use is a `can` line, as in `can Email.send` (spec 8.3)"
                }
                "deny" | "forbid" | "cannot" => {
                    "an agent may use only what its `can` lines name, so leave this line out (spec 8.3)"
                }
                "prompt" | "system" | "instructions" | "goal" | "role" => {
                    "an agent has no prompt of its own: write it in the handler, `ask(`…`)`, and standing instructions in its model, `Model(name: …, instructions: …)` (spec 8.4)"
                }
                "every" | "schedule" => {
                    "an agent works when it is called: call it in a loop, `for _ in time.every(5.minutes) { … }`, after `use std.time` (spec 14.4)"
                }
                "handle" | "handler" | "async" | "def" | "func" | "function" => {
                    "a handler starts with `on`: `on check(text: String) -> Verdict { … }`; any handler may wait, so there is no `async` (spec 8.3)"
                }
                _ => return None,
            },
            _ => return None,
        })
    }
}
