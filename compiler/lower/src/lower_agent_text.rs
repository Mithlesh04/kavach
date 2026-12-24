// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the runtime is told of an agent when it starts
//! (`runtime/native/src/rt_agents.rs` reads it): its settings, rules and
//! approvals (spec 8.3), and the calls its guard checks.

use crate::lower::Lowerer;
use kavach_ast::AgentMember;
use kavach_resolver::DefId;
use kavach_runtime_core::json::{self, Tree};

impl Lowerer<'_> {
    /// What the runtime needs to know of an agent, as JSON: its settings
    /// from `kavach.toml` (read when the program is compiled), its rules
    /// and approvals as written, and every capability method's parameters.
    pub(crate) fn description(&self, def: DefId) -> String {
        let decl = self.agent_decl(def);
        // Its settings in code, with the defaults worked out (0060).
        let tested = self.in_native_test();
        let settings = self.c.agent_config(&decl.name.name, tested);
        let text = |s: &str| Tree::Text(s.to_string());
        let file = |p: Option<String>| p.map_or(Tree::Null, |p| text(&p));
        let mode = match settings.mode {
            kavach_driver::AgentMode::Observe => "observe",
            kavach_driver::AgentMode::Suggest => "suggest",
            kavach_driver::AgentMode::Enforce => "enforce",
        };
        let (mut rules, mut approvals) = (Vec::new(), Vec::new());
        for m in &decl.members {
            match m {
                AgentMember::Limit { target, rules: rs } => {
                    for r in rs {
                        let per = r.per.as_ref().map_or(Tree::Null, |p| text(&p.name));
                        let rule = vec![
                            text(&self.c.resolution.cap_path_key(&target.segments)),
                            text(self.text(r.expr.span)),
                            per,
                        ];
                        rules.push(Tree::Array(rule));
                    }
                }
                AgentMember::Approve { when, .. } => approvals.push(text(self.text(when.span))),
                _ => {}
            }
        }
        let calls = self
            .cap_methods()
            .into_iter()
            .map(|(cap, f)| {
                let params = f
                    .params
                    .iter()
                    .map(|p| Tree::Array(vec![text(&p.name.name), Tree::Bool(p.is_secret)]))
                    .collect();
                let call = format!("{}.{}", self.c.resolution.cap_key(cap), f.name.name);
                Tree::Array(vec![
                    text(&call),
                    Tree::Array(params),
                    Tree::Bool(f.ret_secret),
                ])
            })
            .chain([Tree::Array(vec![
                text("Ai.ask"),
                Tree::Array(vec![Tree::Array(vec![text("prompt"), Tree::Bool(false)])]),
                Tree::Bool(false),
            ])])
            // Its handlers, for what they give in the audit log.
            .chain(decl.members.iter().filter_map(|m| match m {
                AgentMember::On(f) => Some(Tree::Array(vec![
                    text(&f.name.name),
                    Tree::Array(Vec::new()),
                    Tree::Bool(f.ret_secret),
                ])),
                _ => None,
            }))
            .collect::<Vec<_>>();
        let tree = Tree::Object(vec![
            ("name".into(), text(&decl.name.name)),
            ("mode".into(), text(mode)),
            // `kavach test` writes and sends no audit log (spec 8.6).
            ("audit".into(), file(settings.audit_log.filter(|_| !tested))),
            (
                "audit_json".into(),
                Tree::Bool(settings.audit_format.as_deref() == Some("json")),
            ),
            (
                "otlp".into(),
                match (settings.audit_otlp && !tested)
                    .then(|| self.c.config.otlp_collector())
                    .flatten()
                {
                    Some((endpoint, service)) => Tree::Array(vec![text(&endpoint), text(&service)]),
                    None => Tree::Null,
                },
            ),
            ("audit_key".into(), file(settings.audit_key_env)),
            ("state".into(), file(settings.state)),
            ("under_way".into(), text(&settings.under_way)),
            ("rules".into(), Tree::Array(rules)),
            ("approvals".into(), Tree::Array(approvals)),
            ("calls".into(), Tree::Array(calls)),
        ]);
        json::write(&tree, 0)
    }
}
