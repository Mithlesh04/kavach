// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reading a map in place in generated code: `m[k] ?? d` for integer
//! keys, and `m[k]` and `m[k] ?? d` for text keys, with no call through
//! the runtime's generic entry; a text key that is an item of a list of
//! text is read where it is (Sakshi's S7). `m[k] = v` for an integer
//! key and a plain value is done in place too, while the map has room.

use crate::func::FnEmit;
use crate::module::Module;
use kavach_kir::{Expr, ExprKind};

/// The function `int_lookup` defines.
const INT_LOOKUP: &str = "kv_map_get_int_here";

/// The function `int_insert` defines.
const INT_INSERT: &str = "kv_map_set_int_here";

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

    /// Defines `kv_map_set_int_here(map, key, value, line)`, once: `map[key]
    /// = value` for an integer key and a value that holds no reference,
    /// with `map` owned; it gives the map. Through the same view as
    /// `int_lookup`, found from the map's object with no call in the loop
    /// (`kv_map_table_at`: the map may change there), it finds the key's
    /// bucket in up to `PROBES` probes. A key there gets its value in the
    /// bucket and in its entry. A new key
    /// goes in the empty bucket and at the end of the entries, when the
    /// map is held once, the entries' buffer has room, the index stays at
    /// most half full and the map's limit isn't reached (`table/view.rs`).
    /// Anything else calls `kv_map_set_int`, which copies, grows or panics.
    pub(crate) fn int_insert(&mut self) {
        use kavach_runtime_native::heap::{LIMIT, RC};
        self.declare("kv_map_table_at", "i64", &[], false);
        self.declare(
            "kv_map_set_int",
            "i64",
            &["i64", "i64", "i64", "i32"],
            false,
        );
        let body = format!(
            "define internal i64 @{INT_INSERT}(i64 %map, i64 %key, i64 %value, i32 %line) alwaysinline uwtable {{
entry:
  %mp = inttoptr i64 %map to ptr
  %rcp = getelementptr inbounds i8, ptr %mp, i64 {RC}
  %rc = load i64, ptr %rcp, !tbaa !3
  %at0 = call i64 @kv_map_table_at()
  %tablep = getelementptr inbounds i8, ptr %mp, i64 %at0
  %v = load ptr, ptr %tablep
  %buckets = load ptr, ptr %v
  %maskp = getelementptr inbounds i8, ptr %v, i64 8
  %mask = load i64, ptr %maskp
  %seedp = getelementptr inbounds i8, ptr %v, i64 16
  %seed = load i64, ptr %seedp
  %nonep = getelementptr inbounds i8, ptr %v, i64 24
  %none = load i64, ptr %nonep
  %slowp = getelementptr inbounds i8, ptr %v, i64 32
  %slowv = load i64, ptr %slowp
  %shared = icmp ne i64 %rc, 1
  %isslow = icmp ne i64 %slowv, 0
  %isnone = icmp eq i64 %key, %none
  %either = or i1 %shared, %isslow
  %runtime = or i1 %either, %isnone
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
  br i1 %empty, label %add, label %next
next:
  %nextn = add i32 %n, 1
  %step = add i64 %at, 1
  %nextat = and i64 %step, %mask
  %more = icmp ult i32 %nextn, {PROBES}
  br i1 %more, label %probe, label %slow
found:
  %valuep = getelementptr inbounds i8, ptr %bucket, i64 8
  store i64 %value, ptr %valuep
  %numsp = getelementptr inbounds i8, ptr %v, i64 40
  %nums = load ptr, ptr %numsp
  %nump = getelementptr inbounds i32, ptr %nums, i64 %at
  %num = load i32, ptr %nump
  %num64 = zext i32 %num to i64
  %was = shl i64 %num64, 1
  %entriesp = getelementptr inbounds i8, ptr %v, i64 48
  %entries = load ptr, ptr %entriesp
  %valueat = getelementptr inbounds i64, ptr %entries, i64 %was
  %entryvalue = getelementptr inbounds i64, ptr %valueat, i64 -1
  store i64 %value, ptr %entryvalue
  ret i64 %map
add:
  %lenp = getelementptr inbounds i8, ptr %v, i64 56
  %len = load i64, ptr %lenp
  %capp = getelementptr inbounds i8, ptr %v, i64 64
  %cap = load i64, ptr %capp
  %after = add i64 %len, 2
  %roomy = icmp ule i64 %after, %cap
  %size = add i64 %mask, 1
  %half = icmp ule i64 %after, %size
  %limp = getelementptr inbounds i8, ptr %mp, i64 {LIMIT}
  %lim = load i32, ptr %limp, !tbaa !3
  %lim64 = zext i32 %lim to i64
  %most = add i64 %lim64, -1
  %count = lshr i64 %len, 1
  %under = icmp ult i64 %count, %most
  %ok1 = and i1 %roomy, %half
  %ok = and i1 %ok1, %under
  br i1 %ok, label %put, label %slow, !prof !8
put:
  store i64 %key, ptr %bucket
  %newvaluep = getelementptr inbounds i8, ptr %bucket, i64 8
  store i64 %value, ptr %newvaluep
  %numsp2 = getelementptr inbounds i8, ptr %v, i64 40
  %nums2 = load ptr, ptr %numsp2
  %nump2 = getelementptr inbounds i32, ptr %nums2, i64 %at
  %number = add i64 %count, 1
  %number32 = trunc i64 %number to i32
  store i32 %number32, ptr %nump2
  %entriesp2 = getelementptr inbounds i8, ptr %v, i64 48
  %entries2 = load ptr, ptr %entriesp2
  %keyat = getelementptr inbounds i64, ptr %entries2, i64 %len
  store i64 %key, ptr %keyat
  %newvalueat = getelementptr inbounds i64, ptr %keyat, i64 1
  store i64 %value, ptr %newvalueat
  store i64 %after, ptr %lenp
  ret i64 %map
slow:
  %r = call i64 @kv_map_set_int(i64 %map, i64 %key, i64 %value, i32 %line)
  ret i64 %r
}}"
        );
        self.define(INT_INSERT, body);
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
    /// are set in place (`int_insert`), or, in a quiet chunk, which may
    /// call nothing, take the runtime's short way (`kv_map_set_int`).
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
        if plain && !self.quiet {
            self.m.int_insert();
            let list: Vec<String> = args.iter().map(|(t, v)| format!("{t} {v}")).collect();
            return self.val(format!("call i64 @{INT_INSERT}({})", list.join(", ")));
        }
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
