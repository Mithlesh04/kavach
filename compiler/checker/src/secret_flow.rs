// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which variables hold a secret (spec 8.7). A variable given a secret,
//! when it is made or later (`=`, `+=`, `xs[i] =`), holds one everywhere in
//! its function, before that line too: a loop may come back to it. So
//! each variable's secrecy is settled once the whole file is checked, and
//! the places a variable went that a secret may not are reported then.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashSet;

#[derive(Default)]
pub(crate) struct Flow {
    /// Calls whose arguments were checked against their parameters.
    pub(crate) checked: HashSet<(u32, u32)>,
    /// Each variable given a value: whether the value was a secret
    /// already, and the variables it was made from.
    pub(crate) gets: Vec<(DefId, bool, Vec<DefId>)>,
    /// Where each variable went that a secret may not.
    pub(crate) reaches: Vec<Reach>,
    /// Calls of methods the program writes (`secret_methods.rs`).
    pub(crate) self_calls: Vec<crate::secret_methods::SelfCall>,
    /// The values messages of a failed `assert` show: each one's span,
    /// whether it is a secret already, and the variables it is made from.
    pub(crate) sides: Vec<((u32, u32), bool, Vec<DefId>)>,
    /// The parameters of the lambdas being checked, innermost last.
    pub(crate) own: Vec<Vec<DefId>>,
    /// Each function's parameters, but `self`.
    pub(crate) params: Vec<(DefId, DefId)>,
    /// `inout` parameters that aren't `secret`: what they are given goes
    /// back to the caller.
    pub(crate) inout: HashSet<DefId>,
    /// The secrets the value of each dot lambda being checked holds,
    /// innermost last: those of the receiver it was given to.
    pub(crate) its: Vec<Vec<crate::secrets::Hit>>,
    /// Each dot lambda given to a method, by its span: the receiver.
    pub(crate) dot_receivers: std::collections::HashMap<(u32, u32), Expr>,
    /// What the standard library is given for its keys, passwords and
    /// tokens (`written_keys.rs`).
    pub(crate) keys: Vec<crate::written_keys::Given>,
    /// The bodies of the lambdas written in the call of a list's `map`,
    /// `flat_map` or `parallel_map`, which may give a secret, and those
    /// calls, whose list holds what the lambda gives.
    pub(crate) item_lambdas: HashSet<(u32, u32)>,
    pub(crate) item_calls: HashSet<(u32, u32)>,
}

/// The list methods whose result holds what their lambda gives (spec 8.7).
const SECRET_ITEMS: [&str; 3] = ["map", "flat_map", "parallel_map"];

/// A place a variable went that a secret may not, and the message if it
/// holds one. `gives_back`: it is the result of the function itself.
pub(crate) struct Reach {
    pub(crate) def: DefId,
    pub(crate) span: Span,
    pub(crate) message: String,
    pub(crate) gives_back: bool,
}

/// Whether `hits` hold a secret already, and the variables among them.
pub(crate) fn made_of(hits: &[crate::secrets::Hit]) -> (bool, Vec<DefId>) {
    let now = hits.iter().any(|h| h.var.is_none());
    (now, hits.iter().filter_map(|h| h.var).collect())
}

impl Checker<'_> {
    /// Variable `def` is given `value`.
    pub(crate) fn flow_into(&mut self, def: DefId, value: &Expr) {
        let (now, from) = made_of(&self.secrets_in(value));
        self.secret_flow.gets.push((def, now, from));
    }

    /// `assert l == r` shows both sides when it fails (spec 11.8): a side
    /// made from a secret shows as `<secret>`.
    pub(crate) fn flow_assert(&mut self, e: &Expr) {
        let ExprKind::Binary(_, l, r) = &e.kind else {
            return;
        };
        for side in [l, r] {
            let (now, from) = made_of(&self.secrets_in(side));
            if now || !from.is_empty() {
                let at = (side.span.start, side.span.end);
                self.secret_flow.sides.push((at, now, from));
            }
        }
    }

    /// The names `pattern` binds are given parts of `value`.
    pub(crate) fn flow_pattern(&mut self, pattern: &Pattern, value: &Expr) {
        if let (PatternKind::Tuple(ps), ExprKind::Tuple(xs)) = (&pattern.kind, &value.kind)
            && ps.len() == xs.len()
        {
            for (p, x) in ps.iter().zip(xs) {
                self.flow_pattern(p, x);
            }
            return;
        }
        for def in self.bound(pattern) {
            self.flow_into(def, value);
        }
    }

    /// `if let` and `match` give their names parts of the value matched.
    pub(crate) fn flow_branches(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::IfLet { name, value, .. } => {
                if let Some(&def) = self.decl.get(&name.span.start) {
                    self.flow_into(def, value);
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                for arm in arms {
                    self.flow_pattern(&arm.pattern, scrutinee);
                }
            }
            _ => {}
        }
    }

    /// `target = value`, or `target op= value`.
    pub(crate) fn flow_assign(&mut self, target: &Expr, value: &Expr) {
        match (&target.kind, &value.kind) {
            (ExprKind::Tuple(ts), ExprKind::Tuple(xs)) if ts.len() == xs.len() => {
                ts.iter().zip(xs).for_each(|(t, x)| self.flow_assign(t, x))
            }
            (ExprKind::Tuple(ts), _) => ts.iter().for_each(|t| self.flow_assign(t, value)),
            _ => self.flow_assign_one(target, value),
        }
    }

    fn flow_assign_one(&mut self, target: &Expr, value: &Expr) {
        let here = (target.span.start, target.span.end);
        match &target.kind {
            ExprKind::Name(_) => self.flow_into_root(target, &[value]),
            // As when the record is made: only a `secret` field takes one.
            ExprKind::Field { name, .. } if !self.secret.contains(&here) => {
                for hit in self.not_own(target, self.secrets_in(value)) {
                    let message = format!(
                        "`{}` is secret, so it can't go into the field `{}`, which isn't `secret`; mark it `secret`, or use `reveal(…)` if you really mean to",
                        hit.name, name.name
                    );
                    self.report_secret(hit, message);
                }
            }
            ExprKind::Field { .. } => {}
            ExprKind::Index { base, index } => self.flow_into_root(base, &[value, index]),
            _ => self.flow_into_root(target, &[value]),
        }
    }

    /// Notes the receiver of a method's call for the dot lambdas given
    /// to it, before they are checked: their value is a part of it.
    pub(crate) fn note_dot_receivers(&mut self, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, .. } = &callee.kind else {
            return;
        };
        for a in args {
            if let ExprKind::DotLambda(_) = &a.value.kind {
                let span = (a.value.span.start, a.value.span.end);
                self.secret_flow
                    .dot_receivers
                    .insert(span, (**base).clone());
            }
        }
    }

    /// `keys.map(k => renew(k))`: a lambda written in the call of a
    /// list's `map`, `flat_map` or `parallel_map` may give a secret, and
    /// the list is one then (spec 8.7). One kept in a variable, or given
    /// to a function of the program, may not.
    pub(crate) fn note_secret_items(&mut self, call: Span, recv: &Ty, name: &str, args: &[Arg]) {
        if !matches!(recv, Ty::List(_)) || !SECRET_ITEMS.contains(&name) {
            return;
        }
        for a in args {
            if let ExprKind::Lambda { body, .. } | ExprKind::DotLambda(body) = &a.value.kind {
                let flow = &mut self.secret_flow;
                flow.item_lambdas.insert((body.span.start, body.span.end));
                flow.item_calls.insert((call.start, call.end));
            }
        }
    }

    /// A method's call: the lambdas given to it take parts of its
    /// receiver. Its other arguments are refused when they hold a secret,
    /// as any call's are (`calls.rs`).
    pub(crate) fn flow_call(&mut self, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, .. } = &callee.kind else {
            return;
        };
        for a in args {
            if let ExprKind::Lambda { params, .. } = &a.value.kind {
                for p in params {
                    if let Some(&def) = self.decl.get(&p.name.span.start) {
                        self.flow_into(def, base);
                    }
                }
            }
        }
    }

    /// `values` are stored in a part of `place`: its variable holds what
    /// they hold. Only a variable of this function may: a secret stored in
    /// `self` or an `inout` parameter would reach the caller unseen.
    fn flow_into_root(&mut self, place: &Expr, values: &[&Expr]) {
        let mut root = place;
        while let ExprKind::Index { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Field { base, .. } = &root.kind
        {
            // A part of a `secret` field may hold one.
            if self.secret.contains(&(root.span.start, root.span.end)) {
                return;
            }
            root = base;
        }
        let def = match &root.kind {
            ExprKind::Name(id) => self.res.uses.get(&id.span.start).copied(),
            _ => None,
        };
        match def.filter(|d| !self.secret_flow.inout.contains(d)) {
            Some(def) => values.iter().for_each(|x| self.flow_into(def, x)),
            None => {
                for x in values {
                    for hit in self.not_own(root, self.secrets_in(x)) {
                        let message = format!(
                            "`{}` is secret, so it can't be stored here: only a variable of this function, a `secret` field or an `inout secret` parameter holds one; use `reveal(…)` if you really mean to",
                            hit.name
                        );
                        self.report_secret(hit, message);
                    }
                }
            }
        }
    }

    /// Place `e` is given to the `inout secret` parameter `param`: what
    /// comes back may be a secret, so only a place for one may take it.
    pub(crate) fn flow_back(&mut self, e: &Expr, param: &str) {
        let mut root = e;
        while let ExprKind::Index { base, .. } | ExprKind::Field { base, .. } = &root.kind {
            if self.secret.contains(&(root.span.start, root.span.end)) {
                return;
            }
            root = base;
        }
        let def = match &root.kind {
            ExprKind::Name(id) => self.res.uses.get(&id.span.start).copied(),
            _ => None,
        };
        let place = match (&e.kind, def) {
            (ExprKind::Field { name, .. }, _) => format!("the field `{}`", name.name),
            (_, Some(def)) if !self.secret_flow.inout.contains(&def) => {
                self.secret_flow.gets.push((def, true, Vec::new()));
                return;
            }
            (_, Some(def)) => format!("the `inout` parameter `{}`", self.def_name(def)),
            _ => "this place".to_string(),
        };
        self.error(
            e.span,
            Code::Secret,
            format!("`{param}` is `inout secret`, so what it gives back can't go into {place}, which isn't `secret`: mark it `secret` (spec 8.7)"),
        );
    }

    /// `hits` without `self`, when `place` is a part of `self`: what
    /// `self` holds may be stored in `self`.
    fn not_own(
        &self,
        place: &Expr,
        mut hits: Vec<crate::secrets::Hit>,
    ) -> Vec<crate::secrets::Hit> {
        let mut root = place;
        while let ExprKind::Index { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Field { base, .. } = &root.kind
        {
            root = base;
        }
        if matches!(root.kind, ExprKind::SelfValue) {
            hits.retain(|h| h.var.is_none() || h.var != self.current_fn);
        }
        hits
    }

    /// Settles which variables hold a secret, then reports where those
    /// went that a secret may not.
    pub(crate) fn check_secrets_later(&mut self, file: &mut File) {
        let gets = std::mem::take(&mut self.secret_flow.gets);
        loop {
            let before = self.secret_defs.len();
            for (def, now, from) in &gets {
                if *now || from.iter().any(|d| self.secret_defs.contains(d)) {
                    self.secret_defs.insert(*def);
                }
            }
            if self.secret_defs.len() == before {
                break;
            }
        }
        let reaches = std::mem::take(&mut self.secret_flow.reaches);
        let calls = std::mem::take(&mut self.secret_flow.self_calls);
        let (told, on) = self.method_secrets(&gets, &reaches, &calls);
        let held = self.note_secret_panics(file, on, &gets, &calls);
        let vars = self.secret_defs.iter().chain(&held).copied();
        self.made.facts.secret_vars = vars.collect();
        for (at, now, from) in std::mem::take(&mut self.secret_flow.sides) {
            let secret = |d| self.secret_defs.contains(d) || held.contains(d);
            if now || from.iter().any(secret) {
                self.made.facts.secret_sides.insert(at);
            }
        }
        let mut seen = HashSet::new();
        for r in reaches {
            if self.secret_defs.contains(&r.def) && seen.insert((r.span.start, r.message.clone())) {
                self.error(r.span, Code::Secret, r.message);
            }
        }
        for (span, message) in told {
            self.error(span, Code::Secret, message);
        }
    }

    /// The variables `p` binds, at any depth.
    pub(crate) fn bound(&self, p: &Pattern) -> Vec<DefId> {
        let mut names = Vec::new();
        names_in(p, &mut names);
        (names.into_iter())
            .filter_map(|id| self.decl.get(&id.span.start).copied())
            .collect()
    }
}

fn names_in<'p>(p: &'p Pattern, out: &mut Vec<&'p Ident>) {
    match &p.kind {
        PatternKind::Binding(id) | PatternKind::Typed(id, _) => out.push(id),
        PatternKind::Tuple(ps) | PatternKind::AnyOf(ps) => ps.iter().for_each(|x| names_in(x, out)),
        PatternKind::Variant {
            fields: Some(fs), ..
        } => fs.iter().for_each(|f| names_in(&f.pattern, out)),
        PatternKind::Ok(x) | PatternKind::Err(x) => names_in(x, out),
        PatternKind::List { items, rest } => {
            items.iter().for_each(|it| names_in(&it.pattern, out));
            out.extend(rest.iter());
        }
        PatternKind::Record(fields) => fields.iter().for_each(|f| names_in(&f.pattern, out)),
        _ => {}
    }
}
