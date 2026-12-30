// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's members (spec 8.3): its `can` lines, and the scopes of its
//! `limit` and `approve` rules, whose targets may name a capability
//! through its module (`pay.Payments.refund`).

use crate::DefKind;
use crate::prelude::LIMIT_FUNCTIONS;
use crate::resolver::Resolver;
use kavach_ast::*;

impl Resolver {
    pub(crate) fn agent(&mut self, a: &AgentDecl) {
        // `can pay.Payments`: what a rule's plain `Payments` could mean.
        let through: Vec<String> = (a.members.iter())
            .filter_map(|m| match m {
                AgentMember::Can(paths) => Some(paths.iter()),
                _ => None,
            })
            .flatten()
            .filter(|p| p.segments.len() >= 2 && self.lookup(&p.segments[1].name).is_none())
            .map(|p| format!("{}.{}", p.segments[0].name, p.segments[1].name))
            .collect();
        for member in &a.members {
            match member {
                AgentMember::Can(paths) => {
                    for path in paths {
                        self.cap_use(path);
                    }
                }
                AgentMember::Limit { target, rules } => {
                    self.rule_scope(target, true, &through);
                    for rule in rules {
                        self.expr(&rule.expr);
                    }
                    self.rule_names = None;
                    self.pop();
                }
                AgentMember::Approve {
                    target,
                    when,
                    by,
                    within,
                } => {
                    self.rule_scope(target, false, &through);
                    self.expr(when);
                    self.rule_names = None;
                    self.pop();
                    self.expr(by);
                    if let Some(w) = within {
                        self.expr(w);
                    }
                }
                AgentMember::On(f) => {
                    // A handler is a method of the running agent, not a name
                    // in scope; its definition lets the checker see what
                    // capabilities it uses (spec 8.3).
                    self.check_snake(&f.name, "handlers");
                    self.add_def(&f.name.name, DefKind::Fn, Some(f.name.span));
                    self.function(f);
                }
                AgentMember::Model(e) | AgentMember::Settings(e) => self.expr(e),
            }
        }
    }

    /// Opens a scope with the parameters of the limited method, and `sum`
    /// and `count` in `limit` rules (spec 8.3).
    fn rule_scope(&mut self, target: &Path, is_limit: bool, through: &[String]) {
        // `Payments.refund`, or `pay.Payments.refund` (spec 8.3).
        let first = &target.segments[0];
        let suffix = format!(".{}", first.name);
        let meant: Vec<&String> = through.iter().filter(|t| t.ends_with(&suffix)).collect();
        if self.lookup(&first.name).is_none() && !meant.is_empty() {
            let names: Vec<String> = meant.iter().map(|m| format!("`{m}`")).collect();
            let message = format!(
                "`{}` is named through its module here, as in the agent's `can`: {} (spec 8.3)",
                first.name,
                names.join(" or ")
            );
            self.error(first.span, Code::UnknownName, message);
        } else {
            self.cap_use(target);
        }
        self.push();
        let known = self.res.cap_in_path(&target.segments).and_then(|(cap, i)| {
            let method = target.segments.get(i + 1)?;
            self.capability_params.get(&cap)?.get(&method.name).cloned()
        });
        // Named without its module, or by a method it has not: the
        // parameters it could have, so its one mistake has one message.
        let cap = self.res.cap_in_path(&target.segments).map(|(cap, _)| cap);
        let method = target.segments.get(1).map(|m| m.name.as_str());
        let unsure = (self.capability_params.iter())
            .filter(|(d, _)| match cap {
                Some(cap) => cap == **d,
                None => self.res.defs[**d].name == first.name,
            })
            .filter(|_| known.is_none() && method.is_some())
            .flat_map(|(_, methods)| {
                let one = method.and_then(|m| methods.get(m));
                one.map_or_else(
                    || methods.values().flatten().collect(),
                    |p| p.iter().collect::<Vec<_>>(),
                )
            })
            .cloned();
        let mut unsure: Vec<String> = unsure.collect();
        unsure.sort();
        unsure.dedup();
        let params: Vec<String> = known
            .unwrap_or_default()
            .into_iter()
            .chain(unsure)
            .collect();
        for name in &params {
            self.define_quiet(name, DefKind::Param);
        }
        self.rule_names = method.map(|m| {
            let called = format!("`{}.{m}`", first.name);
            let quoted: Vec<String> = params.iter().map(|p| format!("`{p}`")).collect();
            let of = match &quoted[..] {
                [] => format!("{called} has no parameters"),
                _ => format!("{called} has the parameters {}", quoted.join(", ")),
            };
            let totals = if is_limit {
                "a `limit` also has `count`, `sum` and `held`"
            } else {
                "`count` and `sum` are for `limit`"
            };
            format!("{of}, and {totals} (spec 8.3)")
        });
        if is_limit {
            for name in LIMIT_FUNCTIONS {
                self.define_quiet(name, DefKind::Builtin);
            }
        }
    }
}
