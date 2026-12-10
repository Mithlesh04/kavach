// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernel of a sum per key on the GPU (spec 15.5, decision 0240):
//! `items.group_by(key).map_values(g => g.sum(f))` in one pass. Each
//! number works out its item's key and value, finds or claims the key's
//! slot in a hash table in `out`, and adds into it with atomics.
//!
//! A slot is `STRIDE` words: the key plus one (0 while empty), the
//! complement of the smallest place with that key (an atomic maximum,
//! so zeros are empty), then the sum. Slot 0 is the key `0xffffffff`'s,
//! whose key plus one would be 0. `info` holds, after the captured
//! values, how many slots follow slot 0 (a power of two). A whole-number
//! sum is two 64-bit counts (low word, then the carries): the items
//! above zero, and the sizes of those below. A `Float32` sum is flags
//! (1 NaN, 2 infinity, 4 minus infinity, 8 a value other than `-0.0`),
//! then 18 such counts of 16-bit pieces for the items above zero and 18
//! for those below: piece `k` counts `2^(16k − 149)`s. The kernel's
//! second line, `// slots <words>`, says how wide a slot is. A key that
//! finds no slot stops the kernel with code 2, and the CPU does the call.

use crate::{expr, frame, store, struct_fields, wgsl_type};
use kavach_kir::{FuncId, Program, Type};

/// The words of a slot whose sum is of type `sum`.
fn stride(sum: Type) -> u32 {
    match sum {
        Type::F32 => 2 + 1 + 2 * 2 * LIMBS,
        _ => 2 + 2 * 2,
    }
}

/// The 16-bit pieces of a `Float32` sum's part: from 2^-149 up to past
/// 2^128. `FLOAT_ADD` skips `2 * LIMBS` words to the part below zero.
const LIMBS: u32 = 18;

/// Claims or finds a key's slot, and adds into 64-bit counts.
const TABLE: &str = "fn khash(k: u32) -> u32 {
    var x = k;
    x = (x ^ (x >> 16u)) * 0x7feb352du;
    x = (x ^ (x >> 15u)) * 0x846ca68bu;
    return x ^ (x >> 16u);
}
fn kadd64(at: u32, x: u32) {
    if (x == 0u) { return; }
    let old = atomicAdd(&out[at], x);
    if (old + x < old) { atomicAdd(&out[at + 1u], 1u); }
}
fn kslot(kw: u32, size: u32) -> u32 {
    if (kw == 0xffffffffu) { atomicStore(&out[0], 1u); return 0u; }
    var h = khash(kw) & (size - 1u);
    for (var tries = 0u; tries < 2u * size + 64u; tries = tries + 1u) {
        let r = atomicCompareExchangeWeak(&out[(1u + h) * STRIDEu], 0u, kw + 1u);
        if (r.exchanged || r.old_value == kw + 1u) { return 1u + h; }
        if (r.old_value != 0u) { h = (h + 1u) & (size - 1u); }
    }
    return 0xffffffffu;
}
";

/// The kernel for `key` and `value`, each a closure function with how
/// many captures come before its own, over items of type `item`; the
/// closures capture `captured` values in all.
pub(crate) fn kernel(
    program: &Program,
    stages: &[(FuncId, u32)],
    item: Type,
    captured: u32,
) -> Option<String> {
    let [(key, _), (value, base)] = stages[..] else {
        return None;
    };
    let fields = match wgsl_type(item) {
        Some(_) => Vec::new(),
        None => struct_fields(program, item)?,
    };
    let mut w = expr::Writer::new(program);
    let mut calls = Vec::new();
    let mut rets = Vec::new();
    for (fid, at) in [(key, 0), (value, base)] {
        let f = program.functions.get(fid as usize)?;
        let [env, x] = f.params[..] else {
            return None;
        };
        if f.locals[x as usize] != item {
            return None;
        }
        w.item = (!fields.is_empty()).then(|| (x, fields.clone()));
        w.capture_base = at;
        calls.push(format!("{}(ITEM)", w.function(fid, Some(env))?));
        rets.push(f.ret);
    }
    let (key_ty, sum_ty) = (rets[0], rets[1]);
    if !matches!(key_ty, Type::I32 | Type::U32 | Type::Bool)
        || !matches!(sum_ty, Type::I32 | Type::U32 | Type::F32)
    {
        return None;
    }
    let work = crate::cost::work(program, key) + crate::cost::work(program, value);
    let (text, setup, item_value) = frame(program, &w, work, item, &fields, None)?;
    let mut text = text.replacen(
        "var<storage, read_write> out: array<u32>;",
        "var<storage, read_write> out: array<atomic<u32>>;",
        1,
    );
    // The second line tells the runtime how wide a slot is.
    let second = text.find('\n').map_or(0, |i| i + 1);
    text.insert_str(second, &format!("// slots {}\n", stride(sum_ty)));
    text.push_str(&TABLE.replace("STRIDE", &stride(sum_ty).to_string()));
    text.push_str("@compute @workgroup_size(256)\nfn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {\n    let i = id.x + id.y * groups.x * 256u;\n    if (i >= info[0]) { return; }\n");
    text.push_str(&setup);
    let call = |c: &str| c.replace("ITEM", &item_value);
    text.push_str(&format!(
        "    let kw = {};\n    let v = {};\n    if (halted) {{ return; }}\n",
        store(&call(&calls[0]), key_ty),
        call(&calls[1])
    ));
    text.push_str(&format!(
        "    let s = kslot(kw, info[{}u]);\n    if (s == 0xffffffffu) {{ halt(2u, 0u, 0u, 0u); return; }}\n    let base = s * {}u;\n    atomicMax(&out[base + 1u], ~i);\n",
        captured + 1,
        stride(sum_ty)
    ));
    text.push_str(match sum_ty {
        Type::I32 => "    if (v >= 0) { kadd64(base + 2u, bitcast<u32>(v)); } else { kadd64(base + 4u, 0u - bitcast<u32>(v)); }\n",
        Type::U32 => "    kadd64(base + 2u, v);\n",
        _ => FLOAT_ADD,
    });
    text.push_str("}\n");
    Some(text)
}

/// Adds `Float32` `v` into the slot at `base`: its flags, or its 24 bits
/// into the pieces their place reaches.
const FLOAT_ADD: &str = "    let b = bitcast<u32>(v);
    let e = (b >> 23u) & 0xffu;
    let m = b & 0x7fffffu;
    let flags = base + 2u;
    if (e == 0xffu) {
        if (m != 0u) { atomicOr(&out[flags], 1u); } else if ((b >> 31u) != 0u) { atomicOr(&out[flags], 4u); } else { atomicOr(&out[flags], 2u); }
        return;
    }
    if (b != 0x80000000u) { atomicOr(&out[flags], 8u); }
    if ((b & 0x7fffffffu) == 0u) { return; }
    var mant = m;
    var p = 0u;
    if (e != 0u) { mant = m | 0x800000u; p = e - 1u; }
    let off = p % 16u;
    let at = flags + 1u + select(0u, 36u, (b >> 31u) != 0u) + 2u * (p / 16u);
    kadd64(at, (mant << off) & 0xffffu);
    kadd64(at + 2u, (mant >> (16u - off)) & 0xffffu);
    if (off != 0u) { kadd64(at + 4u, mant >> (32u - off)); }
";
