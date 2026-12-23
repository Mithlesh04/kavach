// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Agents (spec 8.3): their clauses and handlers. A `can` line with a
//! block of rules is read as the `can`, `limit` and `approve` it stands
//! for, so nothing after the parser knows it.

use crate::parser::Parser;
use kavach_ast::*;
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    pub(crate) fn agent(&mut self) -> AgentDecl {
        self.bump();
        let name = self.ident("an agent name");
        let mut members = Vec::new();
        self.members(|p| {
            p.docs();
            let word = if p.at(&TokenKind::Ident) {
                p.text()
            } else {
                ""
            };
            match word {
                "can" => {
                    p.bump();
                    p.can(&mut members);
                }
                "limit" => {
                    p.bump();
                    let target = p.path("a capability or method");
                    let mut rules = Vec::new();
                    p.members(|p| rules.push(p.limit_rule()));
                    members.push(AgentMember::Limit { target, rules });
                }
                "approve" => {
                    p.bump();
                    let target = p.path("a capability method");
                    members.push(p.approval(target));
                }
                "on" => {
                    p.bump();
                    // `on agent.restarted(…)`: one of Kavach's own lifecycle
                    // events (spec 8.11), named with its prefix.
                    let name = if p.at_kw(Keyword::Agent) && *p.nth(1) == TokenKind::Dot {
                        let start = p.span().start;
                        p.bump();
                        p.bump();
                        let rest = p.ident("a lifecycle event's name");
                        Ident {
                            name: format!("agent.{}", rest.name),
                            span: Span {
                                start,
                                end: rest.span.end,
                            },
                        }
                    } else {
                        p.ident("an event name")
                    };
                    members.push(AgentMember::On(p.fn_rest(name, true)));
                }
                "model" => {
                    p.bump();
                    members.push(AgentMember::Model(p.expr()));
                }
                "settings" => {
                    p.bump();
                    members.push(AgentMember::Settings(p.expr()));
                }
                _ => {
                    p.error_here(
                        Code::Syntax,
                        "expected `model`, `settings`, `can`, `limit`, `approve` or `on`",
                    );
                    p.recover_line();
                }
            }
        });
        AgentDecl { name, members }
    }

    /// After `can`: `A, B.c`, or one permission and its rules,
    /// `Payments.refund { amount <= 10_000 ⏎ approve when … by … }`.
    fn can(&mut self, members: &mut Vec<AgentMember>) {
        let paths = self.paths("a capability");
        let target = paths[paths.len() - 1].clone();
        let one = paths.len() == 1;
        members.push(AgentMember::Can(paths));
        if !self.at(&TokenKind::LBrace) {
            return;
        }
        let names: Vec<&str> = target.segments.iter().map(|s| s.name.as_str()).collect();
        let name = names.join(".");
        if !one {
            self.error_here(
                Code::Syntax,
                format!("a block of rules is for one permission: write `can {name} {{ … }}` on a line of its own (spec 8.3)"),
            );
            self.recover_line();
            return;
        }
        let (mut rules, mut approvals) = (Vec::new(), Vec::new());
        self.members(|p| {
            // `approve` may also be a parameter: `approve or amount < 5`.
            let next_is_name = p.at_word("approve") && *p.nth(1) == TokenKind::Ident;
            if next_is_name && p.nth_text(1) == "when" {
                p.bump();
                approvals.push(p.approval(target.clone()));
            } else if next_is_name && (*p.nth(2) == TokenKind::Dot || p.nth_text(2) == "when") {
                p.error_here(
                    Code::Syntax,
                    format!("the rules in this block are for `{name}`: write `approve when … by …`, with no name after `approve` (spec 8.3)"),
                );
                p.recover_line();
            } else {
                rules.push(p.limit_rule());
            }
        });
        if !rules.is_empty() {
            members.push(AgentMember::Limit { target, rules });
        }
        members.append(&mut approvals);
    }

    /// `sum(amount) <= 50_000 per day`
    fn limit_rule(&mut self) -> LimitRule {
        let expr = self.expr();
        let per = self.at_word("per").then(|| {
            self.bump();
            self.ident("a time window such as `day`")
        });
        LimitRule { expr, per }
    }

    /// `when amount > 5_000 by "finance" within 2.days`, for `target`.
    fn approval(&mut self, target: Path) -> AgentMember {
        self.expect_word("when");
        let when = self.expr();
        self.expect_word("by");
        let by = self.expr();
        let within = self.at_word("within").then(|| {
            self.bump();
            self.expr()
        });
        AgentMember::Approve {
            target,
            when,
            by,
            within,
        }
    }
}
