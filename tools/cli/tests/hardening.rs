// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every program and library `kavach build` writes, with either backend,
//! is linked with ASLR, DEP and, on Linux, full RELRO (spec 10.17,
//! decision 0194). Linux reads them with `readelf`, Windows from the PE
//! header; macOS's linker gives them by default, so nothing is read there.

use std::path::Path;
use std::process::Command;

const LIBRARY: &str = "pub(out) fn area(width: Float, height: Float) -> Float {
    width * height
}
";

#[test]
fn programs_and_libraries_have_the_mitigations() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-hardening-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (program, library) = (dir.join("program"), dir.join("library"));
    std::fs::create_dir_all(&program).unwrap();
    std::fs::create_dir_all(library.join("src")).unwrap();
    std::fs::write(program.join("hello.kav"), "print(\"hi\")\n").unwrap();
    std::fs::write(library.join("kavach.toml"), "[package]\nname = \"hard\"\n").unwrap();
    std::fs::write(library.join("src/lib.kav"), LIBRARY).unwrap();
    let exe = program.join(format!("hello{}", std::env::consts::EXE_SUFFIX));
    let lib = library.join(".kavach/lib").join(if cfg!(windows) {
        "hard.dll"
    } else {
        "libhard.so"
    });
    for backend in ["llvm", "cranelift"] {
        let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .env("KAVACH_BACKEND", backend)
            .args(["build", "hello.kav", "-o"])
            .arg(&exe)
            .current_dir(&program)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert!(built.status.success(), "{backend}: {said}");
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "hi\n", "{backend}");
        check(&exe, &format!("{backend} program"));
        let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .env("KAVACH_BACKEND", backend)
            .args(["build", "--lib"])
            .current_dir(&library)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert!(built.status.success(), "{backend}: {said}");
        check(&lib, &format!("{backend} library"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Position-independent (`DYN`), a stack that can't run as code, and a
/// table of library addresses filled at start and then read-only.
#[cfg(target_os = "linux")]
fn check(file: &Path, what: &str) {
    let out = Command::new("readelf")
        .args(["-W", "-h", "-l", "-d"])
        .arg(file)
        .output()
        .expect("readelf, from binutils");
    let text = String::from_utf8_lossy(&out.stdout);
    let line = |name: &str| {
        text.lines()
            .find(|l| l.trim_start().starts_with(name))
            .unwrap_or_else(|| panic!("{what}: no {name} in\n{text}"))
    };
    assert!(line("Type:").contains("DYN"), "{what}: {}", line("Type:"));
    // The flags column is `RW` for a stack that can't run as code.
    let stack = line("GNU_STACK");
    assert!(
        stack.contains("RW") && !stack.contains("RWE"),
        "{what}: {stack}"
    );
    line("GNU_RELRO");
    assert!(text.contains("BIND_NOW"), "{what}: no BIND_NOW in\n{text}");
}

/// ASLR with 64-bit addresses and DEP in the PE header's
/// `DllCharacteristics`, and the relocations that move the image kept.
#[cfg(windows)]
fn check(file: &Path, what: &str) {
    let bytes = std::fs::read(file).unwrap();
    let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let pe = u32::from_le_bytes(bytes[0x3C..0x40].try_into().unwrap()) as usize;
    assert_eq!(&bytes[pe..pe + 4], b"PE\0\0", "{what}");
    // The COFF header's characteristics: relocations not stripped.
    assert_eq!(u16_at(pe + 22) & 0x0001, 0, "{what}: relocations stripped");
    let optional = pe + 24;
    assert_eq!(u16_at(optional), 0x20B, "{what}: not PE32+");
    let bits = u16_at(optional + 70);
    for (bit, name) in [
        (0x0020, "HIGH_ENTROPY_VA"),
        (0x0040, "DYNAMIC_BASE"),
        (0x0100, "NX_COMPAT"),
    ] {
        assert_ne!(bits & bit, 0, "{what}: no {name} in {bits:#06x}");
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn check(_: &Path, _: &str) {}
