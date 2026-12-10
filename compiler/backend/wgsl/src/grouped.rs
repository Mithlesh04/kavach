// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernel of a reduction per key on the GPU (spec 15.5, decision
//! 0240): `items.group_by(key).map_values(g => g.sum(f))` in one pass,
//! and `count_by`, `g.len()` and `g.count(test)` per key, `unique` and
//! `unique_by` (decision 0241). Each number works out its item's key,
//! finds or claims the key's slot in a hash table in `out`, and adds
//! into it with atomics.
//!
//! A slot is `STRIDE` words: the key plus one (0 while empty), the
//! complement of the smallest place with that key (an atomic maximum,
//! so zeros are empty), then the job's words. Slot 0 is the key
//! `0xffffffff`'s, whose key plus one would be 0. `info` holds, after
//! the captured values, how many slots follow slot 0 (a power of two).
//! A whole-number sum is two 64-bit counts (low word, then the carries):
//! the items above zero, and the sizes of those below. A `Float32` sum is
//! flags (1 NaN, 2 infinity, 4 minus infinity, 8 a value other than
//! `-0.0`), then 18 such counts of 16-bit pieces for the items above
//! zero and 18 for those below: piece `k` counts `2^(16k − 149)`s. A
//! count is one 64-bit count; `unique` keeps no more. The kernel's
//! second line, `// slots <words>`, says how wide a slot is. A
//! `Float32` key is kept as one word for `0.0` and `-0.0` and one for
//! every NaN (spec 2.2); the line `// float keys` says so, and the
//! slot's last word is the complement of the smallest place whose key
//! is `-0.0`, so the first key's own sign comes back. A key that finds
//! no slot stops the kernel with code 2, and the CPU does the call.

use crate::{expr, frame, store, struct_fields, wgsl_type};
use kavach_kir::{FuncId, Program, Type};

/// What a kernel of keys works out for each key.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Job {
    /// A sum of the second lambda (`GpuGroupSum`).
    Sum,
    /// How many items, or how many pass the second lambda, if there is
    /// one (`GpuGroupCount`).
    Count,
    /// Only the first item's place (`GpuUnique`).
    First,
}

/// The words of a slot of `job`, whose second lambda gives `value`.
fn stride(job: Job, value: Type) -> u32 {
    match (job, value) {
        (Job::Sum, Type::F32) => 2 + 1 + 2 * 2 * LIMBS,
        (Job::Sum, _) => 2 + 2 * 2,
        (Job::Count, _) => 2 + 2,
        (Job::First, _) => 2,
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
fn kcanon(b: u32) -> u32 {
    if ((b & 0x7fffffffu) == 0u) { return 0u; }
    if ((b & 0x7fffffffu) > 0x7f800000u) { return 0x7fc00000u; }
    return b;
}
";

/// The kernel of `job` for its closure functions `stages`, each with
/// how many captures come before its own: the key, then the value or
/// test, if any; none for `unique()`, whose key is the item. The items
/// are of type `item`; the closures capture `captured` values in all.
pub(crate) fn kernel(
    program: &Program,
    stages: &[(FuncId, u32)],
    item: Type,
    captured: u32,
    job: Job,
) -> Option<String> {
    let fields = match wgsl_type(item) {
        Some(_) => Vec::new(),
        None => struct_fields(program, item)?,
    };
    let mut w = expr::Writer::new(program);
    let mut calls = Vec::new();
    let mut rets = Vec::new();
    for &(fid, at) in stages {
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
    let (key_ty, value_ty) = match (job, &rets[..]) {
        (Job::Sum, &[k, v]) if matches!(v, Type::I32 | Type::U32 | Type::F32) => (k, v),
        (Job::Count, &[k, Type::Bool] | &[k]) | (Job::First, &[k]) => (k, Type::Bool),
        (Job::First, []) if fields.is_empty() => (item, Type::Bool),
        _ => return None,
    };
    if !matches!(key_ty, Type::I32 | Type::U32 | Type::Bool | Type::F32) {
        return None;
    }
    let float_key = key_ty == Type::F32;
    let words = stride(job, value_ty) + u32::from(float_key);
    let work = stages.iter().map(|s| crate::cost::work(program, s.0)).sum();
    let (text, setup, item_value) = frame(program, &w, work, item, &fields, None)?;
    let mut text = text.replacen(
        "var<storage, read_write> out: array<u32>;",
        "var<storage, read_write> out: array<atomic<u32>>;",
        1,
    );
    // The second line tells the runtime how wide a slot is.
    let second = text.find('\n').map_or(0, |i| i + 1);
    let floats = if float_key { "// float keys\n" } else { "" };
    text.insert_str(second, &format!("// slots {words}\n{floats}"));
    text.push_str(&TABLE.replace("STRIDE", &words.to_string()));
    text.push_str("@compute @workgroup_size(256)\nfn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {\n    let i = id.x + id.y * groups.x * 256u;\n    if (i >= info[0]) { return; }\n");
    text.push_str(&setup);
    let call = |c: &str| c.replace("ITEM", &item_value);
    let key = calls.first().map_or(item_value.clone(), |c| call(c));
    text.push_str(&format!("    let kraw = {};\n", store(&key, key_ty)));
    if let Some(second) = calls.get(1) {
        text.push_str(&format!("    let v = {};\n", call(second)));
    }
    let canon = if float_key { "kcanon(kraw)" } else { "kraw" };
    text.push_str(&format!(
        "    if (halted) {{ return; }}\n    let kw = {canon};\n    let s = kslot(kw, info[{}u]);\n    if (s == 0xffffffffu) {{ halt(2u, 0u, 0u, 0u); return; }}\n    let base = s * {words}u;\n    atomicMax(&out[base + 1u], ~i);\n",
        captured + 1,
    ));
    if float_key {
        text.push_str(&format!(
            "    if (kraw == 0x80000000u) {{ atomicMax(&out[base + {}u], ~i); }}\n",
            words - 1
        ));
    }
    text.push_str(match (job, value_ty, calls.len()) {
        (Job::Sum, Type::I32, _) => "    if (v >= 0) { kadd64(base + 2u, bitcast<u32>(v)); } else { kadd64(base + 4u, 0u - bitcast<u32>(v)); }\n",
        (Job::Sum, Type::U32, _) => "    kadd64(base + 2u, v);\n",
        (Job::Sum, ..) => FLOAT_ADD,
        (Job::Count, _, 2) => "    if (v) { kadd64(base + 2u, 1u); }\n",
        (Job::Count, ..) => "    kadd64(base + 2u, 1u);\n",
        (Job::First, ..) => "",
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
