// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `local = value`: a change written back to the local it changes
//! (`items.push(x)`, `items[i] = v`, `p.x = v`) takes the local's
//! reference, so an unshared value changes in place. Split from
//! `expr.rs`.

use crate::func::FnEmit;
use kavach_kir::{Expr, ExprKind};

impl FnEmit<'_> {
    /// `local = value`. `local.push(x)` written back to the same local
    /// moves the local's reference into the push, so an unshared list
    /// grows in place instead of being copied.
    pub(crate) fn assign(&mut self, l: kavach_kir::Local, value: &Expr) {
        // The receiver is the local itself, read or moved (as in the
        // Cranelift backend's `is_local`).
        let is_l = |e: &Expr| {
            matches!(e.kind, ExprKind::Local(x) | ExprKind::Move(x) if x == l) && e.ty.is_ref()
        };
        if let ExprKind::Rt(kavach_kir::RtOp::ListSet, args) = &value.kind {
            // A store proven safe for the whole loop (`stmt.rs`): in
            // range, and the list unshared, so it goes straight in.
            let raw = self
                .raw_sets
                .iter()
                .find(|(list, var, _)| {
                    *list == l && matches!(args[1].kind, ExprKind::Local(x) if x == *var)
                })
                .map(|(_, _, ptr)| ptr.clone());
            if let Some(ptr) = raw {
                let i = self.expr(&args[1]).expect("an index");
                if self.flat_width(value.ty) > 0 {
                    return self.raw_flat_set(l, &ptr, (&args[1], &i), &args[2], value.ty);
                }
                let slot = self.slot_of(&args[2]);
                let base = self.val(format!("inttoptr i64 {ptr} to ptr"));
                if let size @ 1.. = self.item_bytes_of(value.ty) {
                    return self.store_packed(&base, &i, &slot, size);
                }
                let at = self.val(format!("getelementptr i64, ptr {base}, i64 {i}"));
                self.ins(format!("store i64 {slot}, ptr {at}, {}", crate::heap::ITEM));
                return;
            }
        }
        if self.assign_flat_set(l, value) {
            return;
        }
        if let ExprKind::Rt(kavach_kir::RtOp::ListPush, args) = &value.kind {
            // A push with its room already reserved (`stmt.rs`): one
            // store, the length written after the loop.
            let raw = self
                .raw_pushes
                .iter()
                .find(|(list, _, _, _)| *list == l)
                .map(|(_, var, ptr, off)| (*var, ptr.clone(), off.clone()));
            if let Some((var, ptr, off)) = raw
                && is_l(&args[0])
            {
                let slot = self.slot_of(&args[1]);
                let i = self.load_local(var).expect("the loop variable");
                let at = self.val(format!("add i64 {i}, {off}"));
                let base = self.val(format!("inttoptr i64 {ptr} to ptr"));
                if let size @ 1.. = self.item_bytes_of(value.ty) {
                    return self.store_packed(&base, &at, &slot, size);
                }
                let spot = self.val(format!("getelementptr i64, ptr {base}, i64 {at}"));
                self.ins(format!(
                    "store i64 {slot}, ptr {spot}, {}",
                    crate::heap::ITEM
                ));
                return;
            }
            if self.text_list(value.ty) && is_l(&args[0]) {
                let text = self.pushed_text(&args[1]);
                let current = self.take_local(l);
                let changed = self.text_push(&current, text, value.ty, value.line);
                self.store_local(l, &changed);
                return;
            }
            let width = self.flat_width(value.ty);
            if width > 0 && is_l(&args[0]) {
                // A record built right here goes in field by field.
                let fields = self.flat_fields(&args[1], width);
                let current = self.take_local(l);
                let changed = self.flat_push(&current, &fields, value.ty, value.line);
                self.store_local(l, &changed);
                return;
            }
        }
        if let ExprKind::SetField(base, i, field) = &value.kind
            && is_l(base)
            && self.fixed(base.ty)
        {
            // `p.x = v`: the local's reference moves into the change.
            let slot = self.slot_of(field);
            let current = self.take_local(l);
            let changed = self.set_field(&current, *i, &slot, field.ty);
            self.store_local(l, &changed);
            return;
        }
        if self.text_set(l, value) {
            return;
        }
        if let ExprKind::Rt(op, args) = &value.kind
            && op.changes_receiver()
            && is_l(&args[0])
        {
            if *op == kavach_kir::RtOp::MapInsert && self.map_set_item(l, value, args) {
                return;
            }
            // The other operands first: they may read the local.
            let mut slots: Vec<String> = args[1..].iter().map(|a| self.slot_of(a)).collect();
            slots.resize(2, "0".into());
            let current = self.take_local(l);
            let changed = match op {
                kavach_kir::RtOp::ListPush => {
                    self.list_push(&current, &slots[0], value.ty, value.line)
                }
                kavach_kir::RtOp::ListSet if self.plain_list(value.ty) => {
                    self.list_set(&current, &slots[0], &slots[1], value.ty, value.line)
                }
                kavach_kir::RtOp::MapInsert => {
                    let args = [
                        ("i64", current.clone()),
                        ("i64", slots[0].clone()),
                        ("i64", slots[1].clone()),
                        ("i32", value.line.to_string()),
                    ];
                    self.call_rt("kv_map_insert", "i64", &args, false)
                }
                _ => self.rt_op(*op, &current, &slots[0], &slots[1], value.ty, value.line),
            };
            self.store_local(l, &changed);
            return;
        }
        if let Some(v) = self.expr(value) {
            self.set_local(l, &v);
        }
    }
}
