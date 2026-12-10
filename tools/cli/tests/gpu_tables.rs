// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Grouping and tables on the GPU (spec 15.5), in native code: sums and
//! counts per key, `count_by`, `unique`, `unique_by` and `filter` of
//! records, on lists and tables, forced on with `KAVACH_GPU=on` and
//! compared with the interpreter's CPU. They need a GPU, a software one
//! will do: GPU work that goes to the CPU fails them (`common/gpu.rs`).

#[path = "common/gpu.rs"]
mod reached;

use std::process::Command;

/// Sums per key of whole numbers and of `Float32`s, by `UInt32`, `Int32`
/// and `Bool` keys (the largest `UInt32` too), `-0.0`, a sum whose part
/// above zero leaves `Int32` though no running sum does, and `filter` of
/// records on a list and on a table.
const HITS: &str = "use std.table

type Hit {
    sensor: UInt32
    energy: Int32
    weight: Float32
}

fn main() {
    let hits: [Hit] = []
    for i in 0..5000 {
        const s = UInt32(i * 7 % 13)
        hits.push(Hit(sensor: s, energy: Int32(i % 101) - 50, weight: Float32(i % 17) * 0.1 - 0.8))
    }
    hits.push(Hit(sensor: 4294967295, energy: 7, weight: -0.0))
    print(hits.group_by(.sensor).map_values(g => g.sum(.energy)))
    print(hits.group_by(.sensor).map_values(g => g.sum(.weight)))
    const limit: Int32 = 0
    print(hits.group_by(h => h.energy > limit).map_values(g => g.sum(h => h.weight * 2.0)))
    print(hits.group_by(.energy).map_values(g => g.sum(h => h.sensor % 5)).len())
    const big = hits.filter(h => h.energy > 40 and h.weight > 0.0)
    print(`{big.len()} {big[0]} {big[#1]}`)
    let swings: [Hit] = []
    for i in 0..400 {
        const e: Int32 = if i % 2 == 0 { 2_000_000_000 } else { -2_000_000_000 }
        swings.push(Hit(sensor: UInt32(i % 2), energy: e, weight: 0.0))
    }
    print(swings.group_by(h => h.sensor < 5).map_values(g => g.sum(.energy)))
    const t = table.of(hits)
    const strong = t.filter(.energy > 45)
    print(`{strong.len()} {strong[0]} {strong[#1]}`)
    print(t.group_by(.sensor).map_values(g => g.sum(.energy)))
}
";

/// `count_by`, `unique`, `unique_by`, and `g.len()` and `g.count(test)`
/// per key, on lists and a table, with keys of `UInt32`, `Int32`,
/// `Bool` and `Float32` (`-0.0` first, then `0.0` first), a sum per
/// `Float32` key, and more keys than the GPU's table holds.
const KEYS: &str = "use std.table

type Hit {
    sensor: UInt32
    energy: Int32
    weight: Float32
}

fn main() {
    let hits: [Hit] = []
    for i in 0..5000 {
        const w: Float32 = if i % 9 == 0 { -0.0 } else { Float32(i % 5) }
        hits.push(Hit(sensor: UInt32(i * 7 % 13), energy: Int32(i % 101) - 50, weight: w))
    }
    hits.push(Hit(sensor: 4294967295, energy: 7, weight: 2.5))
    print(hits.count_by(.sensor))
    print(hits.count_by(.weight))
    print(hits.count_by(h => h.energy > 0))
    print(hits.unique_by(.weight))
    print(hits.unique_by(h => h.energy % 7).len())
    const flipped = hits.map(h => Hit(sensor: h.sensor, energy: h.energy, weight: -h.weight))
    print(flipped.count_by(.weight))
    print(flipped.group_by(.weight).map_values(g => g.sum(.energy)))
    print(hits.map(h => h.energy).unique().len())
    print(hits.map(h => h.weight).unique())
    print(hits.group_by(.sensor).map_values(g => g.len()))
    print(hits.group_by(.weight).map_values(g => g.count(h => h.energy > 40)))
    const t = table.of(hits)
    print(t.count_by(.sensor))
    const firsts = t.unique_by(.sensor)
    print(`{firsts.len()} {firsts[0]} {firsts[#1]}`)
    print(t.group_by(.sensor).map_values(g => g.count(h => h.weight > 1.5)))
    let many: [Int32] = []
    for i in 0..40000 {
        many.push(Int32(i * 3))
    }
    print(many.unique().len())
}
";

/// A sum per key that overflows `Int32` as the CPU adds it.
const OVERFLOWS: &str = "type Hit {
    sensor: UInt32
    energy: Int32
}

fn main() {
    let hits: [Hit] = []
    for i in 0..3300 {
        hits.push(Hit(sensor: UInt32(i % 3), energy: 2_000_000))
    }
    print(hits.group_by(.sensor).map_values(g => g.sum(.energy)))
}
";

fn run(src: &str, name: &str, native: bool, mode: &str) -> (String, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-tables-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    std::fs::write(&file, src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd
        .arg(&file)
        .env("KAVACH_GPU", mode)
        .env("KAVACH_CHECK_LEAKS", "1")
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).to_string();
    (text(&out.stdout), reached::checked(name, text(&out.stderr)))
}

/// The panic message and line, without the file's path.
fn panic_of(err: &str) -> Vec<String> {
    err.lines()
        .filter(|l| l.contains("panic") || l.contains("  at "))
        .map(|l| l.rsplit(['/', '\\']).next().unwrap_or(l).to_string())
        .collect()
}

#[test]
fn sums_per_key_and_filters_give_the_cpus_answers() {
    let (cpu, err) = run(HITS, "hits-i", false, "off");
    assert_eq!(cpu.lines().count(), 8, "{cpu}{err}");
    assert!(cpu.contains("{false: "), "{cpu}");
    for mode in ["on", "", "off"] {
        let (got, err) = run(HITS, &format!("hits-{mode}"), true, mode);
        assert_eq!(got, cpu, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "{err}");
    }
}

#[test]
fn counts_and_first_rows_give_the_cpus_answers() {
    let (cpu, err) = run(KEYS, "keys-i", false, "off");
    assert_eq!(cpu.lines().count(), 15, "{cpu}{err}");
    assert!(cpu.contains("{-0.0: "), "{cpu}");
    for mode in ["on", "", "off"] {
        let (got, err) = run(KEYS, &format!("keys-{mode}"), true, mode);
        assert_eq!(got, cpu, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "{err}");
    }
}

#[test]
fn an_overflowing_sum_per_key_panics_as_on_the_cpu() {
    let (_, cpu) = run(OVERFLOWS, "overflows-i", false, "off");
    assert!(cpu.contains("integer overflow"), "{cpu}");
    let (_, gpu) = run(OVERFLOWS, "overflows-on", true, "on");
    assert_eq!(panic_of(&gpu), panic_of(&cpu));
}
