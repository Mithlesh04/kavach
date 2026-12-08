// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The compiler never panics on hostile input (to-do item 4): any text,
//! however broken, gets error messages, not a crash. Deterministic and
//! seeded, so a failure reproduces; it prints the input that crashed
//! and the seed. `KAVACH_FUZZ_CASES` raises the case count for a long
//! run. `KAVACH_FUZZ_SEED` (a number) is mixed into each test's fixed
//! seed, so long runs try new inputs; unset, the inputs never change.
//! To reproduce a failure, run again with the seed and case count it
//! prints.

use kavach_driver::{Config, Options, compile};

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn cases(default: usize) -> usize {
    std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn extra_seed() -> Option<u64> {
    std::env::var("KAVACH_FUZZ_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
}

/// A test's generator: its fixed seed, mixed with `KAVACH_FUZZ_SEED`
/// when that is set. Never 0, the one state xorshift can't leave.
fn rng(fixed: u64) -> Rng {
    match extra_seed() {
        Some(extra) => Rng((fixed ^ extra.wrapping_mul(0x9E37_79B9_7F4A_7C15)).max(1)),
        None => Rng(fixed),
    }
}

/// How to run the same inputs again.
fn rerun() -> String {
    let seed = extra_seed().map_or("unset".to_string(), |s| s.to_string());
    let cases = std::env::var("KAVACH_FUZZ_CASES").unwrap_or("unset".to_string());
    format!("KAVACH_FUZZ_SEED={seed} KAVACH_FUZZ_CASES={cases}")
}

/// Runs every case with panic printing off, then reports the inputs that
/// crashed. The hook comes back before the report, so the report shows.
fn run(inputs: Vec<String>, f: impl Fn(&str) + std::panic::RefUnwindSafe) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut failed = Vec::new();
    for (i, src) in inputs.iter().enumerate() {
        if std::panic::catch_unwind(|| f(src)).is_err() {
            failed.push(format!("panicked on case {i}:\n{src}"));
        }
    }
    std::panic::set_hook(hook);
    assert!(
        failed.is_empty(),
        "\n{}\n---\nreproduce with {}",
        failed.join("\n---\n"),
        rerun()
    );
}

/// Characters hostile text is made of: syntax, quotes, digits, a few
/// multi-byte ones.
fn soup(rng: &mut Rng, len: usize) -> String {
    const PIECES: &[&str] = &[
        "{", "}", "(", ")", "[", "]", "\"", "\\", "'", "\n", " ", "\t", "fn", "let", "var", "type",
        "if", "else", "for", "while", "match", "try", "catch", "fail", "spawn", "use", "0", "9",
        "_", ".", ",", ":", ";", "=", "=>", "->", "+", "-", "*", "/", "%", "<", ">", "!", "?", "|",
        "&", "a", "x", "é", "💥", "\u{0}", "\r", "//", "/*", "e9", "0x", "1_000", "\"{", "}\"",
        "..", "...",
    ];
    let mut out = String::new();
    while out.len() < len {
        out.push_str(PIECES[rng.below(PIECES.len())]);
    }
    out
}

/// A cut of `s` at a random character boundary at or after `at`.
fn boundary(s: &str, at: usize) -> usize {
    (at..=s.len()).find(|i| s.is_char_boundary(*i)).unwrap()
}

#[test]
fn random_text_never_crashes_the_compiler() {
    let mut rng = rng(0x0005_EED1);
    let inputs: Vec<String> = (0..cases(300))
        .map(|_| {
            let len = rng.below(400);
            soup(&mut rng, len)
        })
        .collect();
    run(inputs, |src| {
        compile(src, "fuzz.kav", Options::default());
    });
}

/// Every conformance test, broken in random ways: truncated at a
/// character, a line removed or doubled, or two programs spliced.
#[test]
fn mutated_programs_never_crash_the_compiler() {
    // The compiler recurses over the program, and some conformance tests
    // nest deeply (300 parentheses): it runs on a stack as deep as the
    // CLI's, not a test thread's 2 MB.
    let deep = std::thread::Builder::new().stack_size(256 * 1024 * 1024);
    deep.spawn(mutated_programs_never_crash_the_compiler_on_a_deep_stack)
        .unwrap()
        .join()
        .unwrap();
}

fn mutated_programs_never_crash_the_compiler_on_a_deep_stack() {
    let mut sources = Vec::new();
    collect(
        std::path::Path::new("../../tests/conformance"),
        &mut sources,
    );
    assert!(sources.len() > 100, "found only {}", sources.len());
    let mut rng = rng(0x0005_EED2);
    let inputs: Vec<String> = (0..cases(300))
        .map(|_| {
            let a = &sources[rng.below(sources.len())];
            match rng.below(4) {
                0 => a[..boundary(a, rng.below(a.len() + 1))].to_string(),
                1 => {
                    let lines: Vec<&str> = a.lines().collect();
                    lines[..rng.below(lines.len() + 1)].join("\n")
                }
                2 => {
                    let lines: Vec<&str> = a.lines().collect();
                    let i = rng.below(lines.len());
                    let mut out = lines.clone();
                    out.insert(i, lines[i]);
                    out.join("\n")
                }
                _ => {
                    let b = &sources[rng.below(sources.len())];
                    let cut = boundary(a, rng.below(a.len() + 1));
                    let cut_b = boundary(b, rng.below(b.len() + 1));
                    format!("{}{}", &a[..cut], &b[cut_b..])
                }
            }
        })
        .collect();
    run(inputs, |src| {
        compile(src, "fuzz.kav", Options::default());
    });
}

#[test]
fn hostile_kavach_toml_never_crashes() {
    let valid = "[package]\nname = \"app\"\nunsafe = true\n\n[limits]\nfn_lines = 40\n\n[log]\nlevel = \"info\"\nmax_bytes = 1000\n\n[log.levels]\n\"a.b\" = \"warn\"\n";
    let mut rng = rng(0x0005_EED3);
    let inputs: Vec<String> = (0..cases(300))
        .map(|_| match rng.below(2) {
            0 => {
                let len = rng.below(200);
                soup(&mut rng, len)
            }
            _ => {
                let cut = boundary(valid, rng.below(valid.len() + 1));
                let len = rng.below(60);
                format!("{}{}", &valid[..cut], soup(&mut rng, len))
            }
        })
        .collect();
    run(inputs, |src| {
        let _ = Config::parse(src);
    });
}

fn collect(dir: &std::path::Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|x| x == "kav")
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            out.push(text);
        }
    }
}
