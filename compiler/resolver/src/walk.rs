// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Statements, expressions and types inside bodies.

use crate::DefKind;
use crate::patterns::binding_names;
use crate::resolver::Resolver;
use kavach_ast::Code;
use kavach_ast::*;

impl Resolver {
    pub(crate) fn block(&mut self, block: &Block) {
        self.stmts(&block.stmts);
    }

    /// A list of statements in its own scope. Each `let` is visible only to
    /// the statements after it (spec 1.4).
    pub(crate) fn stmts(&mut self, stmts: &[Stmt]) {
        self.push();
        let mut later = Vec::new();
        for s in stmts {
            if let StmtKind::Let { pattern, .. } = &s.kind {
                binding_names(pattern, &mut later);
            }
        }
        self.push_later(later);
        for s in stmts {
            self.stmt(s);
        }
        self.pop_later();
        self.pop();
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Let {
                mutable,
                pattern,
                ty,
                value,
            } => {
                self.expr(value);
                if let Some(ty) = ty {
                    self.type_expr(ty);
                }
                if !self.type_as_variable(pattern) {
                    self.pattern(pattern, *mutable);
                }
            }
            StmtKind::Assign { target, op, value } => {
                if *op == AssignOp::Set && self.set_without_let(target, value) {
                    return;
                }
                self.expr(target);
                self.expr(value);
                self.check_assignable(target);
            }
            StmtKind::For {
                place,
                pattern,
                iter,
                body,
                ..
            } => {
                if let Some(n) = place.as_ref().and_then(|p| p.count.as_ref()) {
                    self.expr(n);
                }
                self.expr(iter);
                self.push();
                let first = self.res.defs.len();
                if !self.type_as_variable(pattern) {
                    self.pattern(pattern, false);
                }
                self.taken.extend(first..self.res.defs.len());
                self.block(body);
                self.pop();
            }
            StmtKind::While { cond, body, .. } => {
                self.expr(cond);
                self.block(body);
            }
            StmtKind::Assert(e) | StmtKind::Expr(e) => self.expr(e),
        }
    }

    pub(crate) fn expr(&mut self, e: &Expr) {
        self.floor_division(e);
        match &e.kind {
            ExprKind::Name(ident) => self.use_value(ident),
            ExprKind::Str(parts) => {
                self.plain_string_hint(e.span, parts);
                for part in parts {
                    if let StrPart::Expr(x) = part {
                        self.expr(x);
                    }
                }
            }
            ExprKind::Content(parts) => {
                for part in parts {
                    if let StrPart::Expr(x) = part {
                        self.expr(x);
                    }
                }
            }
            ExprKind::AnonRecord(fields) => {
                for (_, x) in fields {
                    self.expr(x);
                }
            }
            ExprKind::List(items)
            | ExprKind::ListOf(items)
            | ExprKind::Tuple(items)
            | ExprKind::Dims(items) => items.iter().for_each(|x| self.expr(x)),
            // As a `for` loop's (spec 2.2).
            ExprKind::ItemsFor {
                pattern,
                iter,
                body,
            } => {
                self.expr(iter);
                self.push();
                let first = self.res.defs.len();
                self.pattern(pattern, false);
                self.taken.extend(first..self.res.defs.len());
                self.block(body);
                self.pop();
            }
            ExprKind::Part { start, end, step } => {
                for x in [start, end, step].into_iter().flatten() {
                    self.expr(x);
                }
            }
            ExprKind::Map(entries) => {
                for (k, v) in entries {
                    self.expr(k);
                    self.expr(v);
                }
            }
            // `sql"…"` or `pg.sql"…"` (spec 10.15); a tagged template's
            // `{…}` are its parameters.
            ExprKind::Tagged { tag, args } => {
                for a in args {
                    self.expr(&a.value);
                }
                self.tag(tag);
            }
            // `orders.total`: a name in another module (spec 10.2).
            ExprKind::Field { base, name, .. } if self.module_of(base).is_some() => {
                let m = self.module_of(base).unwrap_or(0);
                self.member(m, name);
                self.values.insert(name.span.start);
            }
            // `Console.WriteLine(x)`: another language's print (13.6).
            ExprKind::Field { base, name, .. } if self.other_print(base, name) => {}
            ExprKind::Field { base, name, .. } => {
                self.member_named(&name.name);
                self.expr(base);
                // `Shape.Circle`: the variant, for the tools.
                if let ExprKind::Name(of) | ExprKind::Field { name: of, .. } = &base.kind
                    && let Some(of) = self.res.uses.get(&of.span.start)
                    && let Some(variants) = self.union_variants.get(of)
                    && let Some(&variant) = variants.get(&name.name)
                {
                    self.res.variant_uses.insert(name.span.start, variant);
                }
            }
            // `x[#k]` calls the type's `len` (spec 2.16).
            ExprKind::FromEnd(x) => {
                self.member_named("#");
                self.expr(x);
            }
            ExprKind::Unary(_, x)
            | ExprKind::TupleField { base: x, .. }
            | ExprKind::DotLambda(x)
            | ExprKind::Fail(x)
            | ExprKind::Return(Some(x)) => self.expr(x),
            // A task keeps a copy of `self`, which it can't change.
            ExprKind::Spawn(_, x, d) => {
                let outer = std::mem::replace(&mut self.self_inout, false);
                self.expr(x);
                self.self_inout = outer;
                if let Some(d) = d {
                    self.expr(d);
                }
            }
            ExprKind::Binary(_, l, r) | ExprKind::Index { base: l, index: r } => {
                self.expr(l);
                self.expr(r);
            }
            ExprKind::Compare(first, links) => {
                self.expr(first);
                links.iter().for_each(|(_, x)| self.expr(x));
            }
            ExprKind::Is(x, t) => {
                self.expr(x);
                self.tested_type(t);
            }
            ExprKind::Call {
                callee,
                generics,
                args,
            } => {
                if !self.method_as_function(callee, args) {
                    self.callee(callee);
                }
                self.call_type_args(callee, generics, args);
                if !self.field_name_args(callee, args) {
                    args.iter().for_each(|a| self.expr(&a.value));
                }
            }
            ExprKind::With { base, fields } => {
                self.expr(base);
                fields.iter().for_each(|(_, v)| self.expr(v));
            }
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.expr(cond);
                self.block(then);
                if let Some(o) = otherwise {
                    self.expr(o);
                }
            }
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } => {
                self.expr(value);
                self.push();
                self.check_snake(name, "variables");
                self.define(name, DefKind::Local { mutable: false });
                self.block(then);
                self.pop();
                if let Some(o) = otherwise {
                    self.expr(o);
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                for arm in arms {
                    self.push();
                    let first = self.res.defs.len();
                    self.pattern(&arm.pattern, false);
                    self.taken.extend(first..self.res.defs.len());
                    if let Some(g) = &arm.guard {
                        self.expr(g);
                    }
                    self.expr(&arm.body);
                    self.pop();
                }
            }
            ExprKind::Select(arms) => self.select(arms),
            ExprKind::Unsafe(b) => {
                self.in_unsafe += 1;
                self.block(b);
                self.in_unsafe -= 1;
            }
            ExprKind::Block(b) | ExprKind::Arena(b) => self.block(b),
            ExprKind::Scoped { call, body } => {
                self.expr(call);
                self.block(body);
            }
            // `provide Theme = value { … }` (spec 3.12): `Theme` is a type.
            ExprKind::Provide { name, value, body } => {
                self.use_name(name);
                self.expr(value);
                self.block(body);
            }
            ExprKind::On { place, value } => {
                if let kavach_ast::ValuePlace::Cores(Some(n)) | kavach_ast::ValuePlace::Gpu(n) =
                    place
                {
                    self.expr(n);
                }
                self.expr(value);
            }
            ExprKind::Lambda { params, body } => {
                self.push();
                for p in params {
                    if let Some(ty) = &p.ty {
                        self.type_expr(ty);
                    }
                    self.check_snake(&p.name, "parameters");
                    self.define(&p.name, DefKind::Param);
                }
                // A lambda keeps a copy of `self`, which it can't change.
                let outer = std::mem::replace(&mut self.self_inout, false);
                self.expr(body);
                self.self_inout = outer;
                self.pop();
            }
            ExprKind::Try { expr, context } => {
                self.expr(expr);
                if let Some(c) = context {
                    self.expr(c);
                }
            }
            ExprKind::Catch {
                expr,
                binding,
                handler,
            } => {
                self.expr(expr);
                self.push();
                if let Some(b) = binding {
                    self.define(b, DefKind::Local { mutable: false });
                }
                self.expr(handler);
                self.pop();
            }
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::None
            | ExprKind::Infinity
            | ExprKind::SelfValue
            | ExprKind::It
            | ExprKind::Return(None)
            | ExprKind::Break(_)
            | ExprKind::Continue(_)
            | ExprKind::NoItem
            | ExprKind::Error => {}
        }
    }

    /// The tag of `sql"…"` or `pg.sql"…"` (spec 10.15).
    fn tag(&mut self, tag: &Path) {
        match tag.segments.as_slice() {
            // Python's `f"hi {name}"`: a template is written in backticks.
            [name] if name.name == "f" && self.lookup("f").is_none() => self.error(
                name.span,
                Code::NotKavach, "Kavach has no f-strings: a template that fills in `{…}` is written in backticks, `` `hi {name}` `` (spec 1.7)",
            ),
            [name] => self.use_name(name),
            [module, name] => {
                let base = Expr {
                    kind: ExprKind::Name(module.clone()),
                    span: module.span,
                };
                match self.module_of(&base) {
                    Some(m) => {
                        self.member(m, name);
                    }
                    None => self.use_name(module),
                }
            }
            _ => {}
        }
    }
}

impl Resolver {
    /// The module `e` names, if it is a name brought in by `use orders`.
    pub(crate) fn module_of(&mut self, e: &Expr) -> Option<usize> {
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = self.lookup(&id.name)?;
        let m = self.res.module_defs.get(&def).copied()?;
        self.res.uses.insert(id.span.start, def);
        Some(m)
    }
}
