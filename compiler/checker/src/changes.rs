// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What changes a value in place (spec 2.2): `items.push(x)` and the like
//! need `items` to be a `let`, as assignment does.

use crate::checker::Checker;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// `items.push(x)` changes `items`, so it must be a `const` (spec 2.2).
    pub(crate) fn require_var(&mut self, base: &Expr, method: &str) {
        self.debug_change(|| {
            let what = crate::frozen::who(&crate::frozen::shown(base));
            format!("changes {what} with `{method}`")
        });
        self.check_round_change(base, method);
        self.check_invariant_in_loop(base);
        self.check_read_only_target(base, &format!("changed with `{method}`"));
        let how = format!("changed with `{method}`");
        let before = self.errors.len();
        self.check_frozen_target(base, (Code::CannotChange, &how), false, false);
        let root = base.whole();
        let ExprKind::Name(id) = &root.kind else {
            if self.errors.len() == before && !self.through_pointer(base) {
                self.check_changed_value(base, root, method);
            }
            return;
        };
        if self.in_contract {
            self.error(
                root.span,
                Code::Contract, format!("a contract can't change `{}` with `{method}`: contracts must be pure, and a check that changes what it checks hides the change (spec 7.5)", id.name),
            );
            return;
        }
        let kind = self
            .res
            .uses
            .get(&id.span.start)
            .map(|d| self.res.defs[*d].kind);
        // `x?.push(6)`: the method runs on `?`, a copy of what is inside.
        if id.name == "?" {
            self.error(
                root.span,
                Code::WrongPlace, format!("`?.{method}(…)` would change a copy of the value inside, not the value itself (spec 2.7): to change it only when it is there, test first, as `if d.contains_key(k) {{ d[k].{method}(…) }}` for a dict entry"),
            );
            return;
        }
        let name = &id.name;
        let module_const =
            (self.res.uses.get(&id.span.start)).is_some_and(|d| self.res.module_consts.contains(d));
        let message = match kind {
            Some(DefKind::Local { mutable: false }) if module_const => format!(
                "`{method}` changes `{name}`, but it is {}",
                kavach_resolver::MODULE_CONST_CHANGED
            ),
            Some(DefKind::Local { mutable: false }) => {
                format!("`{method}` changes `{name}`, but it is a `const`: declare it with `let`")
            }
            // A parameter is the caller's value, given as a copy (6.1).
            Some(DefKind::Param) => format!(
                "`{method}` changes `{name}`, but it is a parameter: copy it into a `let` first (`let items = {name}`), or make it `inout` to change the caller's value (spec 3.9)"
            ),
            _ => return,
        };
        self.error(root.span, Code::CannotChange, message);
    }

    /// `method` changes `base`, a part of `root`, which is no variable:
    /// `self`, which never changes (spec 2.5), or a value a call or a
    /// literal gives, which nothing keeps.
    fn check_changed_value(&mut self, base: &Expr, root: &Expr, method: &str) {
        let message = match &root.kind {
            ExprKind::SelfValue if self.in_contract => format!(
                "a contract can't change `self` with `{method}`: contracts must be pure, and a check that changes what it checks hides the change (spec 7.5)"
            ),
            // In an `inout self` method, `self` is a variable (spec 2.5).
            ExprKind::SelfValue if self.self_is_var() => return,
            ExprKind::SelfValue => {
                // `self.items` is `out.items` in the copy.
                format!(
                    "`self` can't change, and `{method}` would change it: change a copy and return it, as `let out = self`, `{}.{method}(…)`, then `out`, or mark the method `inout self` (spec 2.5)",
                    in_copy(base)
                )
            }
            ExprKind::Error => return,
            _ => format!(
                "`{method}` would change a value that nothing keeps, so the change would be lost: put the value in a `let` first (spec 2.2)"
            ),
        };
        let code = match self.in_contract {
            true => Code::Contract,
            false => Code::CannotChange,
        };
        self.error(root.span, code, message);
    }

    /// `numbers()[0] = 4`, where `target` is a part of a value that no
    /// variable holds: the change would be lost (spec 2.2). `xs[a:b] = ys`
    /// sets items of `xs` (2.19), but `xs[a:b][0] = y` one of a new list.
    pub(crate) fn check_kept_target(&mut self, target: &Expr) {
        let root = match &target.kind {
            ExprKind::Index { base, .. } => base.whole(),
            _ => target.whole(),
        };
        let kept = matches!(
            root.kind,
            ExprKind::Name(_) | ExprKind::SelfValue | ExprKind::Error
        );
        if !kept && !self.through_pointer(target) {
            self.error(
                root.span,
                Code::CannotChange,
                "this is a value that nothing keeps, so setting a part of it would be lost: put the value in a `let` first (spec 2.2)",
            );
        }
    }

    /// `count += 1` (or `log.push(x)`) inside a lambda or `spawn` block,
    /// where `count` is a variable from outside: only the copy changes
    /// (spec 3.3).
    pub(crate) fn check_captured_change(&mut self, target: &Expr) {
        let Some(&(body, what)) = self.copies.last() else {
            return;
        };
        let mut root = target;
        while let ExprKind::Field { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Index { base, .. } = &root.kind
        {
            root = base;
        }
        let ExprKind::Name(id) = &root.kind else {
            return;
        };
        let Some(&def) = self.res.uses.get(&id.span.start) else {
            return;
        };
        let d = &self.res.defs[def];
        let outside = matches!(d.kind, kavach_resolver::DefKind::Local { .. })
            && d.span.is_some_and(|s| s.start < body);
        if outside {
            let message = format!(
                "`{}` is a copy inside this {what}: the change doesn't reach the outside. Give the value back instead, or use `Shared` to share it (spec 3.3)",
                id.name
            );
            self.warn(target.span, Code::Check, &message);
        }
    }
}

/// `self.rows[0]` as it is written for a copy of `self` named `out`:
/// `out.rows[…]`.
fn in_copy(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Field { base, name, .. } => format!("{}.{}", in_copy(base), name.name),
        ExprKind::TupleField { base, index, .. } => format!("{}.{index}", in_copy(base)),
        ExprKind::Index { base, .. } => format!("{}[…]", in_copy(base)),
        _ => "out".to_string(),
    }
}
