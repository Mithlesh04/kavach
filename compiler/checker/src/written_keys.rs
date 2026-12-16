// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A key, a password or a token written in the program (spec 8.7): a
//! warning, where one is given to the standard library, as anyone who can
//! read the program can read it. Only a value made of nothing but
//! literals counts, so a value that came from outside never warns.
//! `test` blocks, `example` clauses and `name.test.kav` files use made-up
//! ones (the last are left out by the driver, which knows the files).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashMap;

/// The parameters of the standard library that take one, each with the
/// environment variable the warning shows.
const PARAMS: [(&str, &str); 3] = [
    ("key", "APP_KEY"),
    ("password", "APP_PASSWORD"),
    ("token", "APP_TOKEN"),
];

/// Methods that give their receiver's text or bytes in another form.
const FORMS: [&str; 5] = ["bytes", "repeat", "trim", "lower", "upper"];

/// An argument given to such a parameter.
pub(crate) struct Given {
    value: Expr,
    /// Its place in `PARAMS`.
    param: usize,
    /// A TLS private key, which is PEM text: other text is no key.
    pem: bool,
}

/// What a value written in the program holds.
#[derive(Clone, Copy, Default)]
struct Written {
    /// Some text, bytes or a number: `""` is no key.
    something: bool,
    /// The header of a private key in PEM text.
    pem: bool,
}

impl Written {
    fn and(self, other: Written) -> Written {
        Written {
            something: self.something || other.something,
            pem: self.pem || other.pem,
        }
    }
}

impl Checker<'_> {
    /// Notes the arguments a function of the standard library is given
    /// for its keys, passwords and tokens: those of its `secret`
    /// parameters that take one.
    pub(crate) fn note_keys(
        &mut self,
        args: &[Arg],
        params: &[(String, Ty, bool)],
        secret: &[bool],
    ) {
        if self.in_example {
            return;
        }
        // A TLS private key goes with its certificate; `sign_cookie`'s key
        // is any text.
        let tls = params
            .iter()
            .any(|p| p.0 == "cert" || p.0.starts_with("argument "));
        for (i, a) in args.iter().enumerate() {
            let i = match &a.name {
                Some(n) => params.iter().position(|p| p.0 == n.name),
                None => Some(i).filter(|i| *i < params.len()),
            };
            let Some(i) = i.filter(|i| secret.get(*i) == Some(&true)) else {
                continue;
            };
            let (name, ty, _) = &params[i];
            // `accept_tls`'s key has no name: `argument 2`.
            let unnamed = name.starts_with("argument ").then_some(0);
            if let Some(param) = (PARAMS.iter().position(|(p, _)| p == name)).or(unnamed) {
                let pem = tls && param == 0 && *ty == Ty::Prim(Prim::String);
                let value = a.value.clone();
                (self.secret_flow.keys).push(Given { value, param, pem });
            }
        }
    }

    /// Warns of each that is written in the program.
    pub(crate) fn check_written_keys(&mut self, file: &File) {
        let given = std::mem::take(&mut self.secret_flow.keys);
        if given.is_empty() {
            return;
        }
        let tests: Vec<Span> = (file.items.iter())
            .filter(|i| matches!(i.kind, ItemKind::Test(_)))
            .map(|i| i.span)
            .collect();
        let mut consts = Consts {
            checker: self,
            values: HashMap::new(),
        };
        walk_file(&mut consts, &mut file.clone());
        let values = consts.values;
        for g in given {
            let span = g.value.span;
            let within = |s: &Span| s.start <= span.start && span.end <= s.end;
            // An argument that is an error already says enough.
            if tests.iter().any(within) || self.errors.iter().any(|d| within(&d.span)) {
                continue;
            }
            let held = self.written(&g.value, &values, 0);
            if held.is_some_and(|w| w.something && (w.pem || !g.pem)) {
                let (what, variable) = PARAMS[g.param];
                let message = format!(
                    "this {what} is written in the program, so anyone who can read the program can read it: keep it outside, in an environment variable, and read it with `env(\"{variable}\")` (spec 8.7, 10.13)"
                );
                self.warn(span, Code::Secret, &message);
            }
        }
    }

    /// What `e` holds when it is made of nothing but literals, `const`s
    /// set to such values among them; `None` for any other value.
    fn written(&self, e: &Expr, consts: &HashMap<DefId, Expr>, depth: u32) -> Option<Written> {
        if depth > 32 {
            return None;
        }
        let go = |x: &Expr| self.written(x, consts, depth + 1);
        let all = |xs: Vec<&Expr>| {
            (xs.into_iter()).try_fold(Written::default(), |w, x| Some(w.and(go(x)?)))
        };
        let number = Some(Written {
            something: true,
            pem: false,
        });
        match &e.kind {
            ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_) | ExprKind::Char(_) => {
                number
            }
            ExprKind::Str(parts) => parts.iter().try_fold(Written::default(), |w, p| {
                Some(w.and(match p {
                    StrPart::Text(t) => Written {
                        something: !t.trim().is_empty(),
                        pem: t.contains("PRIVATE KEY"),
                    },
                    StrPart::Expr(x) => go(x)?,
                }))
            }),
            ExprKind::Name(id) => go(consts.get(self.res.uses.get(&id.span.start)?)?),
            ExprKind::List(xs) => all(xs.iter().collect()),
            ExprKind::Binary(BinaryOp::Add, l, r) => Some(go(l)?.and(go(r)?)),
            ExprKind::Try { expr, .. } | ExprKind::Catch { expr, .. } => go(expr),
            ExprKind::Call { callee, args, .. } => {
                let given = all(args.iter().map(|a| &a.value).collect())?;
                match &callee.kind {
                    ExprKind::Name(id) if id.name == "Bytes" => Some(given),
                    // What these give follows from what they are given.
                    ExprKind::Field { base, name, .. } => match self.std_module_of(base) {
                        Some("base64") if name.name == "decode" => Some(given),
                        Some("crypto") if name.name.starts_with("sha") => Some(given),
                        Some(_) => None,
                        None if FORMS.contains(&name.name.as_str()) => go(base),
                        None => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The standard library module `e` names, as `base64` in
    /// `base64.decode(…)`.
    fn std_module_of(&self, e: &Expr) -> Option<&str> {
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = self.res.uses.get(&id.span.start)?;
        self.std_modules.get(def).map(String::as_str)
    }
}

/// Finds every `const`'s value, in functions and in modules.
struct Consts<'c, 'r> {
    checker: &'c Checker<'r>,
    values: HashMap<DefId, Expr>,
}

impl VisitMut for Consts<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Let {
            mutable: false,
            pattern,
            value,
            ..
        } = &s.kind
            && let PatternKind::Binding(id) = &pattern.kind
            && let Some(&def) = self.checker.decl.get(&id.span.start)
        {
            self.values.insert(def, value.clone());
        }
        walk_stmt(self, s);
    }
}
