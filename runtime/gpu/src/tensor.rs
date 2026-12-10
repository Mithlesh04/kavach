// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of `std.tensor`'s operations on the GPU (spec 15.10,
//! decisions 0254 and 0255), run as a `gpu.run`'s are (`run.rs`): one to
//! three lists read, the result's list written, one number of the result
//! for each thread. A `Bool` is one word, 0 or 1, as a `map` keeps it.
//! `info` holds the number of results, the lists' lengths, then the
//! operation's plan after its code (`std.tensor`'s `matrix.gpu_id`):
//!
//! | Code | Operation | Plan |
//! |---|---|---|
//! | 1 to 5 | `+ - * / %`, broadcast | the dimensions `d`, the result's sizes, each operand's steps |
//! | 6 | `-a` | nothing |
//! | 10, 11, 12 | `sum`, `min`, `max` along an axis | the lanes' count before the axis, its size, the count after it |
//! | 13, 14 | `mean`, `var` along an axis: each lane's exact parts | the same, and for `var` the correction; `var` reads the means too |
//! | 15, 16 | `argmin`, `argmax` along an axis | the same |
//! | 20 | `a @ b` | rows, inner size, columns |
//! | 30 | `transpose` | the batch, rows, columns |
//! | 40 to 45 | `< <= > >=`, `eq`, `ne`, broadcast: a mask | as `+` |
//! | 46, 47, 48 | `&`, `\|` (broadcast), `~` | as `+`; nothing |
//! | 50 | `where(mask, a, b)`, broadcast | as `+`, three operands |
//! | 51 | `clamp(lo, hi)`, the two in the second list | nothing |
//! | 52 | `Tensor<U>(t)` | nothing |
//!
//! Whole numbers are checked: an overflow, a division by zero or a number
//! a conversion can't hold stops the kernel, and the CPU does the
//! operation again, so it panics with its own message and line. A
//! `Float32` sum, mean or variance along an axis leaves each lane's exact
//! parts, `LANE_WORDS` words, as a sum per key does
//! (`compiler/backend/wgsl/src/grouped.rs`); the CPU rounds them.

#[path = "tensor_bodies.rs"]
mod bodies;

use bodies::{
    TRANSPOSE, binary, bits, clamp, compare, converted, each, lane, lane_at, lane_parts, negated,
    product,
};

/// The item types a tensor on the GPU holds, and `I64`, the `Int` an
/// `argmin` gives: two words, the low first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    F32,
    I32,
    U32,
    Bool,
    I64,
}

/// The words of `info` every tensor kernel declares (16 `vec4`s).
pub const INFO_WORDS: usize = 64;

/// The most dimensions an operation item by item takes on the GPU: its
/// plan of three operands' steps fits `info`.
pub const MOST_DIMS: usize = 12;

/// The words of a `Float32` lane's exact parts: flags, then 18 64-bit
/// counts of 16-bit pieces above zero and 18 below.
pub const LANE_WORDS: usize = 73;

/// The name of operation `code` in `KAVACH_PAR_LOG`'s notes.
pub fn op_name(code: i64) -> &'static str {
    const NAMES: [(i64, &str); 25] = [
        (1, "+"),
        (2, "-"),
        (3, "*"),
        (4, "/"),
        (5, "%"),
        (6, "-"),
        (10, "sum"),
        (11, "min"),
        (12, "max"),
        (13, "mean"),
        (14, "var"),
        (15, "argmin"),
        (16, "argmax"),
        (20, "@"),
        (40, "<"),
        (41, "<="),
        (42, ">"),
        (43, ">="),
        (44, "eq"),
        (45, "ne"),
        (46, "&"),
        (47, "|"),
        (48, "~"),
        (50, "where"),
        (51, "clamp"),
    ];
    match code {
        30 => "transpose",
        52 => "conversion",
        _ => NAMES.iter().find(|(c, _)| *c == code).map_or("?", |n| n.1),
    }
}

/// Whether operation `code` on items `from` can stop its kernel: whole
/// numbers' checks, and conversions. One that can't needn't be waited
/// for: the next GPU call, or the CPU's read of its numbers, waits.
pub fn may_stop(code: i64, from: Item, to: Item) -> bool {
    match code {
        1..=6 | 10 | 20 => from != Item::F32,
        52 => from != to && to != Item::F32,
        _ => false,
    }
}

/// The kernel of operation `code` on items of type `from`, giving items
/// of type `to`, and how many lists it reads; `None` for one the GPU
/// doesn't do on such items.
pub fn kernel(code: i64, from: Item, to: Item) -> Option<(String, usize)> {
    let float = from == Item::F32;
    let number = matches!(from, Item::F32 | Item::I32 | Item::U32);
    let whole = matches!(from, Item::Bool | Item::I32 | Item::U32);
    let same = from == to && from != Item::I64;
    let (reads, body) = match code {
        1..=4 if same && number => (2, each(2, &binary(code, from))),
        5 if same && number && !float => (2, each(2, &binary(code, from))),
        6 if same && number => (1, format!("    out[i] = {};\n", negated(from))),
        10 | 13 if float && to == Item::F32 => (1, lane_parts(false)),
        14 if float && to == Item::F32 => (2, lane_parts(true)),
        10..=12 if same && number => (1, lane(code, from)),
        15 | 16 if number && to == Item::I64 => (1, lane(code, from)),
        20 if same && number => (2, product(from)),
        30 if same => (1, TRANSPOSE.to_string()),
        40..=43 if number && to == Item::Bool => (2, each(2, &compare(code, from))),
        44 | 45 if from != Item::I64 && to == Item::Bool => (2, each(2, &compare(code, from))),
        46 | 47 if same && whole => (2, each(2, &bits(code, from))),
        48 if same && whole => (1, format!("    out[i] = {};\n", bits(code, from))),
        50 if same => (3, each(3, "select(wc, wb, wa != 0u)")),
        51 if same && number => (2, clamp(from)),
        52 if number && matches!(to, Item::F32 | Item::I32 | Item::U32) => (1, converted(from, to)),
        _ => return None,
    };
    let words = if to == Item::I64 { 2 } else { 1 };
    let mut text = format!("// work 1\n// kernel {}w{words}\n", "r1 ".repeat(reads));
    for k in 0..reads {
        text.push_str(&format!(
            "@group(0) @binding({k}) var<storage, read> x{k}: array<u32>;\n"
        ));
    }
    text.push_str(&format!(
        "@group(0) @binding({reads}) var<storage, read_write> out: array<u32>;\n\
         @group(0) @binding({}) var<uniform> info: array<vec4<u32>, {}>;\n\
         @group(0) @binding({}) var<storage, read_write> stop: array<atomic<u32>, 5>;\n",
        reads + 1,
        INFO_WORDS / 4,
        reads + 2
    ));
    // The plan starts after the count and the lists' lengths.
    text.push_str(&format!(
        "fn at(j: u32) -> u32 {{ return info[j >> 2u][j & 3u]; }}\n\
         fn plan(j: u32) -> u32 {{ return at({}u + j); }}\n",
        reads + 2
    ));
    text.push_str(HELPERS);
    text.push_str(
        "@compute @workgroup_size(256)\n\
         fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {\n\
         \x20   let i = id.x + id.y * groups.x * 256u;\n\
         \x20   if (i >= at(0u)) { return; }\n",
    );
    if matches!(code, 10..=16) {
        text.push_str(lane_at());
    }
    text.push_str(&body);
    text.push_str("}\n");
    Some((text, reads))
}

/// Checked whole-number arithmetic, `Float32`s by their bits, and the
/// stop flag.
const HELPERS: &str = "fn halt() { if (atomicExchange(&stop[0], 1u) == 0u) { atomicStore(&stop[1], 1u); } }
fn add_i(a: i32, b: i32) -> i32 { let r = a + b; if (((a ^ r) & (b ^ r)) < 0) { halt(); } return r; }
fn sub_i(a: i32, b: i32) -> i32 { let r = a - b; if (((a ^ b) & (a ^ r)) < 0) { halt(); } return r; }
fn mul_i(a: i32, b: i32) -> i32 {
    let r = a * b;
    if (((bitcast<u32>(a) + 0x8000u) | (bitcast<u32>(b) + 0x8000u)) < 0x10000u) { return r; }
    let m = i32(-2147483647) - 1;
    if ((a == -1 && b == m) || (b == -1 && a == m) || (a != 0 && a != -1 && r / a != b)) { halt(); }
    return r;
}
fn div_i(a: i32, b: i32) -> i32 {
    if (b == 0 || (b == -1 && a == i32(-2147483647) - 1)) { halt(); return 0; }
    let q = bitcast<i32>(bitcast<u32>(abs(a)) / bitcast<u32>(abs(b)));
    return select(q, -q, (a < 0) != (b < 0));
}
fn rem_i(a: i32, b: i32) -> i32 {
    if (b == 0 || (b == -1 && a == i32(-2147483647) - 1)) { halt(); return 0; }
    let r = bitcast<i32>(bitcast<u32>(abs(a)) % bitcast<u32>(abs(b)));
    return select(r, -r, a < 0);
}
fn add_u(a: u32, b: u32) -> u32 { let r = a + b; if (r < a) { halt(); } return r; }
fn sub_u(a: u32, b: u32) -> u32 { if (b > a) { halt(); } return a - b; }
fn mul_u(a: u32, b: u32) -> u32 { let r = a * b; if ((a | b) >= 0x10000u && a != 0u && r / a != b) { halt(); } return r; }
fn div_u(a: u32, b: u32) -> u32 { if (b == 0u) { halt(); return 0u; } return a / b; }
fn rem_u(a: u32, b: u32) -> u32 { if (b == 0u) { halt(); return 0u; } return a % b; }
// Adds `x` into the 64-bit count at `out[at]`, low word first.
fn add64(at: u32, x: u32) { if (x == 0u) { return; } let old = out[at]; out[at] = old + x; if (old + x < old) { out[at + 1u] = out[at + 1u] + 1u; } }
fn is_nan(b: u32) -> bool { return (b & 0x7fffffffu) > 0x7f800000u; }
// A number's place in the order `<` gives, with `-0.0` and `0.0` one.
fn order(b: u32) -> u32 {
    var x = b;
    if ((x & 0x7fffffffu) == 0u) { x = 0u; }
    if ((x >> 31u) != 0u) { return ~x; }
    return x | 0x80000000u;
}
// `a < b` and `a == b` of `Float32`s by their bits: false with a `NaN`.
fn lt_f(a: u32, b: u32) -> bool { return !is_nan(a) && !is_nan(b) && order(a) < order(b); }
fn eq_f(a: u32, b: u32) -> bool { return !is_nan(a) && !is_nan(b) && order(a) == order(b); }
// The `Float32` nearest whole number `x`, ties to even, by its bits.
fn f32_of_u(x: u32) -> u32 {
    if (x < 0x1000000u) { return bitcast<u32>(f32(x)); }
    let top = 31u - countLeadingZeros(x);
    let cut = top - 23u;
    var m = x >> cut;
    let rest = x & ((1u << cut) - 1u);
    let half = 1u << (cut - 1u);
    if (rest > half || (rest == half && (m & 1u) == 1u)) { m = m + 1u; }
    return ((top + 127u) << 23u) + (m - 0x800000u);
}
";

#[cfg(test)]
#[path = "tests_tensor.rs"]
mod tests;
