// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reading a map in place in generated code: `m[k] ?? d` for integer
//! keys, and `m[k]` and `m[k] ?? d` for text keys, with no call through
//! the runtime's generic entry; a text key that is an item of a list of
//! text is read where it is (Sakshi's S7).

use crate::func::FnEmit;
use crate::module::Module;
use kavach_kir::{Expr, ExprKind};

/// The function `int_lookup` defines.
const INT_LOOKUP: &str = "kv_map_get_int_here";

/// How many buckets generated code probes before it asks the runtime,
/// which watches long probes (`runtime/native/src/table.rs`).
const PROBES: u32 = 8;

impl Module {
    /// Defines `kv_map_get_int_here(map, key, fallback)`, once: `map[key]
    /// ?? fallback` for an integer key, read from the table's `IntView`
    /// (`runtime/native/src/table/view.rs`, whose field offsets it uses).
    /// It probes up to `PROBES` buckets, and calls `kv_map_get_int` when
    /// the view is slow, the key is the empty key, or the probe is longer.
    /// It is always inlined, and `kv_map_int_view` depends on the map
    /// alone, so LLVM asks for the view once before a loop.
    pub(crate) fn int_lookup(&mut self) {
        self.declare("kv_map_int_view", "i64", &["i64"], false);
        self.declare("kv_map_get_int", "i64", &["i64", "i64", "i64"], false);
        let body = format!(
            "define internal i64 @{INT_LOOKUP}(i64 %map, i64 %key, i64 %fallback) alwaysinline uwtable {{
entry:
  %va = call i64 @kv_map_int_view(i64 %map)
  %v = inttoptr i64 %va to ptr
  %buckets = load ptr, ptr %v
  %maskp = getelementptr inbounds i8, ptr %v, i64 8
  %mask = load i64, ptr %maskp
  %seedp = getelementptr inbounds i8, ptr %v, i64 16
  %seed = load i64, ptr %seedp
  %nonep = getelementptr inbounds i8, ptr %v, i64 24
  %none = load i64, ptr %nonep
  %slowp = getelementptr inbounds i8, ptr %v, i64 32
  %slowv = load i64, ptr %slowp
  %isslow = icmp ne i64 %slowv, 0
  %isnone = icmp eq i64 %key, %none
  %runtime = or i1 %isslow, %isnone
  br i1 %runtime, label %slow, label %start, !prof !7
start:
  %x = xor i64 %key, %seed
  %h = shl i64 %x, 1
  %first = and i64 %h, %mask
  br label %probe
probe:
  %at = phi i64 [ %first, %start ], [ %nextat, %next ]
  %n = phi i32 [ 0, %start ], [ %nextn, %next ]
  %bucket = getelementptr inbounds {{ i64, i64 }}, ptr %buckets, i64 %at
  %k = load i64, ptr %bucket
  %hit = icmp eq i64 %k, %key
  br i1 %hit, label %found, label %miss
miss:
  %empty = icmp eq i64 %k, %none
  br i1 %empty, label %absent, label %next
next:
  %nextn = add i32 %n, 1
  %step = add i64 %at, 1
  %nextat = and i64 %step, %mask
  %more = icmp ult i32 %nextn, {PROBES}
  br i1 %more, label %probe, label %slow
found:
  %valuep = getelementptr inbounds i8, ptr %bucket, i64 8
  %value = load i64, ptr %valuep
  ret i64 %value
absent:
  ret i64 %fallback
slow:
  %r = call i64 @kv_map_get_int(i64 %map, i64 %key, i64 %fallback)
  ret i64 %r
}}"
        );
        self.define(INT_LOOKUP, body);
    }
}

impl FnEmit<'_> {
    /// Whether `map_read` reads the map of `e`, a `MapGetOr` or `MapGet`.
    pub(crate) fn reads_map_in_place(&self, e: &Expr, args: &[Expr]) -> bool {
        match e.kind {
            ExprKind::Rt(kavach_kir::RtOp::MapGetOr, _) => {
                !e.ty.is_ref() && (self.int_keys(args[0].ty) || self.text_keys_plain(args[0].ty))
            }
            _ => self.text_keys(args[0].ty),
        }
    }

    /// `e` read in place (`reads_map_in_place` said it can be).
    pub(crate) fn map_read(&mut self, e: &Expr, args: &[Expr]) -> Option<String> {
        let ExprKind::Rt(op, _) = &e.kind else {
            return None;
        };
        match op {
            // `m[k] ?? d` for an integer key and a scalar value: the map is
            // read in place, without the generic entry's dispatch.
            // Outside a quiet chunk, which may call nothing, the index is
            // probed right here (`int_lookup`).
            kavach_kir::RtOp::MapGetOr if self.int_keys(args[0].ty) && !e.ty.is_ref() => {
                let (map, owned) = self.borrow(&args[0], true)?;
                let (key, fallback) = (self.slot_of(&args[1]), self.slot_of(&args[2]));
                let args3 = [("i64", map.clone()), ("i64", key), ("i64", fallback)];
                let slot = if self.quiet {
                    self.call_rt("kv_map_get_int", "i64", &args3, false)
                } else {
                    self.m.int_lookup();
                    let list: Vec<String> = args3.iter().map(|(t, v)| format!("{t} {v}")).collect();
                    self.val(format!("call i64 @{INT_LOOKUP}({})", list.join(", ")))
                };
                if owned {
                    self.release(&map);
                }
                Some(self.unpack(&slot, e.ty))
            }
            // `m[k] ?? d` for a text key and a plain value: the same, read
            // in place with the key borrowed.
            kavach_kir::RtOp::MapGetOr if self.text_keys_plain(args[0].ty) && !e.ty.is_ref() => {
                let (map, owned) = self.borrow(&args[0], true)?;
                let slot = if let Some((addr, copy)) = self.key_item(&args[1]) {
                    let fallback = self.slot_of(&args[2]);
                    let copy = (copy as i64).to_string();
                    let args4 = [
                        ("i64", map.clone()),
                        ("i64", addr),
                        ("i64", copy),
                        ("i64", fallback),
                    ];
                    self.call_rt("kv_map_get_item_or", "i64", &args4, false)
                } else {
                    let (key, key_owned) = self.borrow(&args[1], true)?;
                    let fallback = self.slot_of(&args[2]);
                    let args3 = [
                        ("i64", map.clone()),
                        ("i64", key.clone()),
                        ("i64", fallback),
                    ];
                    let slot = self.call_rt("kv_map_get_str_or", "i64", &args3, false);
                    if key_owned {
                        self.release(&key);
                    }
                    slot
                };
                if owned {
                    self.release(&map);
                }
                Some(self.unpack(&slot, e.ty))
            }
            // `m[k]` for a text key and a value held by reference: the map
            // is read in place, and a constant key needs no text object.
            kavach_kir::RtOp::MapGet if self.text_keys(args[0].ty) => {
                let (map, owned) = self.borrow(&args[0], true)?;
                let slot = if let ExprKind::Str(key) = &args[1].kind {
                    let (ptr, len) = self.m.text(key);
                    let args3 = [("i64", map.clone()), ("i64", ptr), ("i64", len.to_string())];
                    self.call_rt("kv_map_get_text", "i64", &args3, false)
                } else if let Some((addr, copy)) = self.key_item(&args[1]) {
                    let copy = (copy as i64).to_string();
                    let args3 = [("i64", map.clone()), ("i64", addr), ("i64", copy)];
                    self.call_rt("kv_map_get_item", "i64", &args3, false)
                } else {
                    let (key, key_owned) = self.borrow(&args[1], true)?;
                    let args2 = [("i64", map.clone()), ("i64", key.clone())];
                    let slot = self.call_rt("kv_map_get_str", "i64", &args2, false);
                    if key_owned {
                        self.release(&key);
                    }
                    slot
                };
                if owned {
                    self.release(&map);
                }
                Some(slot)
            }
            _ => None,
        }
    }
}

impl FnEmit<'_> {
    /// `m[k] = v` on map `map` (owned), with the key and value as `slots`:
    /// the map changed. Integer keys with values that hold no reference
    /// take the runtime's short way (`kv_map_set_int`).
    pub(crate) fn map_insert(&mut self, map: &str, slots: &[String], value: &Expr) -> String {
        let plain = matches!(value.ty, kavach_kir::Type::Ref(id) if matches!(
            self.shapes[id as usize],
            kavach_kir::Shape::Map(k, v) if !k.is_ref() && !k.is_float() && !v.is_ref()
        ));
        let args = [
            ("i64", map.to_string()),
            ("i64", slots[0].clone()),
            ("i64", slots[1].clone()),
            ("i32", value.line.to_string()),
        ];
        let name = if plain {
            "kv_map_set_int"
        } else {
            "kv_map_insert"
        };
        self.call_rt(name, "i64", &args, false)
    }

    /// `m[xs[i]] = v` into local `l` with text keys: the key is read where
    /// it is (`runtime/native/src/rt_maps/item_keys.rs`). Whether it was.
    pub(crate) fn map_set_item(
        &mut self,
        l: kavach_kir::Local,
        value: &Expr,
        args: &[Expr],
    ) -> bool {
        if !(self.text_keys(value.ty) || self.text_keys_plain(value.ty)) {
            return false;
        }
        let Some((addr, copy)) = self.key_item(&args[1]) else {
            return false;
        };
        let slot = self.slot_of(&args[2]);
        let current = self.take_local(l);
        let call = [
            ("i64", current),
            ("i64", addr),
            ("i64", (copy as i64).to_string()),
            ("i64", slot),
            ("i32", value.line.to_string()),
        ];
        let changed = self.call_rt("kv_map_set_item", "i64", &call, false);
        self.store_local(l, &changed);
        true
    }
}
