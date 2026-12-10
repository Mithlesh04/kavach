// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of grouping and tables on the GPU (spec 15.5): a sum per
//! key and `filter` of records, written from whole programs and checked
//! as WGSL by `naga`.

use kavach_kir::{ExprKind, RtOp, walk};

/// The kernel texts of `op` in `src`, empty ones too.
fn kernels(src: &str, op: RtOp) -> Vec<String> {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut texts = Vec::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(o, args) = &e.kind
                && *o == op
                && let ExprKind::Str(s) = &args[2].kind
            {
                texts.push(s.clone());
            }
            false
        });
    }
    texts
}

/// Where kernel `text` reads its one captured `Int32`, and its table's
/// size, in `info`.
fn places(text: &str) -> (u32, u32) {
    let after = |from: &str, to: &str| -> u32 {
        let at = text.find(from).expect(from) + from.len();
        text[at..at + text[at..].find(to).expect(to)]
            .parse()
            .expect("a number")
    };
    (
        after("= bitcast<i32>(info[", "u]"),
        after("kslot(kw, info[", "u]"),
    )
}

const HITS: &str = "type Hit {
    sensor: UInt32
    energy: Int32
    weight: Float32
    on: Bool
}

fn main() {
    const hits = [Hit(sensor: 3, energy: -2, weight: 0.5, on: true)]
    // Worked out while running, so the lambdas capture it.
    const limit = Int32(hits.len())
    print(hits.group_by(.sensor).map_values(g => g.sum(.energy)))
    print(hits.group_by(h => h.energy > limit).map_values(g => g.sum(h => h.weight)))
    print(hits.group_by(.on).map_values(g => g.sum(.sensor)))
    print(hits.filter(.energy > limit))
    print(hits.filter(h => h.on and h.weight > 0.25))
}
";

#[test]
fn sums_per_key_are_valid_kernels() {
    let texts = kernels(HITS, RtOp::GpuGroupSum);
    assert_eq!(texts.len(), 3);
    for (text, words) in texts.iter().zip(["6", "75", "6"]) {
        assert!(text.contains(&format!("\n// slots {words}\n")), "{text}");
        assert_eq!(crate::validate::refused(text), None, "{text}");
    }
    // The captured limit is read from `info`, and the table's size
    // follows every captured value.
    let (cap, size) = places(&texts[1]);
    assert!(cap < size, "{}", texts[1]);
}

#[test]
fn filters_of_records_give_places() {
    let texts = kernels(HITS, RtOp::GpuFilter);
    assert_eq!(texts.len(), 2);
    for text in &texts {
        assert!(text.contains("\n// places\n"), "{text}");
        assert!(text.contains("+ kept[t] - 1u] = i;"), "{text}");
        assert_eq!(crate::validate::refused(text), None, "{text}");
    }
}

#[test]
fn keys_the_table_cannot_hold_stay_on_the_cpu() {
    // A `Float32` key fits; a sum of `Int`s is the CPU's loop alone.
    let src = "type P {\n    x: Float32\n    n: Int32\n}\n\nfn main() {\n    const ps = [P(x: 1.0, n: 2)]\n    print(ps.group_by(.x).map_values(g => g.sum(.n)))\n    print(ps.group_by(.n).map_values(g => g.sum(p => Int(p.n))))\n}\n";
    let sums = kernels(src, RtOp::GpuGroupSum);
    assert_eq!(sums.len(), 1);
    assert!(
        sums[0].contains("\n// slots 7\n// float keys\n"),
        "{}",
        sums[0]
    );
}

const KEYED: &str = "use std.table

type Hit {
    sensor: UInt32
    energy: Int32
    weight: Float32
}

fn main() {
    const hits = [Hit(sensor: 3, energy: -2, weight: 0.5)]
    const limit = Int32(hits.len())
    print(hits.count_by(.sensor))
    print(hits.group_by(.weight).map_values(g => g.len()))
    print(hits.group_by(.sensor).map_values(g => g.count(h => h.energy > limit)))
    print(hits.unique_by(.weight))
    print(hits.map(h => h.energy).unique())
    print(table.of(hits).unique_by(.sensor).len())
    print(hits.count_by(h => 1))
}
";

#[test]
fn counts_and_first_rows_are_valid_kernels() {
    let counts = kernels(KEYED, RtOp::GpuGroupCount);
    // `count_by` of an `Int` key (`1`) has no kernel: the CPU does it.
    assert_eq!(counts.iter().filter(|t| t.is_empty()).count(), 1);
    let firsts = kernels(KEYED, RtOp::GpuUnique);
    assert_eq!(firsts.len(), 3);
    for text in counts.iter().chain(&firsts).filter(|t| !t.is_empty()) {
        assert_eq!(crate::validate::refused(text), None, "{text}");
    }
    let slots = |t: &String| {
        t.lines()
            .find(|l| l.starts_with("// slots"))
            .map(str::to_string)
    };
    let words: Vec<_> = counts.iter().filter_map(slots).collect();
    assert_eq!(words, ["// slots 4", "// slots 5", "// slots 4"]);
    assert!(counts[1].contains("// float keys") && counts[2].contains("if (v) {"));
    let words: Vec<_> = firsts.iter().filter_map(slots).collect();
    assert_eq!(words, ["// slots 3", "// slots 2", "// slots 2"]);
}

/// `count_by` of `Float32` keys runs on the GPU, when there is one:
/// `0.0` and `-0.0` share a slot, which keeps where the first `-0.0` is.
#[test]
fn float_keys_share_a_slot_for_both_zeros() {
    if !kavach_runtime_gpu::available() {
        return;
    }
    let src = "fn main() {\n    const xs: [Float32] = [0.5]\n    print(xs.count_by(x => x))\n}\n";
    let text = &kernels(src, RtOp::GpuGroupCount)[0];
    let xs = [0.0f32, 0.5, -0.0, 0.5, -0.0];
    let bytes: Vec<u8> = xs.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect();
    let items = kavach_runtime_gpu::Items::Bytes(&bytes);
    let table = kavach_runtime_gpu::sums_per_key(text, items, (xs.len(), 1), &[]).expect("run");
    let slots = table.as_chunks::<5>().0.iter();
    let mut used: Vec<&[u32; 5]> = slots.filter(|s| s[0] != 0).collect();
    used.sort_by_key(|s| !s[1]);
    // Zero: first at 0, a count of 3, the first `-0.0` at 2.
    assert_eq!(*used[0], [1, !0, 3, 0, !2]);
    assert_eq!(*used[1], [0.5f32.to_bits() + 1, !1, 2, 0, 0]);
}

#[test]
fn a_tables_filter_and_sums_run_through_its_rows() {
    let src = "use std.table\n\ntype Hit {\n    sensor: UInt32\n    energy: Int32\n}\n\nfn main() {\n    const t = table.of([Hit(sensor: 1, energy: 5)])\n    print(t.filter(.energy > 2).len())\n    print(t.group_by(.sensor).map_values(g => g.sum(.energy)))\n}\n";
    let filters = kernels(src, RtOp::GpuFilter);
    assert!(
        filters.iter().any(|t| t.contains("// places")),
        "{filters:?}"
    );
    let sums = kernels(src, RtOp::GpuGroupSum);
    assert_eq!(sums.len(), 1);
    assert_eq!(crate::validate::refused(&sums[0]), None, "{}", sums[0]);
}

/// The sums per key of `HITS` run on the GPU, when there is one: each
/// key's slot holds its first place and its exact parts.
#[test]
fn sums_per_key_run_on_the_gpu() {
    if !kavach_runtime_gpu::available() {
        return;
    }
    let texts = kernels(HITS, RtOp::GpuGroupSum);
    // Hits as (sensor, energy, weight, on), four words each.
    let hits = [
        (3u32, -2i32, 0.5f32),
        (5, 7, 0.25),
        (3, 10, -0.0),
        (u32::MAX, 1, 1.5),
        (5, -1, -0.75),
    ];
    let bytes: Vec<u8> = (hits.iter())
        .flat_map(|(s, e, w)| [*s, *e as u32, w.to_bits(), 1])
        .flat_map(u32::to_le_bytes)
        .collect();
    let run = |text: &str, captures: &[u32]| {
        let items = kavach_runtime_gpu::Items::Bytes(&bytes);
        kavach_runtime_gpu::sums_per_key(text, items, (hits.len(), 4), captures).expect("run")
    };
    // Each used slot: (first place, key, the rest of its words).
    let used = |table: &[u32], stride: usize| {
        let mut found: Vec<(u32, u32, Vec<u32>)> = (table.chunks_exact(stride).enumerate())
            .filter(|(_, s)| s[0] != 0)
            .map(|(k, s)| {
                (
                    !s[1],
                    if k == 0 { u32::MAX } else { s[0] - 1 },
                    s[2..].to_vec(),
                )
            })
            .collect();
        found.sort();
        found
    };
    let energy = used(&run(&texts[0], &[]), 6);
    assert_eq!(
        energy,
        vec![
            (0, 3, vec![10, 0, 2, 0]),
            (1, 5, vec![7, 0, 1, 0]),
            (3, u32::MAX, vec![1, 0, 0, 0]),
        ]
    );
    // Keyed by `energy > 1`: false first (place 0), then true (place 1).
    let (cap, size) = places(&texts[1]);
    let mut captures = vec![0u32; size as usize - 1];
    captures[cap as usize - 1] = 1;
    let weights = used(&run(&texts[1], &captures), 75);
    let value = |w: &[u32]| {
        let part = |at: usize| -> f64 {
            (0..18)
                .map(|k| f64::from(w[at + 2 * k]) * 2f64.powi(16 * k as i32 - 149))
                .sum()
        };
        part(1) - part(37)
    };
    assert_eq!(weights.len(), 2);
    assert_eq!((weights[0].0, weights[0].1), (0, 0));
    assert_eq!(value(&weights[0].2), 0.5 + 1.5 - 0.75);
    assert_eq!((weights[1].0, weights[1].1), (1, 1));
    assert_eq!(value(&weights[1].2), 0.25);
    // Values other than `-0.0` were seen in both.
    assert!(weights.iter().all(|w| w.2[0] == 8));
}
