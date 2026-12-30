// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Agents and declared capabilities (spec 8.2, 8.3, 8.8): what `start`
//! takes, and the `Denied` variant each capability method's error type
//! must have, since any capability call can be refused.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{AgentMember, Arg, CapabilityDecl, Code, File, ItemKind, Span, TypeKind};
use kavach_resolver::{DefId, DefKind};
use std::collections::{BTreeMap, BTreeSet};

/// The methods every running agent has (spec 8.5, 8.11).
pub(crate) const OWN_METHODS: [&str; 4] = ["wait", "pause", "resume", "stop"];

impl Checker<'_> {
    /// The declared capabilities an agent `can` use, by key (`pay.Payments`
    /// when `shop` has a `Payments` too): these are what its `start` takes
    /// (built-in ones like `Ai` need no implementation).
    pub(crate) fn collect_agent(&mut self, def: DefId, members: &[AgentMember]) {
        let mut needs = BTreeMap::new();
        for m in members {
            let AgentMember::Can(paths) = m else {
                continue;
            };
            for p in paths {
                if let Some((cap, _)) = self.res.cap_in_path(&p.segments) {
                    needs.insert(self.res.cap_key(cap), cap);
                }
            }
        }
        self.agent_needs.insert(def, needs);
    }

    /// `Bot.start(Payments: impl, …)`: one implementation, named by its
    /// capability, for every declared capability the agent `can` use. One
    /// whose methods have bodies may be left out: it implements itself.
    pub(crate) fn agent_start(&mut self, agent: DefId, args: &[Arg], span: Span) -> Ty {
        let needs = self.agent_needs.get(&agent).cloned().unwrap_or_default();
        let agent_name = self.res.defs[agent].name.clone();
        let mut given = BTreeSet::new();
        // An implementation given with no name is that one mistake: the
        // capability it was for is not missing too.
        let mut unnamed = false;
        for a in args {
            let t = self.value(&a.value, None);
            let Some(name) = &a.name else {
                let cap = needs.keys().next().map_or("Payments", String::as_str);
                self.error(
                    a.value.span,
                    Code::Capability, format!("`start` takes each implementation by its capability's name: `start({cap}: …)`"),
                );
                unnamed = true;
                continue;
            };
            let Some((key, cap)) = self.start_cap(&needs, &name.name, &t) else {
                unnamed = true;
                if !matches!(self.inf.resolve(&t), Ty::Error) {
                    let why = self.start_cap_error(&agent_name, &needs, &name.name, &t);
                    self.error(name.span, Code::Capability, why);
                }
                continue;
            };
            self.start_caps
                .insert((name.span.start, name.span.end), key.clone());
            given.insert(key);
            self.check_implements(&t, cap, &name.name, a.value.span);
        }
        // In a test's body, one the test gives (spec 11.8, decision 0317).
        let test = self.current_test.map(|t| &self.test_needs[t].gives);
        let missing = needs.iter().filter(|(name, cap)| {
            !given.contains(*name)
                && !unnamed
                && !self.caps.with_bodies.contains(cap)
                && !test.is_some_and(|g| g.contains(*name))
        });
        for name in missing.map(|(name, _)| name).collect::<Vec<_>>() {
            let plain = kavach_resolver::cap_plain(name);
            let how = match plain == name {
                true => format!("`{name}: …`"),
                // `pay.Payments`, one of two of one name (spec 8.8).
                false => format!("`{plain}: …`, a value whose type implements `{name}`"),
            };
            self.error(
                span,
                Code::TypeMismatch,
                format!("`{agent_name}.start` needs an implementation of `{name}`: {how}"),
            );
        }
        Ty::Adt(agent, Vec::new())
    }

    /// The capability `start(name: …)` gives a value of type `t` for:
    /// the one of that key or name, or, of two of one name, the one `t`'s
    /// type implements (spec 8.8).
    fn start_cap(
        &self,
        needs: &BTreeMap<String, DefId>,
        name: &str,
        t: &Ty,
    ) -> Option<(String, DefId)> {
        if let Some(&cap) = needs.get(name) {
            return Some((name.to_string(), cap));
        }
        let named: Vec<(&String, &DefId)> = (needs.iter())
            .filter(|(_, d)| self.res.defs[**d].name == name)
            .collect();
        let implemented: Vec<(&String, &DefId)> = (named.iter().copied())
            .filter(|(_, d)| self.implements_cap(t, **d))
            .collect();
        match (named.as_slice(), implemented.as_slice()) {
            ([(k, d)], _) | (_, [(k, d)]) => Some(((*k).clone(), **d)),
            _ => None,
        }
    }

    /// Why `start(name: …)` gives a value of type `t` for no capability.
    fn start_cap_error(
        &self,
        agent: &str,
        needs: &BTreeMap<String, DefId>,
        name: &str,
        t: &Ty,
    ) -> String {
        let named: Vec<&String> = (needs.iter())
            .filter(|(_, d)| self.res.defs[**d].name == name)
            .map(|(k, _)| k)
            .collect();
        match named.as_slice() {
            [first, second, ..] => {
                let both = (needs.iter())
                    .filter(|(k, d)| named.contains(k) && self.implements_cap(t, **d))
                    .count()
                    > 1;
                match both {
                    true => format!(
                        "this value's type implements both `{first}` and `{second}`, so `{name}:` can't say which it is for; give `{agent}` a value of a type that implements one (spec 8.8)"
                    ),
                    false => format!(
                        "this value's type implements neither `{first}` nor `{second}`, which `{agent}` can use as `{name}`"
                    ),
                }
            }
            _ => format!("`{agent}` can't use a capability `{name}`"),
        }
    }

    /// Whether a value of type `t` implements capability `cap`.
    fn implements_cap(&self, t: &Ty, cap: DefId) -> bool {
        match self.inf.resolve(t) {
            Ty::Adt(d, _) => self.implements.get(&d).is_some_and(|s| s.contains(&cap)),
            _ => false,
        }
    }

    /// A value of type `t` given for capability `cap`, to an agent's
    /// `start` or a `test` block (spec 11.8): it implements it.
    pub(crate) fn check_implements(&mut self, t: &Ty, cap: DefId, name: &str, span: Span) {
        let ok = match self.inf.resolve(t) {
            Ty::Adt(d, _) => self.implements.get(&d).is_some_and(|s| s.contains(&cap)),
            Ty::Error => true,
            _ => false,
        };
        if !ok {
            self.error(
                span,
                Code::TypeMismatch,
                format!("this value doesn't implement `{name}`"),
            );
        }
    }

    /// Every capability method's error type is a union with a variant
    /// `Denied(reason: String)` (spec 8.2): the resolver added it to those
    /// it could (`refusals.rs`), and the others are errors.
    pub(crate) fn check_capability_errors(&mut self, file: &File) {
        for item in &file.items {
            let ItemKind::Capability(c) = &item.kind else {
                continue;
            };
            for m in &c.methods {
                let ItemKind::Fn(f) = &m.kind else {
                    continue;
                };
                let what = format!("`{}.{}`", c.name.name, f.name.name);
                // One without an error has `CapabilityError` by now.
                let Some(errors) = &f.errors else {
                    continue;
                };
                let def = match &errors.kind {
                    TypeKind::Named { path, .. } => path
                        .segments
                        .last()
                        .and_then(|s| self.res.uses.get(&s.span.start).copied()),
                    _ => None,
                };
                let has_denied =
                    def.and_then(|d| self.types.get(&d))
                        .is_some_and(|t| match &t.shape {
                            Shape::Union(vs) => vs.iter().any(|v| {
                                v.name == "Denied"
                                    && v.fields.len() == 1
                                    && v.fields[0].name == "reason"
                                    && v.fields[0].ty == Ty::Prim(Prim::String)
                            }),
                            _ => false,
                        });
                if !has_denied {
                    let help = self.no_refusal_help(def, c);
                    self.error(
                        errors.span,
                        Code::TypeMismatch, format!("{what} can be refused, so its error must be a union with the variant `Denied(reason: String)` (spec 8.2)\nhelp: {help}"),
                    );
                }
            }
        }
    }

    /// What to write where the error `def` of a method of `c` can't have
    /// the refusal (spec 8.2).
    fn no_refusal_help(&self, def: Option<DefId>, c: &CapabilityDecl) -> String {
        let own = format!("`type {}Error = Failed(message: String)`", c.name.name);
        let union = def.and_then(|d| match &self.types.get(&d)?.shape {
            Shape::Union(vs) => Some((&self.res.defs[d], vs)),
            _ => None,
        });
        let Some((d, vs)) = union else {
            return format!("declare a union, as {own}: Kavach adds `Denied` to it");
        };
        let name = &d.name;
        let home = |at| {
            let m = &self.res.modules[self.res.module_at(at)];
            (m.name.starts_with("std."), &m.package)
        };
        if d.span.map(|s| home(s.start)) != Some(home(c.name.span.start)) {
            format!(
                "`{name}` belongs to another package, whose code can't know of a refusal: declare a union of your own, as {own}, and Kavach adds `Denied` to it"
            )
        } else if vs.iter().any(|v| v.name == "Denied") {
            format!("give `{name}`'s own `Denied` one field, `reason: String`, or another name")
        } else {
            format!(
                "`{name}`'s variants have values, so none can have a field: declare a union without values (spec 2.6)"
            )
        }
    }

    /// `limit` rules and `approve` conditions are checked like any code:
    /// the limited method's parameters have its types (spec 8.3), so in
    /// `amount <= 10_000` the literal is a `Decimal` when `amount` is.
    pub(crate) fn check_agent_rules(&mut self, members: &[AgentMember]) {
        let bool_ty = Ty::Prim(Prim::Bool);
        self.check_permissions(members);
        self.rules_without_can(members);
        for m in members {
            match m {
                AgentMember::Limit { target, rules } => {
                    let on_ai = target.segments.first().is_some_and(|s| s.name == "Ai");
                    for r in rules {
                        self.ai_totals_in(&r.expr, on_ai);
                        if r.per.is_some() {
                            self.held_without_window(&r.expr);
                        }
                        self.bind_rule_params(target, &r.expr);
                        self.with_ctx("limit", Ty::Unit, None, None, |c| {
                            c.check_expect(&r.expr, &bool_ty);
                        });
                    }
                }
                AgentMember::Approve {
                    target,
                    when,
                    by,
                    within,
                } => {
                    self.bind_rule_params(target, when);
                    self.with_ctx("approve", Ty::Unit, None, None, |c| {
                        c.check_expect(when, &bool_ty);
                        c.check_expect(by, &Ty::Prim(Prim::String));
                        if let Some(w) = within {
                            c.check_duration(w);
                        }
                    });
                }
                AgentMember::Model(e) => {
                    self.with_ctx("model", Ty::Unit, None, None, |c| c.check_model(e));
                }
                AgentMember::Settings(e) => {
                    let settings = self.builtin_ty("AgentSettings");
                    self.with_ctx("settings", Ty::Unit, None, None, |c| {
                        c.check_expect(e, &settings);
                    });
                }
                // An agent can't approve its own requests (spec 14.16), nor
                // control agents (8.11).
                AgentMember::Can(paths) => {
                    for p in paths.iter().filter(|p| p.segments[0].name == "Approvals") {
                        self.error(
                            p.segments[0].span,
                            Code::Capability,
                            "an agent can't answer approvals: `Approvals` can't be in `can` (8.3)",
                        );
                    }
                    for p in paths.iter().filter(|p| p.segments[0].name == "Agents") {
                        self.error(
                            p.segments[0].span,
                            Code::Capability,
                            "an agent can't control agents: `Agents` can't be in `can` (8.11)",
                        );
                    }
                }
                AgentMember::On(f) if f.name.name.starts_with("agent.") => self.lifecycle_event(f),
                // `bot.wait()` and the others are the running agent's own.
                AgentMember::On(f) if OWN_METHODS.contains(&f.name.name.as_str()) => {
                    let name = &f.name.name;
                    self.error(
                        f.name.span,
                        Code::Duplicate,
                        format!("`{name}` is a running agent's own method, `bot.{name}()` (spec 8.5, 8.11): give the handler another name"),
                    );
                }
                _ => {}
            }
        }
    }

    /// A `limit` or an `approve` of a permission that no `can` line gives
    /// does nothing, as no call can reach it: a warning (spec 8.3).
    fn rules_without_can(&mut self, members: &[AgentMember]) {
        let names = |p| self.rule_names(p);
        let cans: Vec<Vec<String>> = (members.iter())
            .filter_map(|m| match m {
                AgentMember::Can(paths) => Some(paths.iter().map(names)),
                _ => None,
            })
            .flatten()
            .collect();
        for m in members {
            let (target, word) = match m {
                AgentMember::Limit { target, .. } => (target, "limit"),
                AgentMember::Approve { target, .. } => (target, "approve"),
                _ => continue,
            };
            // Not known: the resolver or `check_permissions` said so.
            if !self.res.uses.contains_key(&target.segments[0].span.start)
                || self.no_permission(target).is_some()
            {
                continue;
            }
            let t = self.rule_names(target);
            // `can Payments` gives every method; `limit Payments` counts
            // the calls of each method a `can` gives.
            let given = cans
                .iter()
                .any(|c| c.first() == t.first() && (c.len() == 1 || t.len() == 1 || *c == t));
            if !given {
                let name = t.join(".");
                self.warn(
                    target.span,
                    Code::Check,
                    &format!("this `{word}` does nothing: no `can` line gives `{name}`, so no call reaches it. Add `can {name}`, or remove the `{word}` (spec 8.3)"),
                );
            }
        }
    }

    /// A `can`, `limit` or `approve` path as the capability's key and
    /// what follows it: `[pay.Payments, refund]` (spec 8.3).
    fn rule_names(&self, p: &kavach_ast::Path) -> Vec<String> {
        let (first, at) = match self.res.cap_in_path(&p.segments) {
            Some((cap, i)) => (self.res.cap_key(cap), i),
            None => (p.segments[0].name.clone(), 0),
        };
        let rest = p.segments[at + 1..].iter().map(|s| s.name.clone());
        std::iter::once(first).chain(rest).collect()
    }

    /// The limit names `tokens`, `cost` and `held` used in rule `e`.
    fn totals_in(&self, e: &kavach_ast::Expr) -> Vec<(kavach_ast::Span, String)> {
        let mut found = Vec::new();
        kavach_ast::visit::walk_expr(
            &mut TokensIn {
                res: self.res,
                found: &mut found,
            },
            &mut e.clone(),
        );
        found
    }

    /// `held` counts calls under way now: a rule with it takes no window
    /// (spec 8.3).
    fn held_without_window(&mut self, e: &kavach_ast::Expr) {
        for (span, name) in self.totals_in(e) {
            if name == "held" {
                self.error(
                    span,
                    Code::Arguments, "`held` counts the calls under way now: it takes no window, so write the rule without `per` (spec 8.3)",
                );
            }
        }
    }

    /// `tokens` and `cost` in a rule: what `ask`s took counts only for
    /// `Ai`, and a rule keeps one of the two (spec 8.3).
    fn ai_totals_in(&mut self, e: &kavach_ast::Expr, on_ai: bool) {
        let mut found = self.totals_in(e);
        found.retain(|(_, n)| n != "held");
        if on_ai {
            let both =
                found.iter().any(|(_, n)| n == "tokens") && found.iter().any(|(_, n)| n == "cost");
            if both {
                self.error(
                    e.span,
                    Code::AgentSetting, "a `limit Ai` rule reads `tokens` or `cost`, not both: write two rules (spec 8.3)",
                );
            }
            return;
        }
        for (span, name) in found {
            let what = if name == "cost" { "cost" } else { "took" };
            self.error(
                span,
                Code::AgentSetting,
                format!(
                    "`{name}` counts what AI calls {what}: it is for `limit Ai` rules (spec 8.3)"
                ),
            );
        }
    }

    /// Gives the parameters a rule names the types of the limited method's
    /// parameters with the same names.
    fn bind_rule_params(&mut self, target: &kavach_ast::Path, e: &kavach_ast::Expr) {
        let Some((cap, i)) = self.res.cap_in_path(&target.segments) else {
            return;
        };
        let Some(method) = target.segments.get(i + 1) else {
            return;
        };
        let Some(sig) = self
            .methods
            .get(&cap)
            .and_then(|m| m.get(&method.name))
            .cloned()
        else {
            return;
        };
        let used: Vec<(DefId, String)> = self
            .res
            .uses
            .iter()
            .filter(|(start, _)| e.span.start <= **start && **start < e.span.end)
            .map(|(_, d)| *d)
            .filter(|d| {
                self.res.defs[*d].kind == DefKind::Param && self.res.defs[*d].span.is_none()
            })
            .map(|d| (d, self.res.defs[d].name.clone()))
            .collect();
        for (def, name) in used {
            if let Some(p) = sig.params.iter().find(|p| p.name == name) {
                self.locals.insert(def, p.ty.clone());
            }
        }
    }
}

/// The uses of the limit names `tokens`, `cost` and `held` in a rule.
struct TokensIn<'r, 'f> {
    res: &'r kavach_resolver::Resolution,
    found: &'f mut Vec<(kavach_ast::Span, String)>,
}

impl kavach_ast::visit::VisitMut for TokensIn<'_, '_> {
    fn expr(&mut self, e: &mut kavach_ast::Expr) {
        if let kavach_ast::ExprKind::Name(id) = &e.kind {
            let builtin = self
                .res
                .uses
                .get(&id.span.start)
                .is_some_and(|d| self.res.defs[*d].kind == kavach_resolver::DefKind::Builtin);
            if builtin && matches!(id.name.as_str(), "tokens" | "cost" | "held") {
                self.found.push((id.span, id.name.clone()));
            }
        }
        kavach_ast::visit::walk_expr(self, e);
    }
}
