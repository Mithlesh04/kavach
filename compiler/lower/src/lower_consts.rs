// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Module constants in native code (spec 1.13): each becomes a function
//! that works its value out, made when first read. A read calls it, and
//! the program's start calls those something reads, in the order they are
//! written, so a panic in one comes before `main`; one nothing reads is
//! left out. A constant needs no capability and
//! can't fail, so each call gives the same value. One whose value is
//! data made at run time (a table built by a call) is kept once per
//! thread (`runtime/native/src/rt_consts.rs`): its function gives the
//! thread's kept value, made and kept at the first read. The others are
//! made again at each read, which LLVM folds into the code that reads
//! them.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, Block, ExprKind as K, FuncId, RtOp, Shape, Stmt, Type};
use kavach_resolver::DefId;
use std::collections::HashMap;

/// The module constants' values, and the functions made for them.
#[derive(Default)]
pub(crate) struct Consts<'a> {
    values: HashMap<DefId, &'a ast::Expr>,
    /// Those with their type written, with the pattern it is beside.
    written: HashMap<DefId, (&'a ast::TypeExpr, &'a ast::Pattern)>,
    made: HashMap<DefId, FuncId>,
    /// The local constants set to a list literal, with how many items it
    /// has (spec 1.12).
    lists: HashMap<DefId, usize>,
    /// How many are kept once per thread: the next one's number.
    kept: u32,
    /// The fields of each constant that is a record of numbers written
    /// out, which a field read takes as they are.
    fields: HashMap<DefId, Vec<ir::Expr>>,
}

impl<'a> Lowerer<'a> {
    /// Notes top-level statement `s` when it is a module constant: then it
    /// isn't a statement of `main`.
    pub(crate) fn note_const(&mut self, s: &'a ast::Stmt) -> bool {
        let (
            Some(id),
            ast::StmtKind::Let {
                value, ty, pattern, ..
            },
        ) = (kavach_resolver::module_const(s), &s.kind)
        else {
            return false;
        };
        let Some(&def) = self.decl.get(&id.span.start) else {
            return false;
        };
        if !self.c.resolution.module_consts.contains(&def) {
            return false;
        }
        self.consts.values.insert(def, value);
        if let Some(ty) = ty {
            self.consts.written.insert(def, (ty, pattern));
        }
        true
    }

    /// Notes local `const` pattern `p` when it is a name set to a list
    /// literal, whose items a pattern can then count on (spec 1.12).
    pub(crate) fn note_const_list(&mut self, p: &ast::Pattern, value: &ast::Expr, mutable: bool) {
        if let (false, ast::PatternKind::Binding(id), ast::ExprKind::List(xs)) =
            (mutable, &p.kind, &value.kind)
            && let Some(&def) = self.decl.get(&id.span.start)
        {
            self.consts.lists.insert(def, xs.len());
        }
    }

    /// How many items `value`, taken apart by a pattern, surely has: a
    /// list literal's, or a `const` set to one (spec 1.12); else 0.
    pub(crate) fn known_items(&self, value: &ast::Expr) -> usize {
        let def = match &value.kind {
            ast::ExprKind::List(xs) => return xs.len(),
            ast::ExprKind::Name(id) => self.c.resolution.uses.get(&id.span.start),
            _ => None,
        };
        let Some(def) = def else { return 0 };
        match self.consts.values.get(def).map(|v| &v.kind) {
            Some(ast::ExprKind::List(xs)) => xs.len(),
            _ => self.consts.lists.get(def).copied().unwrap_or(0),
        }
    }

    /// The name `id` of type `ty`: a local, or a module constant's value.
    pub(crate) fn local_or_const(
        &mut self,
        id: &'a ast::Ident,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let def = self.c.resolution.uses.get(&id.span.start).copied();
        if let Some(d) = def.filter(|d| self.consts.values.contains_key(d))
            && !self.local_ids.contains_key(&d)
        {
            let f = self.const_fn(d, id.span)?;
            return Ok(ir::Expr {
                kind: K::Call(f, Vec::new()),
                ty,
                line,
            });
        }
        // A name `is` narrowed (spec 2.15): its own value, read as `ty`.
        let local = self.local(id)?;
        let own = self.locals[local as usize];
        if own != ty && self.narrowable(own) {
            let value = self.local_expr(local, line);
            return self.read_narrowed(value, ty);
        }
        Ok(ir::Expr {
            kind: K::Local(local),
            ty,
            line,
        })
    }

    /// `base.field` when `base` names a module constant that is a record of
    /// numbers written out (`const dark = Colour(r: 0.1, g: 0.1, b: 0.12)`):
    /// the field's own number, as if written there, with no read of the
    /// constant, which costs two runtime calls when it is kept (spec 1.13).
    pub(crate) fn const_field(
        &mut self,
        base: &'a ast::Expr,
        field: &ast::Ident,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let ast::ExprKind::Name(id) = &base.kind else {
            return Ok(None);
        };
        let def = self.c.resolution.uses.get(&id.span.start).copied();
        let Some(def) =
            def.filter(|d| self.consts.values.contains_key(d) && !self.local_ids.contains_key(d))
        else {
            return Ok(None);
        };
        self.const_fn(def, id.span)?;
        let Some(fields) = self.consts.fields.get(&def).cloned() else {
            return Ok(None);
        };
        let record = self.ty_of(self.consts.values[&def])?;
        if !matches!(self.shapes.shape(record), Some(Shape::Record { .. })) {
            return Ok(None);
        }
        let (index, _) = self.field_index(record, &field.name, field.span)?;
        let mut value = fields[index as usize].clone();
        value.line = line;
        self.coerce(value, ty).map(Some)
    }

    /// The type of constant `def`: the one written, as `Int?` in `const
    /// most: Int? = 42`, else its value's.
    fn const_type(&mut self, def: DefId) -> Lowered<Type> {
        match self.consts.written.get(&def).copied() {
            Some((ty, pattern)) => self.declared_type(ty, pattern),
            None => self.ty_of(self.consts.values[&def]),
        }
    }

    /// The function that works out constant `def`, made now if not yet.
    fn const_fn(&mut self, def: DefId, span: ast::Span) -> Lowered<FuncId> {
        if let Some(&f) = self.consts.made.get(&def) {
            return Ok(f);
        }
        let value = self.consts.values[&def];
        let ty = self.const_type(def)?;
        let line = self.line(span);
        let saved = self.save_function(ty);
        let lowered = self.expr(value).and_then(|v| self.coerce(v, ty));
        let locals = self.locals.clone();
        self.restore_function(saved);
        let lowered = lowered?;
        if let Some(fields) = numbers_written_out(&lowered) {
            self.consts.fields.insert(def, fields.to_vec());
        }
        let lowered = match self.kept(&lowered) {
            true => self.kept_value(lowered),
            false => lowered,
        };
        let name = self.c.resolution.defs[def].name.clone();
        let f = self.add_function(ir::Function {
            name: format!("const {name}"),
            params: Vec::new(),
            ret: ty,
            locals,
            body: Block {
                stmts: Vec::new(),
                value: Some(Box::new(lowered)),
            },
            line,
            fails: false,
            external: None,
            variadic: false,
        });
        self.consts.made.insert(def, f);
        Ok(f)
    }

    /// Whether constant value `e` is kept once per thread (spec 1.13):
    /// data made at run time, which each read would make again. Not text
    /// or a number written out, nor another constant's value, nor a value
    /// that holds anything but plain data: a `Shared`, a task, a channel,
    /// a function or a `Drop` value is made at each read, as before.
    fn kept(&self, e: &ir::Expr) -> bool {
        let other = matches!(e.kind, K::Call(f, _) if self.consts.made.values().any(|m| *m == f));
        let literal = matches!(e.kind, K::Str(_) | K::Decimal(_) | K::None);
        e.ty.is_ref() && !other && !literal && self.plain_data(e.ty, &mut Vec::new())
    }

    /// Whether values of type `t` are plain data, which never changes.
    /// `seen` holds the types looked at already: a type that holds
    /// itself is plain if the rest of it is.
    fn plain_data(&self, t: Type, seen: &mut Vec<u32>) -> bool {
        let Type::Ref(id) = t else {
            return true;
        };
        if seen.contains(&id) {
            return true;
        }
        seen.push(id);
        if (self.shapes.def_of(t)).is_some_and(|d| self.c.drop_types.contains(&d)) {
            return false;
        }
        match &self.shapes.list[id as usize] {
            Shape::Str | Shape::Bytes | Shape::Decimal | Shape::BigInt | Shape::Regex => true,
            Shape::List(x) | Shape::Set(x) | Shape::Optional(x) => self.plain_data(*x, seen),
            Shape::Map(k, v) => self.plain_data(*k, seen) && self.plain_data(*v, seen),
            Shape::Tuple(xs) => xs.iter().all(|x| self.plain_data(*x, seen)),
            Shape::Record { fields, drop, .. } => {
                !drop && fields.iter().all(|f| self.plain_data(f.ty, seen))
            }
            Shape::Union { variants, .. } => {
                (variants.iter()).all(|v| v.fields.iter().all(|f| self.plain_data(f.ty, seen)))
            }
            _ => false,
        }
    }

    /// `value` kept once per thread, as the next kept constant: the
    /// thread's kept value, or `value`, made and kept at its first read.
    fn kept_value(&mut self, value: ir::Expr) -> ir::Expr {
        let (ty, line) = (value.ty, value.line);
        let slot = self.consts.kept;
        self.consts.kept += 1;
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let n = || at(K::Int(i128::from(slot)), Type::I64);
        let then = |e: ir::Expr| Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        };
        let has = at(K::Rt(RtOp::ConstHas, vec![n()]), Type::Bool);
        let get = then(at(K::Rt(RtOp::ConstGet, vec![n()]), ty));
        let keep = then(at(K::Rt(RtOp::ConstKeep, vec![n(), value]), ty));
        at(K::If(Box::new(has), get, keep), ty)
    }

    /// Calls of every module constant's function that something reads, in
    /// the order they are written, for the program's start.
    pub(crate) fn const_starts(&mut self) -> Lowered<Vec<Stmt>> {
        // Only the constants something reads: one nothing reads is left
        // out, with no work at start (spec 1.13).
        let read: std::collections::HashSet<DefId> =
            self.c.resolution.uses.values().copied().collect();
        let mut defs: Vec<DefId> = (self.consts.values.keys().copied())
            .filter(|d| read.contains(d))
            .collect();
        defs.sort_by_key(|d| self.c.resolution.defs[*d].span.map(|s| s.start));
        let mut out = Vec::new();
        for d in defs {
            let span = self.c.resolution.defs[d]
                .span
                .unwrap_or(ast::Span { start: 0, end: 0 });
            let f = self.const_fn(d, span)?;
            let ty = self.const_type(d)?;
            let line = self.line(span);
            out.push(Stmt::Expr(ir::Expr {
                kind: K::Call(f, Vec::new()),
                ty,
                line,
            }));
        }
        Ok(out)
    }
}

/// The fields of `e` when it is a record of numbers, booleans and
/// characters written out (`Colour(r: 0.1, g: 0.1, b: 0.12)`).
fn numbers_written_out(e: &ir::Expr) -> Option<&[ir::Expr]> {
    fn number(e: &ir::Expr) -> bool {
        match &e.kind {
            K::Int(_) | K::Float(_) | K::Bool(_) | K::Char(_) => true,
            K::Unary(_, x) | K::Convert(x, _) => number(x),
            _ => false,
        }
    }
    match &e.kind {
        K::Record { variant: 0, fields } if fields.iter().all(|f| !f.ty.is_ref() && number(f)) => {
            Some(fields)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use kavach_kir::ir::{ExprKind, RtOp};

    /// Data made at run time is kept once per thread (spec 1.13); a
    /// number or text written out is made at each read, which LLVM
    /// folds, and a `Shared` isn't plain data. Only `table` is kept: every
    /// keep, wherever inlining put it, is of constant number 0.
    #[test]
    fn only_data_made_at_run_time_is_kept() {
        let src = "fn build() -> [Int] {
    [1, 2, 3].map(x => x * 2)
}

const table = build()
const count = 3
const name = \"x\"
const hits = Shared(0)

fn main() {
    print(`{table[2]} {count} {name} {hits.get()}`)
}
";
        let c = kavach_driver::compile(src, "t.kav", Default::default());
        let program = crate::lower(&c).expect("lowers");
        let mut slots = Vec::new();
        for f in &program.functions {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                if let ExprKind::Rt(RtOp::ConstKeep, args) = &e.kind
                    && let ExprKind::Int(n) = args[0].kind
                {
                    slots.push(n);
                }
                false
            });
        }
        assert!(!slots.is_empty(), "`table` is kept");
        assert!(slots.iter().all(|n| *n == 0), "{slots:?}");
    }

    /// A field of a constant that is a record of numbers written out is
    /// read as its number: no code reads the constant's value for it, so
    /// a loop that reads its fields keeps them in registers.
    #[test]
    fn a_field_of_a_record_of_numbers_written_out_is_its_number() {
        let src = "type Colour {
    r: Float32
    g: Float32
    b: Float32
}

const dark = Colour(r: 0.1, g: 0.1, b: 0.12)

fn main() {
    let sum: Float32 = 0.0
    for _ in 0..3 {
        sum += dark.r + dark.b
    }
    print(`{sum} {dark.g}`)
}
";
        let c = kavach_driver::compile(src, "t.kav", Default::default());
        let program = crate::lower(&c).expect("lowers");
        // A read of `dark` is a call of its function, or that function
        // inlined: a field of a call, or one more test of whether this
        // thread keeps it. Only the read at the program's start is left.
        let (mut field_of_call, mut tests) = (false, 0);
        for f in &program.functions {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                match &e.kind {
                    ExprKind::GetField(base, _) => {
                        field_of_call |=
                            matches!(&base.kind, ExprKind::Call(_, args) if args.is_empty())
                    }
                    ExprKind::Rt(RtOp::ConstHas, _) => tests += 1,
                    _ => {}
                }
                false
            });
        }
        assert!(!field_of_call, "a field is read from `dark`'s value");
        assert!(tests <= 1, "`dark` is read {tests} times");
    }
}
