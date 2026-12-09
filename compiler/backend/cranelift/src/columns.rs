// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists by columns (spec 2.26): field `k` of item `i` is word
//! `k × cap + i` of the buffer (`runtime/native/src/columns.rs`).
//!
//! A view of such an item is the address of its first field minus the
//! header size, as for rows (`flat.rs`), but its fields are `cap × 8`
//! bytes apart, not 8: the *stride*, kept beside the view in
//! `col_views`, so field reads and stores step by it. A `for`
//! variable's views get theirs from `col_locals` each time it is read
//! (`places.rs`).

use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, Value};
use kavach_kir::{Local, Type};
use kavach_runtime_native::heap::{CAP, FIELDS};

impl FnGen<'_, '_> {
    /// Whether list type `t` keeps its items by columns.
    pub(crate) fn columns(&self, t: Type) -> bool {
        kavach_kir::columns(self.shapes, t)
    }

    /// The bytes from one field of an item of `list` (by columns) to the
    /// next: its capacity times 8.
    pub(crate) fn stride(&mut self, list: Value) -> Value {
        let cap = self.load(list, CAP);
        self.b.ins().ishl_imm(cap, 3)
    }

    /// A view of item `index` of flat list `list` (of type `ty`), whose
    /// buffer is `ptr`: by rows or by columns.
    pub(crate) fn item_view(&mut self, list: Value, ptr: Value, index: Value, ty: Type) -> Value {
        if !self.columns(ty) {
            let addr = self.flat_addr(ptr, index, self.flat_width(ty));
            return self.flat_view(addr);
        }
        let stride = self.stride(list);
        self.col_view(ptr, index, stride)
    }

    /// A view of item `index` of a list by columns with buffer `ptr`, its
    /// fields `stride` bytes apart.
    pub(crate) fn col_view(&mut self, ptr: Value, index: Value, stride: Value) -> Value {
        let addr = self.flat_addr(ptr, index, 1);
        let view = self.flat_view(addr);
        self.col_views.insert(view, stride);
        view
    }

    /// Where field `k` of `obj` is: an address and the offset from it. A
    /// view of an item by columns steps by its stride.
    pub(crate) fn field_at(&mut self, obj: Value, k: u32) -> (Value, i32) {
        match self.col_views.get(&obj).copied() {
            Some(stride) if k > 0 => {
                let off = self.b.ins().imul_imm(stride, i64::from(k));
                (self.b.ins().iadd(obj, off), FIELDS)
            }
            Some(_) => (obj, FIELDS),
            None => (obj, FIELDS + 8 * k as i32),
        }
    }

    /// `v`, a read of local `l`: a view with a stride when `l` is a `for`
    /// variable over a list by columns.
    pub(crate) fn read_of(&mut self, l: Local, v: Value) -> Value {
        if let Some(stride) = self.col_locals[l as usize] {
            self.col_views.insert(v, stride);
        }
        v
    }
}
