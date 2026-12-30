// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists by columns (spec 2.26), as in the Cranelift backend
//! (`cranelift/src/columns.rs`): field `k` of item `i` is word
//! `k × cap + i` of the buffer (`runtime/native/src/columns.rs`).
//!
//! A view of such an item is the address of its first field minus the
//! header size, as for rows (`records.rs`), but its fields are `cap × 8`
//! bytes apart, not 8: the *stride*, kept beside the view's name in
//! `col_views`, so `field` and `store_field` step by it. A `for`
//! variable's views get theirs from `col_locals` each time it is read.

use crate::func::FnEmit;
use kavach_kir::{Expr, ExprKind, Local, Type};
use kavach_runtime_native::heap::{CAP, FIELDS};

impl FnEmit<'_> {
    /// Whether list type `t` keeps its items by columns.
    pub(crate) fn columns(&self, t: Type) -> bool {
        kavach_kir::columns(self.shapes, t)
    }

    /// The bytes from one field of an item of `list` (by columns) to the
    /// next: its capacity times 8.
    pub(crate) fn stride(&mut self, list: &str) -> String {
        let cap = self.load_at(list, CAP);
        self.val(format!("shl i64 {cap}, 3"))
    }

    /// A view of item `index` of flat list `list` (of type `ty`), whose
    /// buffer is `ptr`: by rows or by columns.
    pub(crate) fn item_view(&mut self, list: &str, ptr: &str, index: &str, ty: Type) -> String {
        if !self.columns(ty) {
            let addr = self.flat_addr(ptr, index, self.flat_width(ty));
            return self.flat_view(&addr);
        }
        let stride = self.stride(list);
        self.col_view(ptr, index, &stride)
    }

    /// A view of item `index` of a list by columns with buffer `ptr`, its
    /// fields `stride` bytes apart.
    pub(crate) fn col_view(&mut self, ptr: &str, index: &str, stride: &str) -> String {
        let addr = self.flat_addr(ptr, index, 1);
        let view = self.flat_view(&addr);
        self.col_views.insert(view.clone(), stride.to_string());
        view
    }

    /// Where field `k` of `obj` is: its address and the offset from it.
    /// A view of an item by columns steps by its stride.
    pub(crate) fn field_at(&mut self, obj: &str, k: u32) -> (String, i32) {
        match self.col_views.get(obj).cloned() {
            Some(stride) if k > 0 => {
                let off = self.val(format!("mul i64 {stride}, {k}"));
                (self.val(format!("add i64 {obj}, {off}")), FIELDS)
            }
            _ if self.col_views.contains_key(obj) => (obj.to_string(), FIELDS),
            _ => (obj.to_string(), FIELDS + 8 * k as i32),
        }
    }

    /// A `for` variable over a list by columns: each read of it is a view
    /// whose fields are `stride` bytes apart (`load_local`).
    pub(crate) fn col_local(&mut self, var: Local, stride: Option<String>) {
        self.col_locals[var as usize] = stride;
    }

    /// `list[i] = item` on a list by columns, when `item` is the same item
    /// with one field changed (`list[i].x = v`, which `sroa` leaves as
    /// it is for such a list): that field and its new value. Only its
    /// column is written; the others keep what they hold.
    pub(crate) fn one_field<'e>(
        &self,
        l: Local,
        index: &Expr,
        item: &'e Expr,
    ) -> Option<(u32, &'e Expr)> {
        let ExprKind::SetField(base, k, v) = &item.kind else {
            return None;
        };
        let ExprKind::Index(list, at) = &base.kind else {
            return None;
        };
        let same_list = matches!(list.kind, ExprKind::Local(x) | ExprKind::Move(x) if x == l);
        let same_index = match (&index.kind, &at.kind) {
            (ExprKind::Local(a), ExprKind::Local(b)) => a == b,
            (ExprKind::Int(a), ExprKind::Int(b)) => a == b,
            _ => false,
        };
        (same_list && same_index && self.columns(list.ty)).then_some((*k, v.as_ref()))
    }

    /// `l = l.set(i, item)` where `item` is item `i` with field `k` set to
    /// `v` (`one_field`): the index is checked first, as reading the item
    /// did; then `v` goes into its column, in place when nobody else holds
    /// the list, otherwise into a copy the runtime makes.
    pub(crate) fn set_one_field(&mut self, l: Local, index: &Expr, k: u32, v: &Expr, ty: Type) {
        let line = index.line;
        let i = self.slot_of(index);
        let list = self.load_local(l).expect("a list");
        let len = self.load_at(&list, kavach_runtime_native::heap::LEN);
        self.check_index(&i, &len, line);
        let slot = self.slot_of(v);
        let list = self.load_local(l).expect("a list");
        let result = self.slot(Type::I64);
        let (fast, rare, done) = (self.label(), self.label(), self.label());
        let rc = self.load_at(&list, kavach_runtime_native::heap::RC);
        let alone = self.val(format!("icmp eq i64 {rc}, 1"));
        self.cond_br(&alone, &fast, &rare);
        self.start(&fast);
        let ptr = self.load_at(&list, kavach_runtime_native::heap::PTR);
        let view = self.item_view(&list, &ptr, &i, ty);
        let (at, off) = self.field_at(&view, k);
        self.store_item_at(&slot, &at, off);
        self.ins(format!("store i64 {list}, ptr {result}"));
        self.br(&done);
        self.start(&rare);
        // Shared: the item, boxed, with the field set, into a copy.
        let ptr = self.load_at(&list, kavach_runtime_native::heap::PTR);
        let view = self.item_view(&list, &ptr, &i, ty);
        let item = self.flat_box(&view, self.item_type(ty), self.flat_width(ty));
        self.store_item_at(&slot, &item, FIELDS + 8 * k as i32);
        // The runtime owns the list from here, also when it panics.
        let list = self.take_local(l);
        let changed = self.rt_op(kavach_kir::RtOp::ListSet, &list, &i, &item, ty, line);
        self.ins(format!("store i64 {changed}, ptr {result}"));
        self.br(&done);
        self.start(&done);
        let changed = self.val(format!("load i64, ptr {result}"));
        self.store_local(l, &changed);
    }
}
