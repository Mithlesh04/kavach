// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's controls through its type (spec 8.11, decision 0321):
//! before names are resolved, `RefundBot.cancel(id, by: "anna")` becomes
//! `agents.agent_cancel("RefundBot", id, by: "anna")`, a function of
//! std.agents, and a module that has none gets `use std.agents`. So the
//! agent is named by its type in the code, and every way of running
//! runs the same Kavach code.

use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Arg, Expr, ExprKind, File, Ident, Item, ItemKind, Path, Span, StrPart, UseDecl};
use kavach_resolver::Module;

/// The controls on an agent's type.
const CONTROLS: [&str; 5] = ["unfinished", "status", "cancel", "retry", "drop"];

struct Rewrite {
    agents: Vec<String>,
    /// Where each rewritten call's method name is.
    at: Vec<Span>,
}

impl VisitMut for Rewrite {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let ExprKind::Call { callee, args, .. } = &mut e.kind else {
            return;
        };
        let ExprKind::Field {
            base,
            name,
            optional: false,
        } = &mut callee.kind
        else {
            return;
        };
        let ExprKind::Name(agent) = &base.kind else {
            return;
        };
        if !self.agents.contains(&agent.name) || !CONTROLS.contains(&name.name.as_str()) {
            return;
        }
        let literal = Expr {
            kind: ExprKind::Str(vec![StrPart::Text(agent.name.clone())]),
            span: name.span,
        };
        args.insert(
            0,
            Arg {
                name: None,
                value: literal,
            },
        );
        base.kind = ExprKind::Name(Ident {
            name: "agents".into(),
            span: agent.span,
        });
        name.name = format!("agent_{}", name.name);
        self.at.push(name.span);
    }
}

/// Rewrites the controls on agents' types in `file`.
pub(crate) fn write(file: &mut File, modules: &[Module]) {
    let agents: Vec<String> = (file.items.iter())
        .filter_map(|i| match &i.kind {
            ItemKind::Agent(a) => Some(a.name.name.clone()),
            _ => None,
        })
        .collect();
    if agents.is_empty() {
        return;
    }
    let mut rewrite = Rewrite {
        agents,
        at: Vec::new(),
    };
    kavach_ast::visit::walk_file(&mut rewrite, file);
    let module_of = |at: u32| modules.iter().position(|m| m.start <= at && at < m.end);
    let mut done: Vec<usize> = Vec::new();
    for span in rewrite.at {
        let Some(m) = module_of(span.start) else {
            continue;
        };
        if done.contains(&m) {
            continue;
        }
        done.push(m);
        let has = file.items.iter().any(|i| {
            module_of(i.span.start) == Some(m)
                && matches!(&i.kind, ItemKind::Use(u) if u.names.is_empty() && u.alias.is_none()
                    && u.path.segments.iter().map(|s| s.name.as_str()).eq(["std", "agents"]))
        });
        if has {
            continue;
        }
        // Its names begin inside the method's name, where nothing else does.
        let at = |k: u32| Span::new((span.start + k) as usize, (span.start + k + 1) as usize);
        let segments = vec![
            Ident {
                name: "std".into(),
                span: at(2),
            },
            Ident {
                name: "agents".into(),
                span: at(1),
            },
        ];
        let item = Item {
            kind: ItemKind::Use(UseDecl {
                path: Path {
                    segments,
                    span: at(1),
                },
                names: Vec::new(),
                alias: None,
            }),
            docs: Vec::new(),
            is_pub: false,
            is_out: false,
            span,
        };
        let first = (file.items.iter()).position(|i| module_of(i.span.start) == Some(m));
        file.items.insert(first.unwrap_or(0), item);
    }
}
