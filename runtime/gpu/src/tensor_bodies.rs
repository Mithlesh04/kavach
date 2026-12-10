// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The bodies of `tensor.rs`'s kernels: what thread `i` works out, from
//! the lists `x0`, `x1`, `x2` into `out`, with `tensor.rs`'s helpers.

use super::{Item, LANE_WORDS};

/// The result `a op b` of `+ - * / %`, from words `wa` and `wb`, as a word.
pub(super) fn binary(code: i64, item: Item) -> String {
    let op = ["+", "-", "*", "/", "%"][(code - 1) as usize];
    let name = ["add", "sub", "mul", "div", "rem"][(code - 1) as usize];
    match item {
        Item::F32 => format!("bitcast<u32>(bitcast<f32>(wa) {op} bitcast<f32>(wb))"),
        Item::I32 => format!("bitcast<u32>({name}_i(bitcast<i32>(wa), bitcast<i32>(wb)))"),
        _ => format!("{name}_u(wa, wb)"),
    }
}

/// A comparison of words `wa` and `wb` as a `Bool`'s word, 1 or 0: by
/// their bits for `Float32`s, so `NaN` compares as on the CPU (1.8).
pub(super) fn compare(code: i64, item: Item) -> String {
    let test = match (item, code) {
        (Item::F32, 40) => "lt_f(wa, wb)".to_string(),
        (Item::F32, 41) => "lt_f(wa, wb) || eq_f(wa, wb)".to_string(),
        (Item::F32, 42) => "lt_f(wb, wa)".to_string(),
        (Item::F32, 43) => "lt_f(wb, wa) || eq_f(wa, wb)".to_string(),
        (Item::F32, 44) => "eq_f(wa, wb)".to_string(),
        (Item::F32, _) => "!eq_f(wa, wb)".to_string(),
        (_, 44) => "wa == wb".to_string(),
        (_, 45) => "wa != wb".to_string(),
        (Item::I32, _) => format!(
            "bitcast<i32>(wa) {} bitcast<i32>(wb)",
            ["<", "<=", ">", ">="][(code - 40) as usize]
        ),
        _ => format!("wa {} wb", ["<", "<=", ">", ">="][(code - 40) as usize]),
    };
    format!("select(0u, 1u, {test})")
}

/// `&` and `|` of words `wa` and `wb`, or `~` of `x0[i]`: a `Bool`'s one
/// bit turned, a whole number's every bit.
pub(super) fn bits(code: i64, item: Item) -> String {
    match (code, item) {
        (46, _) => "wa & wb".to_string(),
        (47, _) => "wa | wb".to_string(),
        (_, Item::Bool) => "x0[i] ^ 1u".to_string(),
        _ => "~x0[i]".to_string(),
    }
}

/// Item `i` of a result item by item: each operand's place worked out
/// from `i`, the last dimension first, by its steps; `wa`, `wb` and `wc`
/// its operands' words.
pub(super) fn each(reads: usize, value: &str) -> String {
    let names = ["ia", "ib", "ic"];
    let mut text = "    let d = plan(0u);\n    var r = i;\n".to_string();
    for name in &names[..reads] {
        text.push_str(&format!("    var {name} = 0u;\n"));
    }
    text.push_str(
        "    for (var k = d; k > 0u; k = k - 1u) {\n\
         \x20       let s = plan(k);\n\
         \x20       let c = r % s;\n\
         \x20       r = r / s;\n",
    );
    for (k, name) in names[..reads].iter().enumerate() {
        text.push_str(&format!(
            "        {name} = {name} + c * plan({}u * d + k);\n",
            k + 1
        ));
    }
    text.push_str("    }\n");
    for (k, name) in names[..reads].iter().enumerate() {
        let w = ["wa", "wb", "wc"][k];
        text.push_str(&format!("    let {w} = x{k}[{name}];\n"));
    }
    text.push_str(&format!("    out[i] = {value};\n"));
    text
}

/// `-x0[i]` as a word: a float's sign turned, as the CPU's `-` turns it.
pub(super) fn negated(item: Item) -> &'static str {
    match item {
        Item::F32 => "x0[i] ^ 0x80000000u",
        Item::I32 => "bitcast<u32>(sub_i(0, bitcast<i32>(x0[i])))",
        _ => "sub_u(0u, x0[i])",
    }
}

/// `x0[i]` limited to `x1[0]..=x1[1]`, as a number's `clamp`: a `NaN`
/// limit gives itself, a `NaN` number stays.
pub(super) fn clamp(item: Item) -> String {
    let (below, above) = match item {
        Item::F32 => ("lt_f(x, lo)", "lt_f(hi, x)"),
        Item::I32 => (
            "bitcast<i32>(x) < bitcast<i32>(lo)",
            "bitcast<i32>(x) > bitcast<i32>(hi)",
        ),
        _ => ("x < lo", "x > hi"),
    };
    let nan = if item == Item::F32 {
        "    if (is_nan(lo)) { v = lo; } else if (is_nan(hi)) { v = hi; } else "
    } else {
        "    "
    };
    format!(
        "    let x = x0[i];
    let lo = x1[0];
    let hi = x1[1];
    var v = x;
{nan}if ({below}) {{ v = lo; }} else if ({above}) {{ v = hi; }}
    out[i] = v;
"
    )
}

/// `x0[i]` converted from `from` to `to`, as `U(x)` converts one (2.1):
/// a float's fraction cut off, and a number the type can't hold stops the
/// kernel, so the CPU panics. Whole numbers become the nearest float.
pub(super) fn converted(from: Item, to: Item) -> String {
    let (fits, value) = match (from, to) {
        (Item::I32, Item::F32) => (
            "true",
            "select(f32_of_u(b), f32_of_u(bitcast<u32>(-bitcast<i32>(b))) ^ 0x80000000u, bitcast<i32>(b) < 0)",
        ),
        (Item::U32, Item::F32) => ("true", "f32_of_u(b)"),
        // Below 2^31 in size, or exactly -2^31.
        (Item::F32, Item::I32) => (
            "(b & 0x7fffffffu) < 0x4f000000u || b == 0xcf000000u",
            "bitcast<u32>(i32(bitcast<f32>(b)))",
        ),
        // From 0 up to below 2^32; the CPU decides `-0.5` and `-0.0`.
        (Item::F32, Item::U32) => ("b < 0x4f800000u", "u32(bitcast<f32>(b))"),
        (Item::I32, Item::U32) => ("(b >> 31u) == 0u", "b"),
        (Item::U32, Item::I32) => ("b < 0x80000000u", "b"),
        _ => ("true", "b"),
    };
    format!("    let b = x0[i];\n    if (!({fits})) {{ halt(); return; }}\n    out[i] = {value};\n")
}

/// Item `i` of `a @ b`: row `i / p`, column `i % p`, its products added
/// in order from `k` = 0, as `runtime/matrix`'s exact product does.
pub(super) fn product(item: Item) -> String {
    let step = match item {
        Item::F32 => "bitcast<u32>(bitcast<f32>(acc) + bitcast<f32>(wa) * bitcast<f32>(wb))",
        Item::I32 => {
            "bitcast<u32>(add_i(bitcast<i32>(acc), mul_i(bitcast<i32>(wa), bitcast<i32>(wb))))"
        }
        _ => "add_u(acc, mul_u(wa, wb))",
    };
    format!(
        "    let inner = plan(1u);
    let p = plan(2u);
    let row = i / p;
    let col = i % p;
    var acc = 0u;
    for (var k = 0u; k < inner; k = k + 1u) {{
        let wa = x0[row * inner + k];
        let wb = x1[k * p + col];
        acc = {step};
    }}
    out[i] = acc;
"
    )
}

/// The first place and step of lane `i`, along the axis.
pub(super) fn lane_at() -> &'static str {
    "    let len = plan(1u);
    let inner = plan(2u);
    let base = (i / inner) * len * inner + i % inner;
"
}

/// Lane `i`'s `sum`, `min` or `max` of whole numbers or floats, in
/// order, as `std.tensor`'s `total`, `smallest` and `largest` work it
/// out; `argmin` and `argmax` give the first such number's place, as an
/// `Int`'s two words.
pub(super) fn lane(code: i64, item: Item) -> String {
    let (lt, gt) = match item {
        Item::F32 => (
            "(!is_nan(x) && !is_nan(best) && order(x) < order(best)) || (is_nan(best) && !is_nan(x))",
            "!is_nan(best) && (is_nan(x) || order(x) > order(best))",
        ),
        Item::I32 => (
            "bitcast<i32>(x) < bitcast<i32>(best)",
            "bitcast<i32>(x) > bitcast<i32>(best)",
        ),
        _ => ("x < best", "x > best"),
    };
    let (start, step) = match (code, item) {
        (10, Item::I32) => (
            "0u",
            "best = bitcast<u32>(add_i(bitcast<i32>(best), bitcast<i32>(x)));".to_string(),
        ),
        (10, _) => ("0u", "best = add_u(best, x);".to_string()),
        (11 | 15, _) => ("x0[base]", format!("if ({lt}) {{ best = x; place = j; }}")),
        _ => ("x0[base]", format!("if ({gt}) {{ best = x; place = j; }}")),
    };
    let end = match code {
        15 | 16 => "    out[2u * i] = place;\n    out[2u * i + 1u] = 0u;\n",
        _ => "    out[i] = best;\n",
    };
    format!(
        "    var best = {start};
    var place = 0u;
    for (var j = 0u; j < len; j = j + 1u) {{
        let x = x0[base + j * inner];
        {step}
    }}
{end}"
    )
}

/// Lane `i`'s `Float32`s added exactly into its parts at `out[i *
/// LANE_WORDS]`, as `FLOAT_ADD` of `compiler/backend/wgsl/src/grouped.rs`
/// adds one into a key's slot, without atomics: the lane is this
/// thread's alone. With `squares`, each number is first `(x - m) * (x -
/// m)`, `m` the lane's mean in `x1`, as the CPU's variance works it out.
pub(super) fn lane_parts(squares: bool) -> String {
    let read = match squares {
        true => {
            "let b = bitcast<u32>((bitcast<f32>(x0[base + j * inner]) - mu) * (bitcast<f32>(x0[base + j * inner]) - mu));"
        }
        false => "let b = x0[base + j * inner];",
    };
    let mean = if squares {
        "    let mu = bitcast<f32>(x1[i]);\n"
    } else {
        ""
    };
    format!(
        "{mean}    let flags = i * {LANE_WORDS}u;
    for (var j = 0u; j < len; j = j + 1u) {{
        {read}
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
pub(super) const TRANSPOSE: &str = "    let rows = plan(1u);
    let cols = plan(2u);
    let plane = rows * cols;
    let r = i % plane;
    out[i] = x0[(i / plane) * plane + (r % rows) * cols + r / rows];
";
