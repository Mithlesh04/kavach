// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every program and library `kavach build` writes has a symbol file
//! beside it, which profilers and debuggers read (spec 10.5, decision
//! 0213): `fib.debug` on Linux, `fib.pdb` on Windows. On Linux, binutils'
//! `addr2line` reads the function and line of the program's code through
//! the program itself, which links to the file; on Windows, the program
//! names its PDB, and the PDB names the function and the source file.

use std::path::Path;
use std::process::Command;

/// `fib` calls itself, so LLVM keeps it a function of its own.
const PROGRAM: &str = "fn fib(n: Int) -> Int {
    if n < 2 {
        return n
    }
    fib(n - 1) + fib(n - 2)
}

fn main() {
    print(fib(20))
}
";

const LIBRARY: &str = "pub(out) fn area(width: Float, height: Float) -> Float {
    width * height
}
";

fn kavach(dir: &Path, backend: &str, args: &[&str]) {
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env("KAVACH_BACKEND", backend)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{backend} {args:?}: {said}");
}

#[test]
fn built_programs_have_their_symbols_beside_them() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-symbols-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let library = dir.join("library");
    std::fs::create_dir_all(library.join("src")).unwrap();
    std::fs::write(dir.join("fib.kav"), PROGRAM).unwrap();
    std::fs::write(library.join("kavach.toml"), "[package]\nname = \"area\"\n").unwrap();
    std::fs::write(library.join("src/lib.kav"), LIBRARY).unwrap();
    let exe = dir.join(format!("fib{}", std::env::consts::EXE_SUFFIX));
    let (symbols, lib, lib_symbols) = if cfg!(windows) {
        let lib = library.join(".kavach/lib");
        (
            dir.join("fib.pdb"),
            lib.join("area.dll"),
            lib.join("area.pdb"),
        )
    } else {
        let lib = library.join(".kavach/lib/libarea.so");
        (
            dir.join("fib.debug"),
            lib.clone(),
            lib.with_extension("so.debug"),
        )
    };
    // The default backend (LLVM) writes the lines; a Cranelift build gets
    // a symbol file too, with names only so far.
    for backend in ["cranelift", "llvm"] {
        kavach(
            &dir,
            backend,
            &["build", "fib.kav", "-o", exe.to_str().unwrap()],
        );
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "6765\n", "{backend}");
        assert!(symbols.is_file(), "{backend}: no {}", symbols.display());
        kavach(&library, backend, &["build", "--lib"]);
        assert!(
            lib.is_file() && lib_symbols.is_file(),
            "{backend}: no library symbols"
        );
    }
    check(&exe, &symbols);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The program keeps no debug information of its own but a link to its
/// symbol file, which names `fib` in its symbol table; `addr2line`, given
/// the program, finds `fib`'s lines at its addresses.
#[cfg(target_os = "linux")]
fn check(exe: &Path, symbols: &Path) {
    let tool = |name: &str, args: &[&str], file: &Path| {
        let out = Command::new(name).args(args).arg(file).output();
        let out = out.unwrap_or_else(|e| panic!("{name}, from binutils: {e}"));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let sections = tool("readelf", &["-S", "-W"], exe);
    assert!(sections.contains(".gnu_debuglink"), "{sections}");
    assert!(!sections.contains(".debug_line"), "{sections}");
    // `fib`'s start and size, in the symbol file's table, under its own
    // name, as perf shows it.
    let table = tool("nm", &["-S", "--defined-only"], symbols);
    let fib: Vec<&str> = (table.lines())
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|p| p.len() == 4 && p[3] == "fib")
        .unwrap_or_else(|| panic!("no fib in\n{table}"));
    let start = u64::from_str_radix(fib[0], 16).unwrap();
    let size = u64::from_str_radix(fib[1], 16).unwrap();
    let addresses: String = (start..start + size).map(|a| format!("{a:x}\n")).collect();
    let mut child = Command::new("addr2line")
        .args(["-f", "-i", "-e"])
        .arg(exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("addr2line, from binutils");
    let mut input = child.stdin.take().unwrap();
    std::thread::spawn(move || std::io::Write::write_all(&mut input, addresses.as_bytes()));
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // `addr2line` prints a function's name, then its file and line.
    let lines: Vec<&str> = text.lines().collect();
    let found: Vec<u32> = (lines.windows(2))
        .filter(|w| w[0] == "fib")
        .filter_map(|w| {
            w[1].split_once("fib.kav:")?
                .1
                .split(' ')
                .next()?
                .parse()
                .ok()
        })
        .collect();
    // Its first line, and lines of its body.
    let head: Vec<&str> = lines.iter().take(40).copied().collect();
    assert!(found.contains(&1), "{found:?}:\n{}", head.join("\n"));
    assert!(found.iter().any(|n| (2..=5).contains(n)), "{found:?}");
}

/// The program names its PDB (a CodeView `RSDS` record), and the PDB, a
/// multi-stream file, has the same signature, the function `fib` and the
/// source file. Reading its lines needs `llvm-pdbutil`, which rustup's
/// LLVM tools lack.
#[cfg(windows)]
fn check(exe: &Path, symbols: &Path) {
    let bytes = std::fs::read(exe).unwrap();
    let at = (bytes.windows(4).position(|w| w == b"RSDS")).expect("a CodeView record");
    let signature = &bytes[at + 4..at + 20];
    let path_end = bytes[at + 24..].iter().position(|b| *b == 0).unwrap();
    let named = String::from_utf8_lossy(&bytes[at + 24..at + 24 + path_end]).to_lowercase();
    assert!(named.ends_with("fib.pdb"), "{named}");
    let pdb = std::fs::read(symbols).unwrap();
    assert!(pdb.starts_with(b"Microsoft C/C++ MSF 7.00"));
    let has = |what: &[u8]| pdb.windows(what.len()).any(|w| w == what);
    assert!(has(signature), "the PDB isn't the program's");
    assert!(has(b"fib\0"), "no fib in the PDB");
    assert!(has(b"fib.kav"), "no source file in the PDB");
}

#[cfg(not(any(windows, target_os = "linux")))]
fn check(_: &Path, _: &Path) {}
