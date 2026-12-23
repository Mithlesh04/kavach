// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Secrets (spec 2.11, 8.7): where a secret value may go, and where it
//! may not: text, prints, parameters and results that aren't `secret`.
//! Which variables hold one is in `secret_flow.rs`.

use crate::checker::Checker;
use crate::secret_flow::Reach;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

impl Checker<'_> {
    /// Whether `e` holds a secret, anywhere in it (spec 2.11, 8.7): `into`
    /// is where it goes, which may not take one.
    pub(crate) fn check_secret(&mut self, e: &Expr, into: &str) {
        let into = if into == "text" {
            "text".to_string()
        } else {
            format!("`{into}`")
        };
        for hit in self.secrets_in(e) {
            let message = format!(
                "`{}` is secret, so it can't go into {into}; use `reveal(…)` if you really mean to",
                hit.name
            );
            self.report_secret(hit, message);
        }
    }

    /// Passing a secret where nothing may receive it: an argument of a
    /// parameter, or a field, that isn't marked `secret` (spec 8.7).
    pub(crate) fn check_secret_arg(&mut self, e: &Expr, what: &str, name: &str, owner: &str) {
        // A built-in's parameters have no names: `argument 1` is the first.
        let unnamed = name
            .strip_prefix("argument ")
            .and_then(|n| n.parse::<usize>().ok());
        for hit in self.secrets_in(e) {
            let message = match unnamed {
                Some(n) => format!(
                    "`{}` is secret, so it can't go into the {} argument of {owner}, which isn't `secret`; use `reveal(…)` if you really mean to",
                    hit.name,
                    ordinal(n)
                ),
                None => format!(
                    "`{}` is secret, so it can't go into the {what} `{name}` of {owner}, which isn't `secret`; mark it `secret`, or use `reveal(…)` if you really mean to",
                    hit.name
                ),
            };
            self.report_secret(hit, message);
        }
    }

    /// The default value of parameter `p`, of type `ty`, of function
    /// `of`: a secret only for a `secret` parameter (spec 8.7).
    pub(crate) fn param_default(&mut self, p: &Param, ty: &crate::ty::Ty, of: &str) {
        let Some(default) = &p.default else { return };
        self.check_expect(default, ty);
        if !p.is_secret {
            self.check_secret_arg(default, "argument", &p.name.name, &format!("`{of}`"));
        }
    }

    /// A field of record `def` set with `with`: as in the record's literal,
    /// only a `secret` field may take a secret (spec 8.7).
    pub(crate) fn check_with_secret(
        &mut self,
        secret: bool,
        value: &Expr,
        field: &str,
        def: DefId,
    ) {
        if !secret {
            let owner = format!("`{}`", self.def_name(def));
            self.check_secret_arg(value, "field", field, &owner);
        }
    }

    /// The secret parts of `e`: everything made from a secret is one, up
    /// to `reveal(…)` (spec 8.7).
    pub(crate) fn secrets_in(&self, e: &Expr) -> Vec<Hit> {
        let mut hits = Vec::new();
        self.find_secrets(e, &mut hits);
        hits
    }

    /// Reports `hit` now when it is a secret already, or once every
    /// variable's secrecy is known when it is a variable (`secret_flow.rs`).
    pub(crate) fn report_secret(&mut self, hit: Hit, message: String) {
        self.report_hit(hit, message, false);
    }

    /// `report_secret`; `gives_back` for the result of a function itself.
    fn report_hit(&mut self, hit: Hit, message: String, gives_back: bool) {
        match hit.var {
            None => self.error(hit.span, Code::Secret, message),
            Some(def) => self.secret_flow.reaches.push(Reach {
                def,
                span: hit.span,
                message,
                gives_back,
            }),
        }
    }

    fn find_secrets(&self, e: &Expr, out: &mut Vec<Hit>) {
        let here = (e.span.start, e.span.end);
        let now = |name: String| Hit {
            span: e.span,
            name,
            var: None,
            it: false,
        };
        match &e.kind {
            ExprKind::Field { name, .. } if self.secret.contains(&here) => {
                out.push(now(name.name.clone()))
            }
            // A variable: secret if it is given one anywhere (`secret_flow.rs`).
            ExprKind::Name(id) => {
                if let Some(&def) = self.res.uses.get(&id.span.start)
                    && (self.locals.contains_key(&def) || self.secret_defs.contains(&def))
                {
                    out.push(Hit {
                        span: e.span,
                        name: id.name.clone(),
                        var: Some(def),
                        it: false,
                    })
                }
            }
            // In a method, what it is called on, which may be a secret
            // (`secret_methods.rs`): the method stands for its `self`.
            ExprKind::SelfValue => out.extend(self.current_fn.map(|f| Hit {
                span: e.span,
                name: "self".to_string(),
                var: Some(f),
                it: false,
            })),
            // `t["pin"]` of a table, a `secret` column (spec 14.34).
            ExprKind::Index { base, index }
                if self.secret.contains(&crate::user_index::at(base, index)) =>
            {
                if let ExprKind::Str(parts) = &index.kind
                    && let [StrPart::Text(column)] = parts.as_slice()
                {
                    out.push(now(column.clone()));
                }
            }
            // `env(…)` (spec 10.13), or a function whose result is
            // `secret` (8.7).
            ExprKind::Call { callee, .. } if self.secret.contains(&here) => {
                let name = match &callee.kind {
                    ExprKind::Name(id) => &id.name,
                    ExprKind::Field { name, .. } => &name.name,
                    _ => "the call",
                };
                out.push(now(format!("{name}(…)")))
            }
            ExprKind::Call { callee, args, .. } => {
                if matches!(&callee.kind, ExprKind::Name(id) if id.name == "reveal") {
                    return;
                }
                // A method's result is made from its receiver.
                if let ExprKind::Field { base, .. } = &callee.kind {
                    self.find_secrets(base, out);
                }
                // And a list's `map` from what its lambda gives
                // (`secret_flow.rs`); its value is a part of the receiver.
                if self.secret_flow.item_calls.contains(&here) {
                    for a in args {
                        if let ExprKind::Lambda { body, .. } | ExprKind::DotLambda(body) =
                            &a.value.kind
                        {
                            let mut given = Vec::new();
                            self.find_secrets(body, &mut given);
                            out.extend(given.into_iter().filter(|h| !h.it));
                        }
                    }
                }
                // Arguments checked against parameters were refused there
                // when they hold a secret, or went to a `secret` one: the
                // result is secret only when the function's is.
                if !self.secret_flow.checked.contains(&here) {
                    for a in args {
                        self.find_secrets(&a.value, out);
                    }
                }
            }
            // A dot lambda's value: a part of the receiver it was given to.
            ExprKind::It => {
                let hits = self.secret_flow.its.last().into_iter().flatten();
                out.extend(hits.map(|h| Hit {
                    span: e.span,
                    it: true,
                    ..h.clone()
                }))
            }
            ExprKind::Field { base, .. }
            | ExprKind::TupleField { base, .. }
            | ExprKind::Unary(_, base)
            | ExprKind::FromEnd(base)
            | ExprKind::Try { expr: base, .. }
            | ExprKind::Spawn(_, base, _)
            | ExprKind::On { value: base, .. } => self.find_secrets(base, out),
            ExprKind::Binary(_, l, r)
            | ExprKind::Index { base: l, index: r }
            | ExprKind::Catch {
                expr: l,
                handler: r,
                ..
            } => {
                self.find_secrets(l, out);
                self.find_secrets(r, out);
            }
            ExprKind::Compare(first, links) => {
                self.find_secrets(first, out);
                links.iter().for_each(|(_, x)| self.find_secrets(x, out));
            }
            ExprKind::List(xs)
            | ExprKind::ListOf(xs)
            | ExprKind::Tuple(xs)
            | ExprKind::Dims(xs) => xs.iter().for_each(|x| self.find_secrets(x, out)),
            ExprKind::Map(pairs) => pairs.iter().for_each(|(k, v)| {
                self.find_secrets(k, out);
                self.find_secrets(v, out);
            }),
            ExprKind::AnonRecord(fields) => {
                fields.iter().for_each(|(_, x)| self.find_secrets(x, out))
            }
            // A named record's fields were checked as its literal's are
            // (`fields.rs`): a `secret` one holds a secret, the copy doesn't.
            ExprKind::With { base, fields } => {
                self.find_secrets(base, out);
                if !self.secret_flow.checked.contains(&here) {
                    fields.iter().for_each(|(_, x)| self.find_secrets(x, out));
                }
            }
            ExprKind::Part { start, end, step } => {
                for x in [start, end, step].into_iter().flatten() {
                    self.find_secrets(x, out);
                }
            }
            // A branch's value: not the condition (spec 8.7).
            ExprKind::If {
                then, otherwise, ..
            }
            | ExprKind::IfLet {
                then, otherwise, ..
            } => {
                if let Some(x) = tail(then) {
                    self.find_secrets(x, out);
                }
                if let Some(x) = otherwise {
                    self.find_secrets(x, out);
                }
            }
            ExprKind::Match { arms, .. } => arms
                .iter()
                .for_each(|arm| self.find_secrets(&arm.body, out)),
            ExprKind::Block(b)
            | ExprKind::ItemsFor { body: b, .. }
            | ExprKind::Arena(b)
            | ExprKind::Unsafe(b)
            | ExprKind::Scoped { body: b, .. }
            | ExprKind::Provide { body: b, .. } => {
                if let Some(x) = tail(b) {
                    self.find_secrets(x, out);
                }
            }
            // A lambda can't return a secret but what its own parameters
            // were given (`lambdas.rs`); text with a secret in it is
            // refused where the secret goes in (`exprs.rs`).
            _ => {}
        }
    }

    /// Entering (or leaving) the dot lambda at `span`: its value holds
    /// what the receiver it was given to holds, and like a lambda's
    /// parameters, it may be given back (spec 8.7).
    pub(crate) fn dot_lambda_secrets(&mut self, span: Span, enter: bool) {
        if !enter {
            self.secret_flow.its.pop();
            self.secret_flow.own.pop();
            return;
        }
        let receiver = self
            .secret_flow
            .dot_receivers
            .get(&(span.start, span.end))
            .cloned();
        let hits = receiver.map(|r| self.secrets_in(&r)).unwrap_or_default();
        self.secret_flow.its.push(hits);
        self.secret_flow.own.push(Vec::new());
    }

    /// A secret returned from a function, or a lambda, whose result isn't
    /// `secret` (spec 8.7): `name` is the function's. A lambda may give
    /// back what its own parameters were given: the call it is given to
    /// gives a secret then (`secret_flow.rs`).
    pub(crate) fn check_secret_return(&mut self, e: &Expr, name: &str) {
        let own = match name {
            "this lambda" => self.secret_flow.own.last().cloned().unwrap_or_default(),
            _ => Vec::new(),
        };
        // A lambda written in a list's `map` may give one (`secret_flow.rs`).
        let at = (e.span.start, e.span.end);
        if name == "this lambda" && self.secret_flow.item_lambdas.contains(&at) {
            return;
        }
        for hit in self.secrets_in(e) {
            if hit.var.is_some_and(|d| own.contains(&d)) || (hit.it && name == "this lambda") {
                continue;
            }
            let secret = &hit.name;
            let message = if name == "this lambda" {
                format!(
                    "`{secret}` is secret, and a lambda can't return a secret: return it from a named function with `-> secret …` (spec 8.7), or use `reveal(…)` if you really mean to"
                )
            } else {
                format!(
                    "`{secret}` is secret, so `{name}` can't return it: write `-> secret …` for its result (spec 8.7), or use `reveal(…)` if you really mean to"
                )
            };
            self.report_hit(hit, message, name != "this lambda");
        }
    }
}

/// A secret part of an expression: where, its name, and the variable it
/// is, whose secrecy is settled once the whole file is checked. `it`: the
/// value of a dot lambda, which the lambda may give back.
#[derive(Clone)]
pub(crate) struct Hit {
    pub(crate) span: Span,
    pub(crate) name: String,
    pub(crate) var: Option<DefId>,
    pub(crate) it: bool,
}

/// The last line of `b`, when it is a value.
fn tail(b: &Block) -> Option<&Expr> {
    match b.stmts.last().map(|s| &s.kind) {
        Some(StmtKind::Expr(x)) => Some(x),
        _ => None,
    }
}

/// `1` as "first", for a built-in's unnamed parameters.
fn ordinal(n: usize) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        _ => format!("{n}th"),
    }
}
