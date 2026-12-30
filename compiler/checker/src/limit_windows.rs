// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The time window of an agent's limit rule (`per day`, spec 8.3): one of
//! those Kavach has, on a rule that counts or adds something over it.

use crate::checker::Checker;
use kavach_ast::{Code, LimitRule};

/// The windows a rule may count over (`kavach_runtime_core::agents`).
const WINDOWS: [&str; 5] = ["minute", "hour", "day", "week", "month"];

impl Checker<'_> {
    /// Refuses a window Kavach doesn't have (it would count for ever), one
    /// on `held`, which counts calls under way now, and one on a rule that
    /// reads one call alone: `amount <= 50 per day` looks like a total and
    /// is none.
    pub(crate) fn window_fits(&mut self, rule: &LimitRule) {
        let Some(per) = &rule.per else {
            return;
        };
        let name = &per.name;
        if !WINDOWS.contains(&name.as_str()) {
            let near = WINDOWS.iter().find(|w| name.strip_suffix('s') == Some(w));
            let fix = match near {
                Some(w) => format!("write `per {w}`"),
                None => {
                    "write `per minute`, `per hour`, `per day`, `per week` or `per month`".into()
                }
            };
            let why = format!("a limit has no window `per {name}`: {fix} (spec 8.3)");
            self.error(per.span, Code::AgentSetting, why);
            return;
        }
        let totals = self.totals_in(&rule.expr);
        for (span, total) in &totals {
            if total == "held" {
                self.error(
                    *span,
                    Code::Arguments, "`held` counts the calls under way now: it takes no window, so write the rule without `per` (spec 8.3)",
                );
            }
        }
        if totals.is_empty() {
            let why = format!(
                "this rule reads one call alone, so it has nothing to count `per {name}`: write `sum(…) <= … per {name}` for a total or `count <= … per {name}` for the number of calls, or leave `per {name}` out (spec 8.3)"
            );
            self.error(per.span, Code::AgentSetting, why);
        }
    }

    /// The names only a limit has that rule `e` uses: `count`, `sum`,
    /// `tokens`, `cost` and `held`.
    pub(crate) fn totals_in(&self, e: &kavach_ast::Expr) -> Vec<(kavach_ast::Span, String)> {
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
}

/// The uses of the limit names `tokens`, `cost`, `held`, `count` and `sum` in a rule.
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
            if builtin
                && matches!(
                    id.name.as_str(),
                    "count" | "sum" | "tokens" | "cost" | "held"
                )
            {
                self.found.push((id.span, id.name.clone()));
            }
        }
        kavach_ast::visit::walk_expr(self, e);
    }
}
