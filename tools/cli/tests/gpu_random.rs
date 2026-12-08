// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Keyed random numbers on the GPU (spec 14.15, decision 0181): a `gpu
//! fn` calling `fold`, `uniform` and `normal` on a key, the `Float32`
//! normal of every part of its table, and keyed tensors, each with the
//! CPU's bits. Without a GPU the runtime uses the CPU, so these pass
//! either way.

use std::process::Command;

/// Each draw made by a `map` compared with the same draw called on the
/// CPU, bit for bit; and keyed tensors' numbers, printed.
const KEYED: &str = "use std.random
use std.random.{Key}
use std.random.quantile.{normal_of_word}
use std.tensor

type Drawn {
    u: Float32
    z: Float32
}

gpu fn drawn(i: UInt32, high: UInt32, low: UInt32) -> Drawn {
    const k = Key(high: high, low: low).fold(i)
    Drawn(u: k.uniform<Float32>(), z: k.normal<Float32>())
}

fn main() ! MemoryError {
    const key = random.key(42)
    const (high, low) = (key.high, key.low)
    const n: UInt32 = 20_000
    const drawn_there = (UInt32(0)..n).map(i => drawn(i, high, low))
    let differ = 0
    for i in 0..Int(n) {
        if drawn(UInt32(i), high, low) != drawn_there[i] {
            differ += 1
        }
    }
    print(`draws: {differ} differ`)
    // Both signs of every number the table holds, and every segment's
    // ends and middle.
    let words: [UInt32] = []
    for m in 0..256 {
        words.push(UInt32(m))
    }
    for h in 8..31 {
        const bits = h - 3
        const k = bits.min(24)
        for g in 0..8 {
            for r in [0, 1 << (k - 1), (1 << k) - 1] {
                for below in [0, (1 << (bits - k)) - 1] {
                    words.push(UInt32((1 << h) + (g << bits) + (r << (bits - k)) + below))
                }
            }
        }
    }
    const both = words.len()
    for i in 0..both {
        words.push(words[i] | 0x80000000)
    }
    const zs = words.map(normal_of_word)
    differ = 0
    for i in 0..words.len() {
        if Float(zs[i]).bits() != Float(normal_of_word(words[i])).bits() {
            differ += 1
        }
    }
    print(`table: {differ} of {words.len()} differ`)
    const t = try tensor.random_from<Float32>(key, [50_000])
    const z = try tensor.normal_from<Float32>(key.fold(1), [50_000], mean: 1.0, std: 2.0)
    print(`{t.items[0]} {t.items[49_999]} {t.items.sum(x => x)}`)
    print(`{z.items[0]} {z.items[49_999]} {z.items.sum(x => x)}`)
}
";

fn run(src: &str, name: &str, native: bool, mode: &str) -> (String, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-random-{name}-{}", std::process::id()));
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
    (text(&out.stdout), text(&out.stderr))
}

#[test]
fn keyed_numbers_on_the_gpu_have_the_cpus_bits() {
    let (cpu, err) = run(KEYED, "i", false, "off");
    assert!(
        cpu.starts_with("draws: 0 differ\ntable: 0 of 2720 differ\n"),
        "{cpu}{err}"
    );
    for mode in ["on", "off"] {
        let (got, err) = run(KEYED, mode, true, mode);
        assert_eq!(got, cpu, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "{err}");
    }
}
