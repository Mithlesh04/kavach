// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.random`'s keys in WGSL (spec 14.15, decision 0181): Threefry-2x32
//! with 20 rounds, the `Float32` uniform, and the `Float32` normal from
//! its frozen table, read from `stdlib/random/quantile.kav`. A `gpu fn`
//! may call `fold`, `uniform` and `normal` on a key; `std.tensor` calls
//! `std.random`'s `word` and `normal_of_word`, `gpu fn`s whose CPU bodies
//! a kernel can't hold. Each is written here as WGSL with only whole
//! numbers' exact steps and `+` and `*` on floats, each rounded on its
//! own, so the GPU's bits are the CPU's. Each helper is written once into a kernel, at its first use.

use crate::expr::{Body, Writer};
use kavach_kir::{Expr, FuncId, Program, Type};

/// The source holding the table, as the driver embeds it.
const QUANTILE: &str = include_str!("../../../../stdlib/random/quantile.kav");

/// Where the table starts in `QUANTILE`.
const TABLE: &str = "const table: [Float32] = [";

/// The rotations of Threefry-2x32's rounds.
const TURNS: [u32; 8] = [13, 15, 26, 6, 17, 29, 16, 24];

/// Whether function `fid` is one of `std.random`'s that the GPU has its
/// own code for (`compiler/lower/src/lower_fn.rs` names them so).
pub(crate) fn is_random(program: &Program, fid: FuncId) -> bool {
    (program.functions.get(fid as usize)).is_some_and(|f| f.name.starts_with("std.random "))
}

/// The table's numbers, in order: 256 quantiles, then five coefficients
/// for each of 184 segments.
pub(crate) fn table() -> Option<Vec<f32>> {
    let start = QUANTILE.find(TABLE)? + TABLE.len();
    let end = start + QUANTILE[start..].find("\n]")?;
    let numbers = QUANTILE[start..end]
        .lines()
        .map(|l| l.split("//").next().unwrap_or_default())
        .flat_map(|l| l.split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty());
    numbers.map(|s| s.parse::<f32>().ok()).collect()
}

/// Threefry-2x32-20 of key `(k0, k1)` and counter `(c0, c1)`, its rounds
/// written out; `u32` adds wrap, as the CPU's do at 32 bits.
fn threefry() -> String {
    let ks = ["k0", "k1", "k2"];
    let mut s = String::from(
        "fn rk_threefry(k0: u32, k1: u32, c0: u32, c1: u32) -> vec2<u32> {\n    let k2 = 0x1bd11bdau ^ k0 ^ k1;\n    var x0 = c0 + k0;\n    var x1 = c1 + k1;\n",
    );
    for r in 0..20 {
        let t = TURNS[r % 8];
        s.push_str(&format!(
            "    x0 = x0 + x1; x1 = ((x1 << {t}u) | (x1 >> {}u)) ^ x0;\n",
            32 - t
        ));
        if r % 4 == 3 {
            let j = r / 4 + 1;
            s.push_str(&format!(
                "    x0 = x0 + {}; x1 = x1 + {} + {j}u;\n",
                ks[j % 3],
                ks[(j + 1) % 3]
            ));
        }
    }
    s.push_str("    return vec2<u32>(x0, x1);\n}\n");
    s
}

/// Word `n` of key `(h, l)`'s numbers: word `n % 2` of Threefry for the
/// counter `(0, n / 2)`.
const WORD: &str = "fn rk_word(h: u32, l: u32, n: u32) -> u32 {
    let r = rk_threefry(h, l, 0u, n >> 1u);
    return select(r.x, r.y, (n & 1u) == 1u);
}
";

/// The `Float32` from 0 up to 1 of word `w`: its top 24 bits times 2^-24.
const UNIFORM: &str = "fn rk_uniform(w: u32) -> f32 {
    return f32(w >> 8u) * 5.9604644775390625e-8f;
}
";

/// The `Float32` normal of word `w`, as `std.random.quantile` reads it.
/// Each product goes through `rk_apart` before its add: a GPU that fuses
/// a multiply with the add after it rounds once where the CPU rounds
/// twice, and gave other last bits for about one draw in sixteen (an
/// NVIDIA GPU, 2026-12-08). `rk_hidden()` (`prelude.rs`) is 0, but the
/// GPU's compiler can't know it, so it must round the product first.
/// `halted` wasn't enough: a compiler that sees nothing set it knows it
/// is false. A draw's shaders have only that (`render.rs`).
const NORMAL: &str = "fn rk_apart(x: f32) -> f32 {
    return bitcast<f32>(bitcast<u32>(x) | rk_hidden());
}
fn rk_normal(w: u32) -> f32 {
    let m = w & 0x7fffffffu;
    var q: f32;
    if (m < 256u) {
        q = RK_TABLE[m];
    } else {
        let h = 31u - countLeadingZeros(m);
        let n = h - 3u;
        let g = (m >> n) & 7u;
        let k = min(n, 24u);
        let t = f32((m >> (n - k)) & ((1u << k) - 1u)) * bitcast<f32>((127u - k) << 23u);
        let at = 256u + ((h - 8u) * 8u + g) * 5u;
        let q3 = rk_apart(RK_TABLE[at + 4u] * t) + RK_TABLE[at + 3u];
        let q2 = rk_apart(q3 * t) + RK_TABLE[at + 2u];
        let q1 = rk_apart(q2 * t) + RK_TABLE[at + 1u];
        q = rk_apart(q1 * t) + RK_TABLE[at];
    }
    return select(q, -q, (w >> 31u) == 1u);
}
";

/// `rk_<name>`, written into the kernel once, with what it needs first.
fn need(w: &mut Writer<'_>, name: &str, key: &str) -> Option<()> {
    if w.out.contains(&format!("fn rk_{name}(")) {
        return Some(());
    }
    let text = match name {
        "threefry" => threefry(),
        "word" => WORD.to_string(),
        "uniform" => UNIFORM.to_string(),
        "normal" => {
            let numbers: Vec<String> = table()?.iter().map(|x| format!("{x:?}f")).collect();
            let table = format!(
                "const RK_TABLE = array<f32, {}>({});\n",
                numbers.len(),
                numbers.join(", ")
            );
            table + NORMAL
        }
        "fold" => format!(
            "fn rk_fold(k: {key}, i: u32) -> {key} {{\n    let r = rk_threefry(k.f0, k.f1, 0x80000001u, i);\n    return {key}(r.x, r.y);\n}}\n"
        ),
        "key_uniform" => format!(
            "fn rk_key_uniform(k: {key}) -> f32 {{\n    return rk_uniform(rk_threefry(k.f0, k.f1, 0u, 0u).x);\n}}\n"
        ),
        "key_normal" => format!(
            "fn rk_key_normal(k: {key}) -> f32 {{\n    return rk_normal(rk_threefry(k.f0, k.f1, 0u, 0u).x);\n}}\n"
        ),
        _ => return None,
    };
    w.out.push_str(&text);
    Some(())
}

impl<'p> Body<'p> {
    /// A call of `std.random`'s function `fid` as the GPU's own code, or
    /// `None` when it has none (a `Float` draw), so the CPU runs the `map`.
    pub(crate) fn random_call(
        &mut self,
        w: &mut Writer<'p>,
        fid: FuncId,
        args: &[Expr],
        ret: Type,
    ) -> Option<String> {
        let name = w.program().functions.get(fid as usize)?.name.clone();
        let method = name.strip_prefix("std.random ")?;
        let types: Vec<Type> = args.iter().map(|a| a.ty).collect();
        let key = match types.first() {
            Some(t @ Type::Ref(_)) => w.name_of(*t)?,
            _ => String::new(),
        };
        let uses: &[&str] = match (method, &types[..], ret) {
            ("word", [Type::U32, Type::U32, Type::U32], Type::U32) => &["threefry", "word"],
            ("normal_of_word", [Type::U32], Type::F32) => &["normal"],
            ("Key.fold", [Type::Ref(_), Type::U32], _) => &["threefry", "fold"],
            ("Key.uniform", [Type::Ref(_)], Type::F32) => &["threefry", "uniform", "key_uniform"],
            ("Key.normal", [Type::Ref(_)], Type::F32) => &["threefry", "normal", "key_normal"],
            _ => return None,
        };
        for u in uses {
            need(w, u, &key)?;
        }
        let call = format!("rk_{}", uses[uses.len() - 1]);
        let mut values = Vec::new();
        for a in args {
            values.push(self.expr(w, a)?);
        }
        Some(format!("{call}({})", values.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use kavach_kir::{ExprKind, RtOp, walk};

    /// Every `map` kernel the program `src` has, those whose list stays
    /// on the GPU too, empty ones left out.
    fn kernels(src: &str) -> Vec<String> {
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        let mut program = kavach_lower::lower(&c).expect("lowered");
        crate::attach(&mut program);
        let mut texts = Vec::new();
        for f in &program.functions {
            walk::any_in_block(&f.body, &mut |e| {
                if let ExprKind::Rt(RtOp::GpuMap | RtOp::GpuMapStay, args) = &e.kind
                    && let ExprKind::Str(s) = &args[2].kind
                    && !s.is_empty()
                {
                    texts.push(s.clone());
                }
                false
            });
        }
        texts
    }

    /// A `gpu fn` folding a key and drawing from it gets a kernel, with
    /// Threefry, the table and the key's helpers written once each.
    #[test]
    fn a_gpu_fn_draws_from_a_key_on_the_gpu() {
        let src = "use std.random
use std.random.{Key}

gpu fn noise(i: UInt32, high: UInt32, low: UInt32) -> Float32 {
    const k = Key(high: high, low: low).fold(i)
    k.uniform<Float32>() + k.normal<Float32>()
}

fn main() {
    const key = random.key(3)
    const (high, low) = (key.high, key.low)
    print((UInt32(0)..UInt32(10)).map(i => noise(i, high, low)))
}
";
        let texts = kernels(src);
        assert_eq!(texts.len(), 1, "{texts:?}");
        let text = &texts[0];
        for name in [
            "threefry",
            "fold",
            "uniform",
            "key_uniform",
            "normal",
            "key_normal",
        ] {
            assert_eq!(
                text.matches(&format!("fn rk_{name}(")).count(),
                1,
                "{name}: {text}"
            );
        }
        assert_eq!(
            text.matches("const RK_TABLE = array<f32, 1176>(").count(),
            1
        );
        assert_eq!(text.matches(" = ((x1 << ").count(), 20, "{text}");
        assert!(text.contains(crate::LOOPS_END), "{text}");
    }

    /// `std.random.quantile.normal_of_word`, mapped over words, is the
    /// GPU's own normal.
    #[test]
    fn the_normal_of_words_is_mapped_on_the_gpu() {
        let src = "use std.random.quantile.{normal_of_word}

fn main() {
    let ws: [UInt32] = [1, 2]
    print(ws.map(normal_of_word))
    print(ws.map(w => normal_of_word(w)))
}
";
        let texts = kernels(src);
        assert_eq!(texts.len(), 2, "{texts:?}");
        assert!(texts.iter().all(|t| t.contains("rk_normal(")), "{texts:?}");
    }

    /// `tensor.random_from` and `tensor.normal_from` of `Float32` make
    /// their numbers with a kernel.
    #[test]
    fn keyed_float32_tensors_are_made_on_the_gpu() {
        let made = |call: &str| {
            kernels(&format!(
                "use std.random
use std.tensor

fn main() {{
    const t = try {call}
    print(t.items.len())
}}
"
            ))
        };
        let uniform = made("tensor.random_from<Float32>(random.key(1), [8])");
        assert!(
            uniform.iter().any(|t| t.contains("rk_word(")),
            "{uniform:?}"
        );
        let normal = made("tensor.normal_from<Float32>(random.key(1), [8])");
        let both = |t: &String| t.contains("rk_normal(") && t.contains("rk_word(");
        assert!(normal.iter().any(both), "{normal:?}");
    }

    /// The table holds 256 quantiles and 23 octaves of 8 segments of 5
    /// coefficients, each read as Kavach reads it: as a `Float`, then
    /// rounded to a `Float32`.
    #[test]
    fn the_table_is_whole_and_read_as_kavach_reads_it() {
        let table = super::table().expect("the table reads");
        assert_eq!(table.len(), 256 + 23 * 8 * 5);
        let start = super::QUANTILE.find(super::TABLE).unwrap();
        let text = &super::QUANTILE[start..];
        let words = text
            .split([',', '[', ']', '\n', ' '])
            .filter(|s| s.parse::<f64>().is_ok());
        for (x, word) in table.iter().zip(words) {
            assert_eq!(
                x.to_bits(),
                (word.parse::<f64>().unwrap() as f32).to_bits(),
                "{word}"
            );
        }
    }
}
