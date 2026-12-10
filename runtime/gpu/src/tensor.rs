// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of `std.tensor`'s operations on the GPU (spec 15.10,
//! decision 0254), run as a `gpu.run`'s are (`run.rs`): one or two lists
//! read, the result's list written, one number of the result for each
//! thread. `info` holds the number of results, the lists' lengths, then
//! the operation's plan after its code (`std.tensor`'s `matrix.gpu_id`):
//!
//! | Code | Operation | Plan |
//! |---|---|---|
//! | 1 to 5 | `+ - * / %`, broadcast | the dimensions `d`, the result's sizes, each operand's steps |
//! | 6 | `-a` | nothing |
//! | 10, 11, 12 | `sum`, `min`, `max` along an axis | the lanes' count before the axis, its size, the count after it |
//! | 20 | `a @ b` | rows, inner size, columns |
//! | 30 | `transpose` | the batch, rows, columns |
//!
//! Whole numbers are checked: an overflow or a division by zero stops
//! the kernel, and the CPU does the operation again, so it panics with
//! its own message and line. A `Float32` sum along an axis leaves each
//! lane's exact parts, `LANE_WORDS` words, as a sum per key does
//! (`compiler/backend/wgsl/src/grouped.rs`); the CPU rounds them.

/// The item types a tensor on the GPU holds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    F32,
    I32,
    U32,
}

/// The words of `info` every tensor kernel declares (16 `vec4`s).
pub const INFO_WORDS: usize = 64;

/// The most dimensions an operation item by item takes on the GPU.
pub const MOST_DIMS: usize = 16;

/// The words of a `Float32` lane's exact parts: flags, then 18 64-bit
/// counts of 16-bit pieces above zero and 18 below.
pub const LANE_WORDS: usize = 73;

/// The name of operation `code` in `KAVACH_PAR_LOG`'s notes.
pub fn op_name(code: i64) -> &'static str {
    match code {
        1 => "+",
        2 | 6 => "-",
        3 => "*",
        4 => "/",
        5 => "%",
        10 => "sum",
        11 => "min",
        12 => "max",
        20 => "@",
        _ => "transpose",
    }
}

/// The kernel of operation `code` on items of type `item`, and how many
/// lists it reads; `None` for one the GPU doesn't do on such items.
pub fn kernel(code: i64, item: Item) -> Option<(String, usize)> {
    let float = item == Item::F32;
    let (reads, body) = match code {
        1..=4 => (2, each(binary(code, item)?)),
        5 if !float => (2, each(binary(code, item)?)),
        6 => (1, format!("    out[i] = {};\n", negated(item))),
        10 if float => (1, lane_parts()),
        10..=12 => (1, lane(code, item)),
        20 => (2, product(item)),
        30 => (1, TRANSPOSE.to_string()),
        _ => return None,
    };
    let mut text = format!("// work 1\n// kernel {}w1\n", "r1 ".repeat(reads));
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
";

/// The result `a op b`, from words `wa` and `wb`, as a word.
fn binary(code: i64, item: Item) -> Option<String> {
    let op = ["+", "-", "*", "/", "%"][(code - 1) as usize];
    let name = ["add", "sub", "mul", "div", "rem"][(code - 1) as usize];
    Some(match item {
        Item::F32 => format!("bitcast<u32>(bitcast<f32>(wa) {op} bitcast<f32>(wb))"),
        Item::I32 => format!("bitcast<u32>({name}_i(bitcast<i32>(wa), bitcast<i32>(wb)))"),
        Item::U32 => format!("{name}_u(wa, wb)"),
    })
}

/// Item `i` of a result item by item: each operand's place worked out
/// from `i`, the last dimension first, by its steps.
fn each(value: String) -> String {
    format!(
        "    let d = plan(0u);
    var r = i;
    var ia = 0u;
    var ib = 0u;
    for (var k = d; k > 0u; k = k - 1u) {{
        let s = plan(k);
        let c = r % s;
        r = r / s;
        ia = ia + c * plan(d + k);
        ib = ib + c * plan(2u * d + k);
    }}
    let wa = x0[ia];
    let wb = x1[ib];
    out[i] = {value};
"
    )
}

/// `-x0[i]` as a word: a float's sign turned, as the CPU's `-` turns it.
fn negated(item: Item) -> &'static str {
    match item {
        Item::F32 => "x0[i] ^ 0x80000000u",
        Item::I32 => "bitcast<u32>(sub_i(0, bitcast<i32>(x0[i])))",
        Item::U32 => "sub_u(0u, x0[i])",
    }
}

/// Item `i` of `a @ b`: row `i / p`, column `i % p`, its products added
/// in order from `k` = 0, as `runtime/matrix`'s exact product does.
fn product(item: Item) -> String {
    let (zero, step) = match item {
        Item::F32 => (
            "0u",
            "bitcast<u32>(bitcast<f32>(acc) + bitcast<f32>(wa) * bitcast<f32>(wb))",
        ),
        Item::I32 => (
            "0u",
            "bitcast<u32>(add_i(bitcast<i32>(acc), mul_i(bitcast<i32>(wa), bitcast<i32>(wb))))",
        ),
        Item::U32 => ("0u", "add_u(acc, mul_u(wa, wb))"),
    };
    format!(
        "    let inner = plan(1u);
    let p = plan(2u);
    let row = i / p;
    let col = i % p;
    var acc = {zero};
    for (var k = 0u; k < inner; k = k + 1u) {{
        let wa = x0[row * inner + k];
        let wb = x1[k * p + col];
        acc = {step};
    }}
    out[i] = acc;
"
    )
}

/// The first and steps of lane `i`, along the axis.
const LANE_AT: &str = "    let len = plan(1u);
    let inner = plan(2u);
    let base = (i / inner) * len * inner + i % inner;
";

/// Lane `i`'s `sum`, `min` or `max` of whole numbers or floats, in
/// order, as `std.tensor`'s `total`, `smallest` and `largest` work it out.
fn lane(code: i64, item: Item) -> String {
    let (lt, gt) = match item {
        Item::F32 => (
            "(!is_nan(x) && !is_nan(best) && order(x) < order(best)) || (is_nan(best) && !is_nan(x))",
            "!is_nan(best) && (is_nan(x) || order(x) > order(best))",
        ),
        Item::I32 => (
            "bitcast<i32>(x) < bitcast<i32>(best)",
            "bitcast<i32>(x) > bitcast<i32>(best)",
        ),
        Item::U32 => ("x < best", "x > best"),
    };
    let (start, step) = match (code, item) {
        (10, Item::I32) => (
            "0u",
            "best = bitcast<u32>(add_i(bitcast<i32>(best), bitcast<i32>(x)));".to_string(),
        ),
        (10, _) => ("0u", "best = add_u(best, x);".to_string()),
        (11, _) => ("x0[base]", format!("if ({lt}) {{ best = x; }}")),
        _ => ("x0[base]", format!("if ({gt}) {{ best = x; }}")),
    };
    format!(
        "{LANE_AT}    var best = {start};
    for (var j = 0u; j < len; j = j + 1u) {{
        let x = x0[base + j * inner];
        {step}
    }}
    out[i] = best;
"
    )
}

/// Lane `i`'s `Float32`s added exactly into its parts at `out[i *
/// LANE_WORDS]`, as `FLOAT_ADD` of `compiler/backend/wgsl/src/grouped.rs`
/// adds one into a key's slot, without atomics: the lane is this
/// thread's alone.
fn lane_parts() -> String {
    format!(
        "{LANE_AT}    let flags = i * {LANE_WORDS}u;
    for (var j = 0u; j < len; j = j + 1u) {{
        let b = x0[base + j * inner];
        let e = (b >> 23u) & 0xffu;
        let m = b & 0x7fffffu;
        if (e == 0xffu) {{
            if (m != 0u) {{ out[flags] |= 1u; }} else if ((b >> 31u) != 0u) {{ out[flags] |= 4u; }} else {{ out[flags] |= 2u; }}
            continue;
        }}
        if (b != 0x80000000u) {{ out[flags] |= 8u; }}
        if ((b & 0x7fffffffu) == 0u) {{ continue; }}
        var mant = m;
        var p = 0u;
        if (e != 0u) {{ mant = m | 0x800000u; p = e - 1u; }}
        let off = p % 16u;
        let place = flags + 1u + select(0u, 36u, (b >> 31u) != 0u) + 2u * (p / 16u);
        add64(place, (mant << off) & 0xffffu);
        add64(place + 2u, (mant >> (16u - off)) & 0xffffu);
        if (off != 0u) {{ add64(place + 4u, mant >> (32u - off)); }}
    }}
"
    )
}

/// Item `i` of the transpose: `b * plane + j * rows + r` takes item `b *
/// plane + r * cols + j`.
const TRANSPOSE: &str = "    let rows = plan(1u);
    let cols = plan(2u);
    let plane = rows * cols;
    let r = i % plane;
    out[i] = x0[(i / plane) * plane + (r % rows) * cols + r / rows];
";

#[cfg(test)]
#[path = "tests_tensor.rs"]
mod tests;
