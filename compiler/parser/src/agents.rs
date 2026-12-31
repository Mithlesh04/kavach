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
                    if let Some(message) = p.limit_without_braces() {
                        p.error_here(Code::Syntax, message);
                        p.recover_line();
                        return;
                    }
                    let total = crate::other_agents::is_total(&target.segments[0].name);
                    if total && !p.at(&TokenKind::LBrace) {
                        p.error_here(
                            Code::Syntax,
                            "a `limit` names what it limits, and its rules go in braces: `limit Ai { cost <= 5.00 per day }` (spec 8.3)",
                        );
                        p.recover_line();
                        return;
                    }
                    let mut rules = Vec::new();
                    p.members(|p| rules.push(p.limit_rule()));
                    members.push(AgentMember::Limit { target, rules });
                }
                "approve" => {
                    p.bump();
                    let target = p.path("a capability method");
                    if p.at_word("by") {
                        return p.by_first();
                    }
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
                    if p.at(&TokenKind::LBrace) || p.at(&TokenKind::Arrow) {
                        let message = format!(
                            "a handler has its parameters in parentheses, also with none: `on {}()` (spec 8.3)",
                            name.name
                        );
                        p.error_here(Code::Syntax, message);
                        p.recover_line();
                        return;
                    }
                    members.push(AgentMember::On(p.fn_rest(name, true)));
                }
                "model" => {
                    p.bump();
                    if p.at(&TokenKind::Eq) || p.at(&TokenKind::Colon) {
                        p.error_here(
                            Code::Syntax,
                            "an agent's model has no `=` or `:` before it: `model Model(name: \"…\")` (spec 8.4)",
                        );
                        p.recover_line();
                        return;
                    }
                    members.push(AgentMember::Model(p.expr()));
                }
                "settings" => {
                    p.bump();
                    members.push(AgentMember::Settings(p.expr()));
                }
                _ => {
                    let (code, message) = match p.agent_habit() {
                        Some(message) => (Code::NotKavach, message),
                        None => (
                            Code::Syntax,
                            "expected `model`, `settings`, `can`, `limit`, `approve` or `on`",
                        ),
                    };
                    p.error_here(code, message);
                    p.recover_line();
                }
            }
        });
        AgentDecl { name, members }
    }

    /// After `can`: `A, B.c`, or one permission and its rules,
    /// `Payments.refund { amount <= 10_000 ⏎ approve when … by … }`.
    fn can(&mut self, members: &mut Vec<AgentMember>) {
        if self.at(&TokenKind::LBracket) {
            self.error_here(
                Code::Syntax,
                "what an agent may use is written without brackets: `can Ai, Fs.read` (spec 8.3)",
            );
            self.recover_line();
            return;
        }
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
            } else if next_is_name && p.nth_text(1) == "by" {
                p.bump();
                p.by_first();
            } else {
                rules.push(p.limit_rule());
                if p.at(&TokenKind::Comma) {
                    p.error_here(
                        Code::Syntax,
                        "each rule goes on a line of its own, with no `,` between them (spec 8.3)",
                    );
                    p.recover_line();
                }
            }
        });
        if !rules.is_empty() {
            members.push(AgentMember::Limit { target, rules });
        }
        members.append(&mut approvals);
    }

    /// `sum(amount) <= 50_000 per day`
    fn limit_rule(&mut self) -> LimitRule {
        if let Some(message) = self.limit_word() {
            self.error_here(Code::Syntax, message);
            self.recover_line();
            let span = self.span();
            let kind = ExprKind::Error;
            return LimitRule {
                expr: Expr { kind, span },
                per: None,
            };
        }
        let expr = self.expr();
        let per = self.at_word("per").then(|| {
            self.bump();
            self.ident("a time window: `minute`, `hour`, `day`, `week` or `month`, with no number before it (spec 8.3)")
        });
        LimitRule { expr, per }
    }

    /// At `by` where an approval's `when` goes.
    fn by_first(&mut self) {
        self.error_here(
            Code::Syntax,
            "an approval says when before who: `approve when amount > 5.00 by \"finance\"`, or `approve when true by …` for every call (spec 8.3)",
        );
        self.recover_line();
    }

    /// `when amount > 5_000 by "finance" within 2.days`, for `target`.
    fn approval(&mut self, target: Path) -> AgentMember {
        if self.at_kw(Keyword::If) {
            self.error_here(
                Code::Syntax,
                "an approval's condition starts with `when`: `approve Payments.refund when amount > 5.00 by \"finance\"` (spec 8.3)",
            );
            self.bump();
        } else {
            self.expect_word("when");
        }
        let when = self.expr();
        if self.at_word("by") {
            self.bump();
        } else {
            self.error_here(
                Code::Syntax,
                "expected `by` and who decides, as in `by \"finance\"` (spec 8.3)",
            );
        }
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
