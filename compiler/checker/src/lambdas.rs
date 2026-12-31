// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lambdas (spec 3.3): their parameter types from where they are used,
//! and those whose types are settled after the rest of the function.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

impl Checker<'_> {
    /// `let f = x => …` with untyped parameters: the lambda gets a type
    /// with unknown parts now, and its body is checked later (see
    /// `deferred`), so `x.len()` inside it knows what `x` is.
    pub(crate) fn defer_lambda(&mut self, pattern: &Pattern, value: &Expr) -> bool {
        let (PatternKind::Binding(id), ExprKind::Lambda { params, .. }) =
            (&pattern.kind, &value.kind)
        else {
            return false;
        };
        let Some(&def) = self.decl.get(&id.span.start) else {
            return false;
        };
        if params.iter().all(|p| p.ty.is_some()) {
            return false;
        }
        let types = params
            .iter()
            .map(|p| match &p.ty {
                Some(t) => self.lower(t, None),
                None => self.fresh(),
            })
            .collect();
        let ty = Ty::Fn(types, Box::new(self.fresh()), None);
        self.locals.insert(def, ty.clone());
        self.deferred.insert(def, (value.clone(), ty));
        true
    }

    /// Checks the body of deferred lambda `def`, or of every one left
    /// when `def` is `None`.
    pub(crate) fn check_deferred(&mut self, def: Option<DefId>) {
        let waiting: Vec<DefId> = match def {
            Some(d) => vec![d],
            None => {
                let mut all: Vec<DefId> = self.deferred.keys().copied().collect();
                all.sort_unstable();
                all
            }
        };
        for d in waiting {
            if let Some((lambda, ty)) = self.deferred.remove(&d) {
                // One that fails has that in its type (spec 3.3).
                let actual = self.infer(&lambda, Some(&ty));
                if let Ty::Fn(_, r, _) = &actual
                    && matches!(**r, Ty::Result(..))
                {
                    self.locals.insert(d, actual);
                }
            }
        }
    }

    /// A method that gives nothing runs its function for what it does,
    /// as `for_each` (spec 14.2): a lambda there that ends in an `if` with
    /// no `else` gives nothing either.
    pub(crate) fn runs_for_effect(&mut self, params: &[Ty], ret: &Ty, args: &[Arg]) {
        for (p, a) in params.iter().zip(args) {
            if let (Ty::Fn(_, given, _), ExprKind::Lambda { body, .. }) = (p, &a.value.kind)
                && *ret == Ty::Unit
                && self.inf.is_open(given)
                && ends_in_if(body)
            {
                self.inf.unify(given, &Ty::Unit);
            }
        }
    }

    /// `level.map(t => crypto.sha256(t))`: the `U` the call works out is
    /// what the function gives, `Bytes<len: 32>`, with its number (spec
    /// 2.9), and so is a `String<max: n>` (2.1). Whether `gives` decided
    /// `want`.
    pub(crate) fn keeps_number(&mut self, gives: &Ty, want: &Ty) -> bool {
        matches!(self.inf.shallow_keep(gives), Ty::Sized(..))
            && self.inf.is_open(want)
            && self.inf.unify(want, gives)
    }

    /// The parameters and result of the function type `expected` asks a
    /// lambda of `count` parameters for: its own, an optional's, or an
    /// inline union's one such member.
    pub(crate) fn wanted_fn(&self, expected: Option<&Ty>, count: usize) -> Option<(Vec<Ty>, Ty)> {
        match self.inf.shallow(expected?) {
            Ty::Fn(ps, r, _) if ps.len() == count => Some((ps, *r)),
            Ty::Optional(inner) => self.wanted_fn(Some(&inner), count),
            Ty::Union(members) => {
                let mut fns = (members.iter()).filter_map(|m| self.wanted_fn(Some(m), count));
                fns.next().filter(|_| fns.next().is_none())
            }
            _ => None,
        }
    }

    pub(crate) fn lambda(
        &mut self,
        params: &[LambdaParam],
        body: &Expr,
        expected: Option<&Ty>,
    ) -> Ty {
        let (want_params, want_ret) = self.wanted_fn(expected, params.len()).unzip();
        // A `try` or `fail` inside is the lambda's own (spec 3.3): its
        // error is the one wanted, or the first it meets.
        // Any other is wanted as it is written, its `max` too (2.1).
        let (want_ret, want_err) = match want_ret.as_ref().map(|r| self.inf.shallow(r)) {
            Some(Ty::Result(ok, err)) => (Some(*ok), Some(*err)),
            _ => (want_ret, None),
        };
        let err = want_err.clone().unwrap_or_else(|| self.fresh());
        let outer_ctx = self.ctx.clone();
        let mut ctx = outer_ctx.clone().unwrap_or(crate::checker::Ctx {
            name: String::new(),
            ret: Ty::Error,
            ret_secret: false,
            errors: None,
            self_ty: None,
            self_inout: false,
            result: Ty::Error,
        });
        ctx.name = "this lambda".into();
        // A lambda keeps a copy of `self`, which it can't change (2.5).
        ctx.self_inout = false;
        // A `return` inside ends the lambda's call (spec 3.3), with the
        // lambda's own result.
        let own_ret = want_ret.clone().unwrap_or_else(|| self.fresh());
        ctx.ret = own_ret.clone();
        ctx.ret_secret = false;
        ctx.errors = Some(err.clone());
        self.ctx = Some(ctx);
        let outer_failed = std::mem::replace(&mut self.lambda_failed, false);
        let mut types = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let t = match (&p.ty, &want_params) {
                (Some(ty), _) => self.lower(ty, None),
                (None, Some(ps)) => self.own_number(&ps[i]),
                (None, None) => self.fresh(),
            };
            if let Some(&def) = self.decl.get(&p.name.span.start) {
                self.locals.insert(def, t.clone());
            }
            types.push(t);
        }
        let own = params
            .iter()
            .filter_map(|p| self.decl.get(&p.name.span.start));
        self.secret_flow.own.push(own.copied().collect());
        self.copies.push((body.span.start, "lambda"));
        self.own_thread.push(false);
        self.note_lambda(params, body.span);
        let outer_loops = std::mem::take(&mut self.loops);
        // A body checked against the wanted result gives that type: a
        // `Node` body is a `Node?` lambda where one is wanted (spec 2.7).
        let ret = match want_ret {
            // Run for what it does: an `if` with no `else` ends it, as it
            // may end any block whose value isn't used (spec 4.1).
            Some(r) if matches!(self.inf.shallow(&r), Ty::Unit) && ends_in_if(body) => {
                self.branch(body, None, false);
                self.expr_types.push((body.span, Ty::Unit));
                r
            }
            Some(r) => {
                self.check_result(body, &r, !written_bytes(body));
                r
            }
            // The last value fits what a `return` gave, as a value fits
            // where it goes: a `T` fills a `return none`'s `T?` (spec 3.3).
            None => {
                let t = self.value(body, None);
                if matches!(self.inf.shallow(&t), Ty::Never)
                    || self.fits(&t, &own_ret, crate::fits::Flow::Typed)
                {
                    own_ret
                } else {
                    let (want, got) = (self.show(&own_ret), self.show(&t));
                    self.error(
                        body.span,
                        Code::TypeMismatch,
                        format!(
                            "this lambda's `return` gives `{want}`, but its last value is `{got}`"
                        ),
                    );
                    t
                }
            }
        };
        self.check_secret_return(body, "this lambda");
        self.secret_flow.own.pop();
        self.loops = outer_loops;
        self.copies.pop();
        self.own_thread.pop();
        self.lambdas.pop();
        self.ctx = outer_ctx;
        let failed = std::mem::replace(&mut self.lambda_failed, outer_failed);
        let ret = match failed {
            true => Ty::Result(Box::new(ret), Box::new(err)),
            false => ret,
        };
        Ty::Fn(types, Box::new(ret), None)
    }
}

/// Whether `e` ends in an `if` or `if let` with no `else` on some way
/// through it.
fn ends_in_if(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Block(b) => {
            matches!(b.stmts.last().map(|s| &s.kind), Some(StmtKind::Expr(e)) if ends_in_if(e))
        }
        ExprKind::If { otherwise, .. } | ExprKind::IfLet { otherwise, .. } => {
            otherwise.as_deref().is_none_or(ends_in_if)
        }
        _ => false,
    }
}

/// Whether `e`, a lambda's body, ends with `Bytes([1, 2])`, whose length nobody
/// wrote as a type: it isn't kept, as a list literal's items' isn't.
pub(crate) fn written_bytes(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Block(b) => matches!(b.stmts.last().map(|s| &s.kind),
            Some(StmtKind::Expr(x)) if written_bytes(x)),
        ExprKind::Call { callee, .. } => {
            matches!(&callee.kind, ExprKind::Name(n) if n.name == "Bytes")
        }
        _ => false,
    }
}
