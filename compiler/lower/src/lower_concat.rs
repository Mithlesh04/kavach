// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs + ys` and `xs += ys` on lists (spec 2.2), as pushes onto a list,
//! so each backend's kinds of list (flat, text, packed) need nothing new;
//! and `xs.pop()` (spec 14.2), as its last item and a shorter list;
//! `xs.enumerate()` (2.2), as pushes of each index and item; and a change
//! to a list or map in a field or an item, made in place.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// Whether `ty` is a list type.
    pub(crate) fn is_list_type(&self, ty: Type) -> bool {
        matches!(self.shapes.shape(ty), Some(Shape::List(_)))
    }

    /// `xs + ys`: a copy of `xs`, with each item of `ys` pushed onto it.
    /// The copy is made by the first push, only when `xs` is still held.
    /// A new list has no limit (spec 2.2); `xs += ys` (`grows`) keeps it.
    pub(crate) fn list_concat(
        &mut self,
        l: ir::Expr,
        r: ir::Expr,
        line: u32,
        grows: bool,
    ) -> Lowered<ir::Expr> {
        let ty = l.ty;
        let r = self.coerce(r, ty)?;
        let l = if grows {
            l
        } else {
            self.at(K::Rt(RtOp::ListNoLimit, vec![l]), ty, line)
        };
        let acc = self.new_local(ty);
        let mut stmts = vec![Stmt::Let(acc, l)];
        stmts.extend(self.push_all(acc, r, line));
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(acc, line))),
            }),
            ty,
            line,
        })
    }

    /// `xs += ys` with `xs` a variable: each item of `ys` pushed onto it,
    /// in place when nothing else holds it (spec 6.1).
    pub(crate) fn list_extend(
        &mut self,
        target: Local,
        r: ir::Expr,
        line: u32,
    ) -> Lowered<Vec<Stmt>> {
        let r = self.coerce(r, self.locals[target as usize])?;
        Ok(self.push_all(target, r, line))
    }

    /// `b.items += ys` and `rows[0] += ys`: the place's list held in a
    /// local, `ys` worked out, the place emptied, `ys` pushed onto the
    /// list, and the list put back, as `change_in_place` does for a push.
    /// As `xs + ys`, the place still held the list, so the first push
    /// copied all of it each time: 32,768 blocks of 34 took 9 s. `r` comes
    /// back when `target` is not such a place.
    pub(crate) fn extend_in_place(
        &mut self,
        target: &'a ast::Expr,
        r: ir::Expr,
        line: u32,
        out: &mut Vec<Stmt>,
    ) -> Lowered<Option<ir::Expr>> {
        if matches!(target.kind, ast::ExprKind::Name(_)) || !self.simple_path(target) {
            return Ok(Some(r));
        }
        let list = self.expr(target)?;
        let ty = list.ty;
        if !self.is_list_type(ty) {
            return Ok(Some(r));
        }
        let (held, given) = (self.new_local(ty), self.new_local(ty));
        let r = self.coerce(r, ty)?;
        out.extend([Stmt::Let(held, list), Stmt::Let(given, r)]);
        let empty = self.at(K::Int(0), ty, line);
        // No invariant sees the empty place: the list is put back below.
        self.emptying = true;
        let emptied = self.assign_path(target, empty);
        self.emptying = false;
        out.push(emptied?);
        let given = self.at(K::Move(given), ty, line);
        out.extend(self.push_all(held, given, line));
        let back = self.at(K::Move(held), ty, line);
        out.push(self.assign_path(target, back)?);
        Ok(None)
    }

    /// `xs.pop()`: the last item (`none` for an empty list), and `xs` cut
    /// to the items before it, in place when nothing else holds it. `None`
    /// when `base` is not a list.
    pub(crate) fn list_pop(
        &mut self,
        base: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let typed = self.c.expr_types.get(&(base.span.start, base.span.end));
        if !matches!(typed, Some(kavach_checker::Ty::List(_))) {
            return Ok(None);
        }
        // `rows[pick()].pop()`: the place's keys once (spec 3.10).
        let mut stmts = Vec::new();
        let held = self.hold_keys(base, &mut stmts)?;
        let popped = self.list_pop_held(base, ty, line, stmts);
        self.release(held);
        popped.map(Some)
    }

    /// `list_pop`, the keys of `base` held by `stmts`.
    fn list_pop_held(
        &mut self,
        base: &'a ast::Expr,
        ty: Type,
        line: u32,
        mut stmts: Vec<Stmt>,
    ) -> Lowered<ir::Expr> {
        let list = self.expr(base)?;
        let list_ty = list.ty;
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let (len, item) = (self.new_local(Type::I64), self.new_local(ty));
        let last = at(K::Rt(RtOp::ListLast, vec![self.expr(base)?]), ty);
        let one = at(K::Int(1), Type::I64);
        let keep = at(
            K::Binary(
                ir::BinOp::Sub,
                Box::new(self.local_expr(len, line)),
                Box::new(one),
            ),
            Type::I64,
        );
        let cut = at(
            K::Rt(RtOp::ListTruncate, vec![self.expr(base)?, keep]),
            list_ty,
        );
        stmts.extend([
            Stmt::Let(len, at(K::Rt(RtOp::ListLen, vec![list]), Type::I64)),
            Stmt::Let(item, last),
        ]);
        // `cells[c].pop()`: cut where it is, not a copy (spec 6.1).
        self.change_in_place(base, cut, &mut stmts)?;
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(item, line))),
            }),
            ty,
        ))
    }

    /// `b.items.push(x)`, `ls[0].push(x)`: `changed` is the op on what
    /// `base` holds. A field's or item's list is held by its place too, so
    /// changing it would copy it each time (Sakshi's S6: 40,000 pushes in 5
    /// s). Held in a local, with the place emptied while the op runs, it has
    /// one holder and changes in place (spec 6.1). Only for a path that can
    /// be written three times (`simple_path`).
    pub(crate) fn change_in_place(
        &mut self,
        base: &'a ast::Expr,
        changed: ir::Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        if !matches!(changed.kind, K::Rt(..)) {
            out.push(self.assign_path(base, changed)?);
            return Ok(());
        }
        let (ty, line) = (changed.ty, changed.line);
        let K::Rt(op, mut args) = changed.kind else {
            unreachable!("just checked");
        };
        if !op.changes_receiver()
            || matches!(base.kind, ast::ExprKind::Name(_))
            || !self.simple_path(base)
            || args.is_empty()
        {
            let changed = self.at(K::Rt(op, args), ty, line);
            out.push(self.assign_path(base, changed)?);
            return Ok(());
        }
        // The receiver, then the other operands, as they were worked out.
        let mut held = Vec::new();
        for a in args.drain(..) {
            let l = self.new_local(a.ty);
            out.push(Stmt::Let(l, a));
            held.push(l);
        }
        let empty = self.at(K::Int(0), self.locals[held[0] as usize], line);
        // No invariant sees the empty place: the list is put back below.
        self.emptying = true;
        let emptied = self.assign_path(base, empty);
        self.emptying = false;
        out.push(emptied?);
        let operands = held
            .iter()
            .map(|&l| self.at(K::Move(l), self.locals[l as usize], line))
            .collect();
        let changed = self.at(K::Rt(op, operands), ty, line);
        out.push(self.assign_path(base, changed)?);
        Ok(())
    }

    /// Whether `e` is a path that can be written three times: read,
    /// emptied and set. Its keys are plain (`is_plain`: names, numbers,
    /// arithmetic on them), or were worked out once into locals
    /// (`hold_keys`): `cells[i % 8]`, `cells[cell_of[i]]`.
    fn simple_path(&self, mut e: &ast::Expr) -> bool {
        loop {
            match &e.kind {
                ast::ExprKind::Name(_) => return true,
                ast::ExprKind::Field {
                    base,
                    optional: false,
                    ..
                } => e = base,
                ast::ExprKind::Index { base, index }
                    if index.is_plain()
                        || (self.held_parts).contains_key(&(index.span.start, index.span.end)) =>
                {
                    e = base
                }
                _ => return false,
            }
        }
    }

    /// Whether `item`, read from the place `base`, is an item of a list
    /// that keeps each item as an object (not flat), at a path that can
    /// be written again: `rows[r]`, with `Row` holding a list.
    pub(crate) fn item_object(&self, base: &ast::Expr, item: &ir::Expr) -> bool {
        let K::Index(list, _) = &item.kind else {
            return false;
        };
        self.is_list_type(list.ty)
            && kavach_kir::flat_width(&self.shapes.list, list.ty) == 0
            && matches!(self.shapes.shape(item.ty), Some(Shape::Record { .. }))
            && self.simple_path(base)
    }

    /// `rows[r].f = value` (field `index`), `item` being `rows[r]`
    /// (`item_object`). Read whole, the item was held by the list too, so
    /// setting its field copied it: twice a write for `rows[r].items[k] =
    /// v`, which empties and sets back `items` (`change_in_place`). The
    /// item is held in a local and its place emptied while the field
    /// changes, so it has one holder and changes in place (spec 6.1).
    /// `value` is worked out before the place is emptied: it may read it.
    pub(crate) fn set_item_field(
        &mut self,
        base: &'a ast::Expr,
        item: ir::Expr,
        index: u32,
        value: ir::Expr,
        field: &str,
    ) -> Lowered<Stmt> {
        let (ty, line) = (item.ty, item.line);
        let (held, given) = (self.new_local(ty), self.new_local(value.ty));
        let field_ty = value.ty;
        let mut stmts = vec![Stmt::Let(held, item), Stmt::Let(given, value)];
        // No invariant sees the empty place: the item is put back below.
        let was = std::mem::replace(&mut self.emptying, true);
        let emptied = self.assign_path(base, self.at(K::Int(0), ty, line));
        self.emptying = was;
        stmts.push(emptied?);
        let value = self.at(K::Move(given), field_ty, line);
        let held = Box::new(self.at(K::Move(held), ty, line));
        let changed = self.at(K::SetField(held, index, Box::new(value)), ty, line);
        let changed = self.mark_given(changed, index, line);
        let changed = self.with_invariants_on(changed, Some(field))?;
        stmts.push(self.assign_path(base, changed)?);
        Ok(Stmt::Expr(self.at(
            K::Block(Block { stmts, value: None }),
            Type::Unit,
            line,
        )))
    }

    /// `for item in r { acc = acc.push(item) }`.
    fn push_all(&mut self, acc: Local, r: ir::Expr, line: u32) -> Vec<Stmt> {
        let list_ty = self.locals[acc as usize];
        let item_ty = match self.shapes.shape(list_ty) {
            Some(Shape::List(t)) => *t,
            _ => unreachable!("a list"),
        };
        let src = self.new_local(r.ty);
        let (item, index) = (self.new_local(item_ty), self.new_local(Type::I64));
        let pushed = ir::Expr {
            kind: K::Rt(
                RtOp::ListPush,
                vec![self.local_expr(acc, line), self.local_expr(item, line)],
            ),
            ty: list_ty,
            line,
        };
        let set = ir::Expr {
            kind: K::Assign(acc, Box::new(pushed)),
            ty: Type::Unit,
            line,
        };
        vec![
            Stmt::Let(src, r),
            Stmt::ForEach {
                var: item,
                index,
                list: src,
                body: Block {
                    stmts: vec![Stmt::Expr(set)],
                    value: None,
                },
            },
        ]
    }

    /// `xs.enumerate()` (spec 2.2): a new list of `(index, item)` pairs,
    /// of list type `ty`, pushed while walking `list`.
    pub(crate) fn enumerated(&mut self, list: ir::Expr, ty: Type, line: u32) -> ir::Expr {
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let item_ty = match self.shapes.shape(list.ty) {
            Some(Shape::List(t)) => *t,
            _ => Type::I64,
        };
        let pair_ty = match self.shapes.shape(ty) {
            Some(Shape::List(t)) => *t,
            _ => self.tuple_type(vec![Type::I64, item_ty]),
        };
        let src = self.new_local(list.ty);
        let (item, index, acc) = (
            self.new_local(item_ty),
            self.new_local(Type::I64),
            self.new_local(ty),
        );
        let pair = at(
            K::Tuple(vec![
                self.local_expr(index, line),
                self.local_expr(item, line),
            ]),
            pair_ty,
        );
        let body = self.push_to(acc, pair);
        let stmts = vec![
            Stmt::Let(src, list),
            Stmt::Let(acc, at(K::List(Vec::new()), ty)),
            Stmt::ForEach {
                var: item,
                index,
                list: src,
                body,
            },
        ];
        at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(acc, line))),
            }),
            ty,
        )
    }
}

/// Whether `e` is a path whose indexes are names or numbers, which can
/// be written three times: read, emptied and set.
pub(crate) fn simple_path(mut e: &ast::Expr) -> bool {
    loop {
        match &e.kind {
            ast::ExprKind::Name(_) => return true,
            ast::ExprKind::Field {
                base,
                optional: false,
                ..
            } => e = base,
            ast::ExprKind::Index { base, index }
                if matches!(index.kind, ast::ExprKind::Name(_) | ast::ExprKind::Int(_)) =>
            {
                e = base
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use kavach_kir::RtOp;
    use kavach_kir::ir::{ExprKind, Type};

    /// Sakshi's S6: `b.items.push(x)` copied the list each time, as the
    /// field held it too; `b.items += ys` and `rows[0] += ys` copied it
    /// too (9 s for 32,768 blocks). The place is emptied (a null) while
    /// the list changes. Native code copied an item's list on every write
    /// when a key was worked out (`cells[i % 8][k] = v`, found by the
    /// arena benchmark: 36 µs a write into 4,096 items), and on `pop`.
    #[test]
    fn a_place_lets_go_of_its_list_while_it_grows() {
        let changes = [
            "b.items.push(1)",
            "b.items += [1, 2]",
            "rows[0] += [1, 2]",
            "rows[n % 1].push(1)",
            "rows[n % 1][0] = 2",
            "rows[pick()].push(1)",
            "rows[keys[0]][0] = 2",
            "rows[pick()] += [1, 2]",
            "const _ = rows[0].pop()",
        ];
        let kept = |change: &&str| {
            let src = format!(
                "type Box {{\n    items: [Int]\n}}\n\nfn pick() -> Int {{\n    0\n}}\n\nfn main() {{\n    let b = Box(items: [])\n    let rows: [[Int]] = [[3]]\n    let n = 0\n    const keys = [0]\n    {change}\n    print(`{{b.items}} {{rows}} {{n}} {{keys}}`)\n}}\n"
            );
            let c = kavach_driver::compile(&src, "t.kav", Default::default());
            let program = crate::lower(&c).expect("lowers");
            let main = &program.functions[program.entry as usize];
            kavach_kir::walk::any_in_block(&main.body, &mut |e| {
                let set = match &e.kind {
                    ExprKind::SetField(_, _, v) => Some(v.as_ref()),
                    ExprKind::Rt(RtOp::ListSet, args) => args.last(),
                    _ => None,
                };
                set.is_some_and(|v| {
                    matches!(v.kind, ExprKind::Int(0)) && matches!(v.ty, Type::Ref(_))
                })
            })
        };
        let copied: Vec<_> = changes.iter().filter(|c| !kept(c)).collect();
        assert!(copied.is_empty(), "the place keeps its list: {copied:?}");
    }

    /// `rows[r].items[k] = v` read the `Row` whole while its list held
    /// it too, so setting its field copied it, twice a write (about 400
    /// ns). The item leaves its list while its field changes: no field is
    /// set on an item still read from its list.
    #[test]
    fn an_item_leaves_its_list_while_its_field_changes() {
        for change in [
            "rows[r].items[0] = 2",
            "rows[r % 1].n = rows[r].n + 1",
            "rows[r].items.push(1)",
            "grid[0][r].n = 3",
        ] {
            let src = format!(
                "type Row {{\n    items: [Int]\n    n: Int\n}}\n\nfn main() {{\n    let rows = [Row(items: [1], n: 0)]\n    let grid = [rows]\n    let r = 0\n    {change}\n    print(`{{rows[0].items}} {{grid[0][0].n}} {{r}}`)\n}}\n"
            );
            let c = kavach_driver::compile(&src, "t.kav", Default::default());
            let program = crate::lower(&c).expect("lowers");
            let body = &program.functions[program.entry as usize].body;
            let sets = |read: bool| {
                kavach_kir::walk::any_in_block(body, &mut |e| match &e.kind {
                    ExprKind::SetField(base, ..) => {
                        read == matches!(base.kind, ExprKind::Index(..))
                    }
                    _ => false,
                })
            };
            assert!(sets(false), "{change}: sets a field");
            assert!(!sets(true), "{change}: copies the item");
        }
    }
}
