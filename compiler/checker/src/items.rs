// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Declarations, function bodies, blocks and statements.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

const BOOL: Ty = Ty::Prim(Prim::Bool);

impl Checker<'_> {
    pub(crate) fn check_file(&mut self, file: &File) {
        self.check_module_consts(file);
        let mut top_level = Vec::new();
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(f) => self.function(f, None),
                ItemKind::Literal(l) => self.check_literal(l),
                ItemKind::Type(t) => self.type_decl(t),
                ItemKind::Extend(e) => {
                    let target = self.lower(&e.target, None);
                    self.extending = match &target {
                        Ty::Adt(def, _) => Some(*def),
                        _ => None,
                    };
                    for m in &e.methods {
                        if let ItemKind::Fn(f) = &m.kind {
                            self.function(f, Some(target.clone()));
                        }
                    }
                    self.extending = None;
                }
                ItemKind::Agent(a) => {
                    self.check_agent_rules(&a.members);
                    for member in &a.members {
                        if let AgentMember::On(f) = member {
                            self.function(f, None);
                        }
                    }
                }
                ItemKind::Test(t) => {
                    // What it may use (spec 11.8): `uses` and `with`.
                    // Each by its key: `pay.Payments` when `shop` has one too.
                    let path = |p: &Path| self.res.cap_path_key(&p.segments);
                    let mut allowed: std::collections::BTreeSet<String> =
                        t.uses.iter().map(path).collect();
                    allowed.extend(t.with.iter().map(|(c, _)| self.res.with_key(c)));
                    let gives = (t.with.iter())
                        .filter(|(_, v)| !crate::test_fakes::is_fake_word(v))
                        .map(|(c, _)| self.res.with_key(c))
                        .collect();
                    self.test_needs.push(crate::capabilities::TestNeeds {
                        allowed,
                        needs: Vec::new(),
                        gives,
                    });
                    self.current_test = Some(self.test_needs.len() - 1);
                    self.with_ctx("a test block", Ty::Unit, Some(error_ty()), None, |c| {
                        c.check_test_fakes(&t.with);
                        c.block_stmt(&t.body, None)
                    });
                    self.current_test = None;
                }
                ItemKind::Stmt(s) if self.module_const_def(s).is_none() => {
                    top_level.push(s.clone())
                }
                ItemKind::Stmt(_) => {}
                // A capability that is its own implementation (spec 8.2).
                ItemKind::Capability(c) if c.has_bodies() => {
                    for m in &c.methods {
                        if let ItemKind::Fn(f) = &m.kind {
                            self.function(f, None);
                        }
                    }
                }
                ItemKind::Interface(_) | ItemKind::Capability(_) | ItemKind::Use(_) => {}
            }
        }
        // Top-level statements are the body of `main` (spec 1.3); like
        // `fn main() ! Error`, they may pass errors on with `try`.
        self.with_ctx("main", Ty::Unit, Some(error_ty()), None, |c| {
            for s in &top_level {
                c.stmt(s);
            }
        });
    }

    fn type_decl(&mut self, t: &TypeDecl) {
        let Some(&def) = self.decl.get(&t.name.span.start) else {
            return;
        };
        let generics = self
            .types
            .get(&def)
            .map(|i| i.generics.clone())
            .unwrap_or_default();
        let self_ty = Ty::Adt(def, generics.iter().map(|g| Ty::Param(*g)).collect());
        let shape = self.types.get(&def).map(|i| i.shape.clone());
        if let (TypeBody::Union(variants), Some(Shape::Union(infos))) = (&t.body, &shape) {
            for (v, info) in variants.iter().zip(infos) {
                self.field_defaults(info.def, &v.fields, &info.fields);
            }
        }
        let TypeBody::Record(r) = &t.body else { return };
        if let Some(Shape::Record(fields)) = &shape {
            self.field_defaults(def, &r.fields, fields);
        }
        self.invariants(def, &r.invariants);
        for m in &r.methods {
            if let ItemKind::Fn(f) = &m.kind {
                self.function(f, Some(self_ty.clone()));
            }
        }
    }

    pub(crate) fn function(&mut self, f: &FnDecl, self_ty: Option<Ty>) {
        let outer = self.current_fn;
        self.current_fn = self.decl.get(&f.name.span.start).copied();
        let outer_loops = std::mem::take(&mut self.loops);
        // A method's `where` bounds hold in its body (spec 2.9).
        let wheres = self.apply_wheres(f, self_ty.as_ref());
        self.function_body(f, self_ty);
        self.undo_wheres(wheres);
        self.current_fn = outer;
        self.loops = outer_loops;
    }

    fn function_body(&mut self, f: &FnDecl, self_ty: Option<Ty>) {
        let sig = self.sig_of(f, self_ty.as_ref());
        let params = f.params.iter().filter(|p| p.name.name != "self");
        for (p, info) in params.zip(&sig.params) {
            self.param_default(p, &info.ty, &f.name.name);
            if let Some(&def) = self.decl.get(&p.name.span.start) {
                let ty = self.kernel_param(p, f, &info.ty);
                self.locals.insert(def, ty);
                if p.is_secret {
                    self.secret_defs.insert(def);
                }
                if info.inout && !p.is_secret {
                    self.secret_flow.inout.insert(def);
                }
                if let Some(of) = self.current_fn {
                    self.secret_flow.params.push((of, def));
                }
            }
        }
        let name = f.name.name.clone();
        let self_ty = self_ty.filter(|_| sig.has_self);
        self.with_ctx(&name, sig.ret.clone(), sig.errors.clone(), self_ty, |c| {
            if let Some(ctx) = c.ctx.as_mut() {
                ctx.ret_secret = f.ret_secret;
                ctx.self_inout = f.self_inout();
            }
            c.in_contract = true;
            for e in f.requires.iter().chain(&f.ensures) {
                c.check_expect(e, &BOOL);
            }
            c.in_example = true;
            for x in &f.examples {
                c.example(x);
            }
            c.in_example = false;
            c.in_contract = false;
            let Some(body) = &f.body else { return };
            if f.ret.is_none() {
                return c.block_stmt(body, Some(&name));
            }
            let before = c.errors.len();
            let actual = c.block_value(body, Some(&sig.ret));
            if !f.ret_secret
                && let Some(StmtKind::Expr(last)) = body.stmts.last().map(|s| &s.kind)
            {
                c.check_secret_return(last, &name);
            }
            if matches!(c.inf.shallow(&actual), Ty::Unit)
                && !matches!(sig.ret, Ty::Unit | Ty::Error)
            {
                // One mistake, one message: this one replaces the last
                // line's own "this returns nothing".
                let last = match body.stmts.last().map(|s| &s.kind) {
                    Some(StmtKind::Expr(e)) => Some(e.span),
                    _ => None,
                };
                let found = c.errors.split_off(before);
                // `{ {} }` for a dict: that message says to write `{:}`.
                if (found.iter()).any(|e| e.code == Code::NotKavach && Some(e.span) == last) {
                    return c.errors.extend(found);
                }
                c.errors.extend(found.into_iter().filter(|e| {
                    Some(e.span) != last || !e.message.ends_with("but this returns nothing")
                }));
                let want = c.show(&sig.ret);
                c.error(
                    f.name.span,
                    Code::TypeMismatch,
                    format!("`{name}` must return `{want}`, but its last line has no value"),
                );
            }
        });
    }

    fn example(&mut self, x: &Example) {
        let Some(fails) = &x.fails else {
            self.check_expect(&x.expr, &BOOL);
            return;
        };
        match self.infer(&x.expr, None) {
            Ty::Result(_, err) => {
                self.check_expect(fails, &err);
            }
            Ty::Error => {}
            _ => self.error(
                x.expr.span,
                Code::CanFail,
                "`fails` needs a call that can fail",
            ),
        }
    }

    /// A block whose last expression is its value.
    pub(crate) fn block_value(&mut self, b: &Block, expected: Option<&Ty>) -> Ty {
        let Some((last, init)) = b.stmts.split_last() else {
            return Ty::Unit;
        };
        for s in init {
            self.stmt(s);
        }
        match (&last.kind, expected) {
            (StmtKind::Expr(e), Some(t)) => self.check_expect(e, t),
            (StmtKind::Expr(e), None) => self.value(e, None),
            _ => {
                self.stmt(last);
                crate::branch_values::end_of(last)
            }
        }
    }

    /// A block whose value is not used. In a function without `->`
    /// (`no_arrow` names it), a value on the last line is an error (spec 3.1).
    pub(crate) fn block_stmt(&mut self, b: &Block, no_arrow: Option<&str>) {
        for (i, s) in b.stmts.iter().enumerate() {
            if let (Some(name), StmtKind::Expr(e), true) =
                (no_arrow, &s.kind, i + 1 == b.stmts.len())
                && !is_statement_like(e)
            {
                let t = self.value(e, None);
                if !self.is_nothing(&t) && !self.droppable(e) {
                    let ty = self.show(&t);
                    let (code, message) = match (&e.kind, name) {
                        (ExprKind::Call { .. }, "main") => {
                            (Code::Unused, self.unused_result(e, &t))
                        }
                        (ExprKind::Call { .. }, _) => (
                            Code::Unused,
                            format!(
                                "the result of {} is unused: use it, write `const _ = …`, or add `-> {ty}` if `{name}` should return it",
                                self.describe(e)
                            ),
                        ),
                        _ => (
                            Code::NoValue,
                            format!(
                                "`{name}` has no `->`, so it returns nothing, but its last line is a value: write `-> {ty}`"
                            ),
                        ),
                    };
                    self.last_value_error(e, code, message);
                }
                continue;
            }
            self.stmt(s);
        }
    }

    pub(crate) fn statement(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::Let {
                pattern,
                ty,
                value,
                mutable,
            } => {
                self.note_const(pattern, value, *mutable);
                self.note_exact_name(pattern, value, *mutable);
                if ty.is_none() && self.defer_lambda(pattern, value) {
                    return;
                }
                let at = self.written_bounds.len();
                let declared = ty.as_ref().map(|t| self.lower(t, None));
                // A bound the written type breaks is one message, at the
                // type, not again where the value is made (2.9).
                for w in &mut self.written_bounds[at..] {
                    w.3 = Some(value.span);
                }
                self.name_literal(pattern, declared.is_some(), value, *mutable);
                let actual = match &declared {
                    Some(t) => self.check_expect(value, t),
                    None => self.value(value, None),
                };
                self.note_number(pattern, value, &actual, *mutable);
                let actual = self.kept_value(value, actual, declared.as_ref());
                let ty =
                    declared.unwrap_or_else(|| self.let_type((pattern, value), actual, *mutable));
                self.warn_unnamed_drop(pattern, &ty);
                self.with_frozen_parts(self.deep_frozen(&ty), |c| {
                    c.destructure(pattern, &ty, value);
                });
                self.flow_pattern(pattern, value);
            }
            StmtKind::Assign { target, op, value } => {
                if matches!(target.kind, ExprKind::Tuple(_)) {
                    self.places_twice(target);
                    self.assign_tuple(target, value);
                    return self.flow_assign(target, value);
                }
                let t = self.value(target, None);
                self.check_frozen_assign(target, *op);
                if self.own_index_set(target, *op, crate::user_index::Given::Expr(value)) {
                    return;
                }
                // `c += a` on a program's own type: `c = c.add(a)` (2.16),
                // on a dict's entry too, whose value is what it adds to.
                let entry = match target.kind {
                    ExprKind::Index { .. } => self.map_slot(target),
                    _ => None,
                };
                let entry = entry.unwrap_or_else(|| t.clone());
                let user = op
                    .binary()
                    .is_some_and(|bin| self.user_assign(bin, target, value, &entry));
                if let Some(bin) = op.binary().filter(|_| user) {
                    self.tensor_assigned(bin, target, value, &entry);
                }
                self.check_shape_kept(target);
                let applies =
                    user || (op.binary()).is_none_or(|bin| self.check_compound(bin, target, &t));
                self.check_unsafe_index_target(target);
                self.check_slice_target(target, *op);
                self.check_round_assign(target, *op, value);
                self.check_invariant_in_loop(target);
                self.check_read_only_target(target, "assigned");
                self.check_bytes_unchanged(target);
                self.check_captured_change(target);
                if !applies {
                    // One message for the line (13.6).
                    self.value(value, None);
                } else if !user {
                    // `m[k] = v` stores a value, not the optional a read
                    // of `m[k]` gives (spec 2.2).
                    let slot = self.map_slot(target).unwrap_or(t);
                    let slot = self.assigned_slot(*op, slot);
                    self.check_assigned(target, value, &slot, *op);
                }
                self.check_arena_store(target, value);
                self.flow_assign(target, value);
            }
            StmtKind::For {
                label,
                place,
                pattern,
                iter,
                body,
            } => {
                // `for i in 0..infinity` (spec 4.4): where it may count.
                self.endless_head = crate::endless::head(iter).filter(|_| place.is_none());
                let t = self.named_value(iter);
                let item = self.item_type(&t, iter);
                let deep = self.deep_frozen(&t);
                self.with_frozen_parts(deep, |c| c.bind_sure(pattern, &item));
                self.flow_pattern(pattern, iter);
                match place {
                    Some(p) => {
                        self.in_round(p, (pattern, iter), body, |c| c.loop_body(label, body))
                    }
                    None => self.in_row(pattern, iter, |c| c.loop_body(label, body)),
                }
            }
            StmtKind::While { label, cond, body } => {
                self.condition(cond);
                self.loop_body(label, body);
            }
            StmtKind::Assert(e) => {
                self.check_expect(e, &BOOL);
                self.flow_assert(e);
            }
            StmtKind::Expr(e) => self.expr_stmt(e),
        }
    }

    /// A loop's body, inside the loop labeled `label` (spec 4.6).
    fn loop_body(&mut self, label: &Option<Ident>, body: &Block) {
        if let Some(l) = label
            && self.loops.iter().flatten().any(|n| *n == l.name)
        {
            self.error(
                    l.span,
                    Code::Duplicate, format!("a loop inside the loop `{0}` can't be named `{0}` too: give it a name of its own", l.name),
                );
        }
        self.loops.push(label.as_ref().map(|l| l.name.clone()));
        self.block_stmt(body, None);
        self.loops.pop();
    }

    /// `counter.update(n => n + 1)` and `xs.remove(0)`: what they give
    /// may be left unused (spec 3.7).
    fn droppable(&self, e: &Expr) -> bool {
        self.updates.contains(&(e.span.start, e.span.end)) || self.taken_out(e)
    }

    /// An expression on its own line: its value must not be thrown away (spec 3.7).
    pub(crate) fn expr_stmt(&mut self, e: &Expr) {
        // `x?.m()` on its own line: the parser's `none` for when `x` is
        // `none` (one character wide, at the `?`), not one written. As a
        // statement it is `()`, the type lowering reads.
        if matches!(e.kind, ExprKind::None) && e.span.end == e.span.start + 1 {
            self.expr_types.push((e.span, Ty::Unit));
            return;
        }
        if is_statement_like(e) {
            self.statement_like(e);
            return;
        }
        let t = self.value(e, None);
        // A `spawn` on its own line: nobody waits for its task, on
        // purpose (spec 9.1); an error in it is still printed.
        let spawned = matches!(e.kind, ExprKind::Spawn(..));
        if !self.is_nothing(&t) && !self.droppable(e) && !spawned {
            let message = match &e.kind {
                ExprKind::Call { .. } => self.unused_result(e, &t),
                _ => "this value is unused".to_string(),
            };
            self.error(e.span, Code::Unused, message);
        }
    }

    /// The element type when looping over `t`.
    pub(crate) fn item_type(&mut self, t: &Ty, iter: &Expr) -> Ty {
        match self.decided(t, iter) {
            Ty::List(item) | Ty::Set(item) | Ty::Range(item) => *item,
            // Oldest first (spec 2.2).
            Ty::Builtin("Ring", args) => args.first().cloned().unwrap_or(Ty::Error),
            // `for tick in time.every_ms(…)` counts rounds (spec 14.4).
            Ty::Builtin("Ticker", _) => Ty::Prim(Prim::Int),
            // Values taken until the channel is closed and empty (spec 9.4).
            Ty::Builtin("Receiver", args) => args.first().cloned().unwrap_or(Ty::Error),
            // Read item by item (spec 2.22), as a file's lines are (14.3).
            Ty::Builtin("Stream", args) => args.first().cloned().unwrap_or(Ty::Error),
            Ty::Map(k, v) => Ty::Tuple(vec![*k, *v]),
            Ty::Error | Ty::Var(_) => Ty::Error,
            other => {
                let shown = self.show(&other);
                let help = self.unknown_help(&other, iter, "[Int]", "for n in $ { … }");
                self.error(
                    iter.span,
                    Code::TypeMismatch,
                    format!(
                        "can't loop over `{shown}`: `for` needs a list, set, dict or range{help}"
                    ),
                );
                Ty::Error
            }
        }
    }

    /// Conditions must be `Bool`; there is no truthiness (spec 4.1).
    pub(crate) fn condition(&mut self, cond: &Expr) {
        let t = self.value(cond, Some(&BOOL));
        if !self.fits(&t, &BOOL, crate::fits::Flow::Value(cond)) {
            let shown = self.show(&t);
            self.error(cond.span, Code::TypeMismatch, format!("conditions must be `Bool`, not `{shown}`: there is no truthiness, so compare explicitly (for example `!= 0`)"));
        }
    }
}

/// `if`, `match` and blocks used as statements: their branches are
/// statements too, so they have no value to lose.
pub(crate) fn is_statement_like(e: &Expr) -> bool {
    matches!(
        e.kind,
        ExprKind::If { .. }
            | ExprKind::IfLet { .. }
            | ExprKind::Match { .. }
            | ExprKind::Select(_)
            | ExprKind::Block(_)
            | ExprKind::Arena(_)
            | ExprKind::Unsafe(_)
            | ExprKind::Scoped { .. }
            | ExprKind::Provide { .. }
    )
}

pub(crate) fn error_ty() -> Ty {
    Ty::Builtin("Error", Vec::new())
}
