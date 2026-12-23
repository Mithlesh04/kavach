// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's lifecycle events (spec 8.11, decision 0321): Kavach's own,
//! named `agent.restarted` and so on, each with its parameters.

use crate::checker::Checker;
use kavach_ast::{Code, FnDecl, TypeExpr, TypeKind};

/// Each lifecycle event and its parameters, as written.
const EVENTS: [(&str, &str); 5] = [
    ("agent.restarted", "unfinished: [AgentEvent]"),
    ("agent.set_aside", "event: AgentEvent"),
    ("agent.paused", "by: String, reason: String"),
    ("agent.resumed", "by: String"),
    ("agent.stopped", "by: String"),
];

/// The parameters lifecycle event `name` takes, as written, if it is one.
pub(crate) fn lifecycle_params(name: &str) -> Option<&'static str> {
    EVENTS.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
}

fn shown(t: &TypeExpr) -> String {
    match &t.kind {
        TypeKind::Named { path, args } if args.is_empty() => path
            .segments
            .last()
            .map(|s| s.name.clone())
            .unwrap_or_default(),
        TypeKind::List(inner) => format!("[{}]", shown(inner)),
        _ => "?".into(),
    }
}

impl Checker<'_> {
    /// `on agent.restarted(unfinished: [AgentEvent])`: a known name, with
    /// exactly its parameters.
    pub(crate) fn lifecycle_event(&mut self, f: &FnDecl) {
        let Some(want) = lifecycle_params(&f.name.name) else {
            let names: Vec<&str> = EVENTS.iter().map(|(n, _)| *n).collect();
            self.error(
                f.name.span,
                Code::UnknownName,
                format!(
                    "`{}` is no lifecycle event: they are {} (spec 8.11)",
                    f.name.name,
                    names.join(", ")
                ),
            );
            return;
        };
        let written: Vec<String> = (f.params.iter())
            .map(|p| {
                format!(
                    "{}: {}",
                    p.name.name,
                    p.ty.as_ref().map(shown).unwrap_or_default()
                )
            })
            .collect();
        if written.join(", ") != want {
            self.error(
                f.name.span,
                Code::Arguments,
                format!("`on {}` takes `({want})` (spec 8.11)", f.name.name),
            );
        }
    }
}
