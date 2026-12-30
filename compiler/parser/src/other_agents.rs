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
    /// What a line of an agent that isn't one of its clauses was meant to
    /// be: a variable, a function, or another framework's word.
    pub(crate) fn agent_habit(&self) -> Option<&'static str> {
        let next = self.nth(1);
        Some(match self.kind() {
            TokenKind::Keyword(Keyword::Let | Keyword::Const | Keyword::Var) => {
                "an agent has no variables of its own: make a `Shared` in `main` and give it to the handler as an argument (spec 6.2, 8.3)"
            }
            TokenKind::Ident if *next == TokenKind::Colon => {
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
                    "an agent has no prompt of its own: write it in the handler, `ask(`…`)` (spec 8.4)"
                }
                "every" | "schedule" => {
                    "an agent works when it is called: call it in a loop, `for _ in time.every(5.minutes) { … }`, after `use std.time` (spec 14.4)"
                }
                _ => return None,
            },
            _ => return None,
        })
    }
}
