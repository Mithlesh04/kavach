// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hostile input never crashes the readers in the runtime's core (to-do
//! item 11): base64, `.env` files, compressed data, regular expressions
//! given at run time, time zone names, JSON's dates and text fields. Each
//! answers byte soup and damaged real input with its error, never a
//! panic, a hang or a memory blow-up. Deterministic and seeded, so a
//! failure reproduces; it prints the input that crashed.
//! `KAVACH_FUZZ_CASES` raises the case count for a long run.

use kavach_runtime_core::json::{TextKind, dates, text_tree};
use kavach_runtime_core::seeded::Seeded;
use kavach_runtime_core::{base64, compress, env_file, regex, zones};

fn cases(default: usize) -> usize {
    std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn below(rng: &mut Seeded, n: usize) -> usize {
    (rng.next_u64() % n.max(1) as u64) as usize
}

/// Text made of `pieces`, at most `len` bytes and more.
fn soup(rng: &mut Seeded, pieces: &[&str], len: usize) -> String {
    let want = below(rng, len);
    let mut text = String::new();
    while text.len() < want {
        text.push_str(pieces[below(rng, pieces.len())]);
    }
    text
}

/// `len` random bytes.
fn bytes(rng: &mut Seeded, len: usize) -> Vec<u8> {
    (0..below(rng, len)).map(|_| rng.next_u64() as u8).collect()
}

/// `good` with a few bytes changed, cut short or both.
fn damaged(rng: &mut Seeded, good: &[u8]) -> Vec<u8> {
    let mut out = good.to_vec();
    if !out.is_empty() {
        for _ in 0..1 + below(rng, 6) {
            let at = below(rng, out.len());
            out[at] = rng.next_u64() as u8;
        }
    }
    if below(rng, 4) == 0 {
        out.truncate(below(rng, out.len() + 1));
    }
    out
}

/// Runs every case with panic printing off, then reports the inputs that
/// crashed.
fn run<T: std::fmt::Debug + std::panic::RefUnwindSafe>(
    inputs: Vec<T>,
    f: impl Fn(&T) + std::panic::RefUnwindSafe,
) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut failed = Vec::new();
    for input in &inputs {
        if std::panic::catch_unwind(|| f(input)).is_err() {
            failed.push(format!("panicked on {input:?}"));
        }
    }
    std::panic::set_hook(hook);
    assert!(failed.is_empty(), "\n{}", failed.join("\n"));
}

#[test]
fn hostile_text_never_crashes_base64() {
    const PIECES: &[&str] = &[
        "A", "z", "0", "+", "/", "-", "_", "=", "==", " ", "\n", "é", "QQ",
    ];
    let mut rng = Seeded::new(1);
    let good = base64::encode(b"hostile input, fuzzed", false, true);
    let inputs: Vec<String> = (0..cases(400))
        .map(|i| match i % 2 {
            0 => soup(&mut rng, PIECES, 40),
            _ => String::from_utf8_lossy(&damaged(&mut rng, good.as_bytes())).into_owned(),
        })
        .collect();
    run(inputs, |text| {
        for url in [false, true] {
            if let Ok(data) = base64::decode(text, url) {
                // Decoding is strict: what decodes encodes back the same.
                let padded = text.ends_with('=') || text.len() % 4 == 0;
                assert_eq!(base64::encode(&data, url, padded), *text);
            }
        }
        let _ = base64::from_json(text);
    });
}

#[test]
fn hostile_env_files_never_crash() {
    const PIECES: &[&str] = &[
        "A", "_x", "9", "=", "\"", "'", "\\", "\\n", "#", "export ", " ", "\n", "\r\n", "\u{feff}",
        "é", "$",
    ];
    let mut rng = Seeded::new(2);
    let inputs: Vec<String> = (0..cases(400))
        .map(|_| soup(&mut rng, PIECES, 80))
        .collect();
    run(inputs, |text| {
        if let Ok(vars) = env_file::parse(text, ".env") {
            // What reads writes back and reads the same again.
            assert_eq!(env_file::parse(&env_file::write(&vars), ".env"), Ok(vars));
        }
    });
}

#[test]
fn hostile_data_never_crashes_decompressing() {
    let mut rng = Seeded::new(3);
    let text = "Hostile input, fuzzed. ".repeat(40).into_bytes();
    let formats = [
        compress::GZIP,
        compress::DEFLATE,
        compress::ZSTD,
        compress::BROTLI,
        compress::LZ4,
    ];
    let good: Vec<Vec<u8>> = formats
        .iter()
        .map(|f| compress::encode(&text, *f, 3))
        .collect();
    let inputs: Vec<(usize, Vec<u8>)> = (0..cases(400))
        .map(|i| match i % 3 {
            0 => (i % 5, bytes(&mut rng, 200)),
            _ => (i % 5, damaged(&mut rng, &good[i % 5])),
        })
        .collect();
    run(inputs, |(f, data)| {
        // Never more than `most` bytes, however much the data says.
        if let Ok(out) = compress::decode(data, formats[*f], 2_000) {
            assert!(out.len() <= 2_000);
        }
    });
    // A bomb: a million zeros in a few hundred bytes stays within `most`.
    for f in formats {
        let bomb = compress::encode(&vec![0; 1_000_000], f, 3);
        assert_eq!(
            compress::decode(&bomb, f, 10_000),
            Err(compress::Fail::TooLarge)
        );
    }
}

#[test]
fn hostile_patterns_never_crash_or_hang() {
    const PIECES: &[&str] = &[
        "a", "b", ".", "*", "+", "?", "|", "(", ")", "(?:", "(?=", "(?!", "(?<=", "(?<n>", "[",
        "]", "^", "$", "\\", "\\1", "\\d", "\\w", "\\b", "{", "}", "{2}", "{3,1}", "{1,", ",", "-",
        "é", "\\p{L}", "(?i)", "\\k<n>",
    ];
    let mut rng = Seeded::new(4);
    let inputs: Vec<(String, String)> = (0..cases(400))
        .map(|_| {
            let pattern = soup(&mut rng, PIECES, 30);
            (pattern, soup(&mut rng, &["a", "b", "é", " ", "1"], 40))
        })
        .collect();
    run(inputs, |(pattern, text)| {
        for advanced in [false, true] {
            if let Ok(p) = regex::Pattern::new(pattern, advanced) {
                let _ = p.is_match(text);
                let _ = p.find_all(text);
                let _ = p.captures(text);
                let _ = p.named_captures(text);
                let _ = p.replace(text, "$1${n}$$", true);
                let _ = p.split(text);
            }
        }
    });
}

#[test]
fn hostile_zone_names_never_crash() {
    const PIECES: &[&str] = &[
        "America",
        "/",
        "New_York",
        "..",
        ".",
        "\\",
        "UTC",
        "+05:30",
        "-",
        "\u{0}",
        "Etc/GMT+",
        "1",
        "posixrules",
        "é",
        " ",
        "C:",
        "%",
    ];
    let mut rng = Seeded::new(5);
    let mut inputs: Vec<String> = (0..cases(300))
        .map(|_| soup(&mut rng, PIECES, 30))
        .collect();
    inputs.extend(["../../../etc/passwd", "/etc/passwd", "", "."].map(String::from));
    run(inputs, |name| {
        for ms in [0, i64::MIN, i64::MAX] {
            let _ = zones::offset_seconds(name, ms);
        }
    });
    // A path is not a zone name, however it is written.
    for name in ["../../../etc/passwd", "/etc/passwd", "..", "."] {
        assert_eq!(zones::offset_seconds(name, 0), None, "{name}");
    }
}

#[test]
fn hostile_dates_and_text_fields_never_crash() {
    const PIECES: &[&str] = &[
        "2026",
        "-",
        "+",
        "1",
        "9",
        "0",
        ":",
        "T",
        "Z",
        ".",
        "99999999999",
        "e",
        "-0",
        " ",
        "_",
        "1e",
        "é",
        "24",
        "60",
        "+05:30",
        "P",
        "W",
        "S",
        "0190163d-8694",
    ];
    let mut rng = Seeded::new(6);
    let inputs: Vec<String> = (0..cases(400))
        .map(|_| soup(&mut rng, PIECES, 40))
        .collect();
    run(inputs, |text| {
        for kind in [
            dates::Kind::Date,
            dates::Kind::Time,
            dates::Kind::DateTime,
            dates::Kind::Period,
            dates::Kind::Uuid,
        ] {
            let _ = dates::read(kind, text);
        }
        for kind in [
            TextKind::Whole,
            TextKind::Float,
            TextKind::Decimal,
            TextKind::Bool,
            TextKind::Text,
        ] {
            let _ = text_tree(kind, text);
        }
    });
}

/// Every file and folder in `base` but those in `keep`, sorted.
fn outside(base: &std::path::Path, keep: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut todo = vec![base.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.starts_with(keep) {
                continue;
            }
            if path.is_dir() {
                todo.push(path.clone());
            }
            found.push(path);
        }
    }
    found.sort();
    found
}

/// A path `uses Fs("./data")` allows never writes outside `data`,
/// however it is written: `..`, `.`, separators of both kinds, names
/// with dots and spaces (to-do item 11). Real files, in a temporary
/// folder that is removed afterwards.
#[test]
fn allowed_paths_never_write_outside_their_folder() {
    use kavach_runtime_core::fs_scope::{Scope, inside, resolve};
    let base = std::env::temp_dir().join(format!("kavach-fuzz-scope-{}", std::process::id()));
    let data = base.join("up").join("data");
    std::fs::create_dir_all(data.join("inner")).unwrap();
    std::fs::create_dir_all(base.join("up").join("other")).unwrap();
    let scopes = [Scope::Folder(resolve(data.to_str().unwrap()))];
    // Paths are written as a program writes them; what they reach is
    // checked against the folder's real path.
    let real_data = std::fs::canonicalize(&data).unwrap();
    const PIECES: &[&str] = &[
        "..",
        ".",
        "inner",
        "other",
        "data",
        "up",
        "new",
        "x.txt",
        "...",
        ".. ",
        "..\u{20}.",
        "a.",
        "a ",
        "~",
        "%2e%2e",
        "\u{0}",
    ];
    let before = outside(&base, &data);
    let mut rng = Seeded::new(7);
    let mut allowed = 0;
    for _ in 0..cases(400) {
        let mut path = data.display().to_string();
        for _ in 0..1 + below(&mut rng, 6) {
            path.push(if below(&mut rng, 2) == 0 { '/' } else { '\\' });
            path.push_str(PIECES[below(&mut rng, PIECES.len())]);
        }
        if !inside(&scopes, &path) {
            continue;
        }
        allowed += 1;
        if std::fs::write(&path, b"x").is_ok() {
            let real = std::fs::canonicalize(&path).unwrap();
            assert!(
                real.starts_with(&real_data),
                "{path} wrote {}",
                real.display()
            );
        }
        let _ = std::fs::create_dir(&path);
    }
    let after = outside(&base, &data);
    std::fs::remove_dir_all(&base).unwrap();
    assert_eq!(after, before, "written outside");
    assert!(allowed > 50, "only {allowed} paths allowed");
}
