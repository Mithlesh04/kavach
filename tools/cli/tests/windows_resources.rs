// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build` gives a Windows executable a manifest, and the icon
//! `[build] icon` names (spec 10.5, decision 0120); an icon that isn't a
//! PNG is an error on every system. `[build] console = false` makes a
//! window program. Every executable has version information, and
//! `--bundle` writes an app for the system (spec 10.17, decision 0156).

use std::path::Path;
use std::process::Command;

/// A PNG of 32 × 32 orange pixels, as `[build] icon` takes.
fn png() -> Vec<u8> {
    fn chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
        let mut c = (data.len() as u32).to_be_bytes().to_vec();
        c.extend_from_slice(kind);
        c.extend_from_slice(data);
        let mut crc = !0u32;
        for b in kind.iter().chain(data) {
            crc ^= u32::from(*b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        c.extend_from_slice(&(!crc).to_be_bytes());
        c
    }
    let mut header = 32u32.to_be_bytes().to_vec();
    header.extend_from_slice(&32u32.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    // Stored deflate blocks: each row a filter byte and 32 pixels.
    let row: Vec<u8> = std::iter::once(0)
        .chain([255, 128, 0, 255].repeat(32))
        .collect();
    let raw = row.repeat(32);
    let mut z = vec![0x78, 0x01, 1];
    z.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    z.extend_from_slice(&(!(raw.len() as u16)).to_le_bytes());
    z.extend_from_slice(&raw);
    let (mut a, mut b) = (1u32, 0u32);
    for x in &raw {
        a = (a + u32::from(*x)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend(chunk(b"IHDR", &header));
    png.extend(chunk(b"IDAT", &z));
    png.extend(chunk(b"IEND", &[]));
    png
}

fn build(dir: &Path, icon: &[u8]) -> std::process::Output {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("icon.png"), icon).unwrap();
    std::fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"iconapp\"\n\n[build]\nicon = \"icon.png\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("main.kav"), "fn main() {\n    print(\"hi\")\n}\n").unwrap();
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "main.kav"])
        .current_dir(dir)
        .output()
        .unwrap()
}

/// A PE file's bytes.
struct Pe<'a>(&'a [u8]);

impl Pe<'_> {
    fn u16(&self, at: usize) -> usize {
        u16::from_le_bytes([self.0[at], self.0[at + 1]]) as usize
    }

    fn u32(&self, at: usize) -> usize {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap()) as usize
    }

    /// Where in the file the address `rva` is.
    fn offset(&self, rva: usize) -> usize {
        let pe = self.u32(0x3C);
        let table = pe + 24 + self.u16(pe + 20);
        (0..self.u16(pe + 6))
            .map(|i| table + i * 40)
            .find_map(|s| {
                let (start, size, raw) = (self.u32(s + 12), self.u32(s + 8), self.u32(s + 20));
                (start..start + size)
                    .contains(&rva)
                    .then(|| rva - start + raw)
            })
            .expect("a section holding the address")
    }

    /// Where the resource directory starts.
    fn resources(&self) -> usize {
        // PE32+: the data directories start 112 bytes in; resources are third.
        let pe = self.u32(0x3C);
        self.offset(self.u32(pe + 24 + 112 + 2 * 8))
    }

    /// The entries of the resource directory at `dir`: each one's id, and
    /// where its subdirectory or data is, from the resources' start.
    fn entries(&self, dir: usize) -> Vec<(usize, usize)> {
        let n = self.u16(dir + 12) + self.u16(dir + 14);
        (0..n)
            .map(|i| dir + 16 + i * 8)
            .map(|e| (self.u32(e), self.u32(e + 4) & 0x7FFF_FFFF))
            .collect()
    }
}

/// The resource types at the top of a PE file's resource directory.
fn resource_types(exe: &[u8]) -> Vec<u32> {
    let pe = Pe(exe);
    (pe.entries(pe.resources()).iter())
        .map(|(id, _)| *id as u32)
        .collect()
}

/// The version resource (type 16) of a PE file: its first name and
/// language.
fn version_data(exe: &[u8]) -> &[u8] {
    let pe = Pe(exe);
    let root = pe.resources();
    let (_, names) = (pe.entries(root).into_iter())
        .find(|(id, _)| *id == 16)
        .expect("a version resource");
    let (_, langs) = pe.entries(root + names)[0];
    let (_, data) = pe.entries(root + langs)[0];
    let (rva, size) = (pe.u32(root + data), pe.u32(root + data + 4));
    &exe[pe.offset(rva)..][..size]
}

/// The key, the value and the children of the version block at the
/// start of `data`.
fn block(data: &[u8]) -> (String, Vec<u8>, Vec<&[u8]>) {
    let word = |at: usize| u16::from_le_bytes([data[at], data[at + 1]]) as usize;
    let (len, value_len, text) = (word(0), word(2), word(4) == 1);
    let mut at = 6;
    let mut key = Vec::new();
    while word(at) != 0 {
        key.push(word(at) as u16);
        at += 2;
    }
    at = (at + 2).next_multiple_of(4);
    let size = if text { value_len * 2 } else { value_len };
    let value = data[at..at + size].to_vec();
    at = (at + size).next_multiple_of(4);
    let mut children = Vec::new();
    while at < len {
        children.push(&data[at..at + word(at)]);
        at = (at + word(at)).next_multiple_of(4);
    }
    (String::from_utf16(&key).unwrap(), value, children)
}

/// The four numbers and the text of a PE file's version information.
fn version_info(exe: &[u8]) -> ([u16; 4], Vec<(String, String)>) {
    let (key, fixed, children) = block(version_data(exe));
    assert_eq!(key, "VS_VERSION_INFO");
    let half = |at: usize| u16::from_le_bytes([fixed[at], fixed[at + 1]]);
    let numbers = [half(10), half(8), half(14), half(12)];
    let (_, _, tables) = block(children[0]);
    let (_, _, strings) = block(tables[0]);
    let text = (strings.iter())
        .map(|s| {
            let (k, v, _) = block(s);
            let units: Vec<u16> = (v.chunks(2))
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .take_while(|u| *u != 0)
                .collect();
            (k, String::from_utf16(&units).unwrap())
        })
        .collect();
    (numbers, text)
}

#[test]
fn a_built_program_has_its_icon_and_a_manifest() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-icon-{}", std::process::id()));
    let out = build(&dir, &png());
    let exe = std::fs::read(dir.join(format!("main{}", std::env::consts::EXE_SUFFIX)));
    let not_png = build(&dir.join("bad"), b"GIF89a, not a PNG at all");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    if cfg!(windows) {
        // An icon (3), its group (14), the version (16) and the manifest (24).
        assert_eq!(resource_types(&exe.unwrap()), vec![3, 14, 16, 24]);
    }
    assert!(!not_png.status.success());
    let err = String::from_utf8_lossy(&not_png.stderr);
    assert!(err.contains("the icon must be a PNG file"), "{err}");
}

/// The subsystem a PE file asks for: 2 a window program, 3 a console one.
fn subsystem(exe: &[u8]) -> u16 {
    let pe = u32::from_le_bytes(exe[0x3C..0x40].try_into().unwrap()) as usize;
    let at = pe + 24 + 68;
    u16::from_le_bytes([exe[at], exe[at + 1]])
}

#[test]
fn console_false_makes_a_window_program() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-console-{}", std::process::id()));
    let made = |sub: &str, build: &str| {
        let d = dir.join(sub);
        std::fs::create_dir_all(&d).unwrap();
        let toml = format!(
            "[package]
name = \"{sub}\"
{build}"
        );
        std::fs::write(d.join("kavach.toml"), toml).unwrap();
        std::fs::write(
            d.join("main.kav"),
            "fn main() {
    print(\"hi\")
}
",
        )
        .unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(["build", "main.kav"])
            .current_dir(&d)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        d.join(format!("main{}", std::env::consts::EXE_SUFFIX))
    };
    let window = made(
        "window",
        "
[build]
console = false
",
    );
    let console = made("console", "");
    let (window_exe, console_exe) = (std::fs::read(&window), std::fs::read(&console));
    // A window program still runs, and what it prints reaches a pipe.
    let ran = Command::new(&window).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ran.status.success());
    if cfg!(windows) {
        assert_eq!(subsystem(&window_exe.unwrap()), 2);
        assert_eq!(subsystem(&console_exe.unwrap()), 3);
        assert_eq!(String::from_utf8_lossy(&ran.stdout).trim(), "hi");
    }
}

/// The `kavach.toml` of spec 10.17's example, with `extra` under `[build]`.
fn notes_toml(extra: &str) -> String {
    format!(
        "[package]
name = \"notes\"
version = \"1.2.3-beta\"
description = \"Write and find notes\"

[build]
icon = \"icon.png\"
console = false
display_name = \"Notes\"
company = \"Example Ltd\"
copyright = \"Copyright 2026 Example Ltd\"
{extra}"
    )
}

/// `kavach build --bundle main.kav -o out` in `dir`, with `toml`.
fn bundle(dir: &Path, toml: &str) -> std::process::Output {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("icon.png"), png()).unwrap();
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("main.kav"), "fn main() {\n    print(\"hi\")\n}\n").unwrap();
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "--bundle", "main.kav", "-o", "out"])
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn a_bundle_holds_the_app_for_this_system() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-bundle-{}", std::process::id()));
    let out = bundle(
        &dir,
        &notes_toml(concat!(
            "categories = [\"Office\", \"Utility\"]\n",
            "url_schemes = [\"notes\"]\n",
            "file_types = [{ name = \"Notes document\", extensions = [\"note\"] }]\n",
        )),
    );
    let bad = bundle(
        &dir.join("bad"),
        &notes_toml("categories = [\"Game;Office\"]\n"),
    );
    let read = |p: &str| std::fs::read(dir.join("out").join(p));
    let (exe, desktop, icon) = (read("notes.exe"), read("notes.desktop"), read("notes.png"));
    let mime_types = read("notes.xml");
    let plist = read("Notes.app/Contents/Info.plist");
    let mac_program = dir.join("out/Notes.app/Contents/MacOS/notes").is_file();
    let mac_icon = read("Notes.app/Contents/Resources/notes.icns");
    let linux_program = dir.join("out/notes").is_file();
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    if cfg!(windows) {
        // The text Explorer shows, and the numbers Windows compares.
        let (numbers, text) = version_info(&exe.unwrap());
        assert_eq!(numbers, [1, 2, 3, 0]);
        let expected = [
            ("CompanyName", "Example Ltd"),
            ("FileDescription", "Write and find notes"),
            ("FileVersion", "1.2.3-beta"),
            ("InternalName", "notes"),
            ("LegalCopyright", "Copyright 2026 Example Ltd"),
            ("OriginalFilename", "notes.exe"),
            ("ProductName", "Notes"),
            ("ProductVersion", "1.2.3-beta"),
        ];
        let expected: Vec<(String, String)> = (expected.iter())
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(text, expected);
    } else if cfg!(target_os = "macos") {
        assert!(mac_program);
        let plist = String::from_utf8(plist.unwrap()).unwrap();
        assert!(plist.contains("<string>Notes</string>"), "{plist}");
        assert!(plist.contains("<key>CFBundleURLTypes</key>"), "{plist}");
        assert!(
            plist.contains("<key>CFBundleDocumentTypes</key>"),
            "{plist}"
        );
        assert_eq!(&mac_icon.unwrap()[..4], b"icns");
    } else {
        assert!(linux_program);
        let desktop = String::from_utf8(desktop.unwrap()).unwrap();
        assert!(desktop.contains("Name=Notes\n"), "{desktop}");
        assert!(
            desktop.contains("Categories=Office;Utility;\n"),
            "{desktop}"
        );
        // The links and files it opens (spec 10.17).
        assert!(desktop.contains("Exec=notes %u\n"), "{desktop}");
        let types = "MimeType=x-scheme-handler/notes;application/x-local.notes-note;\n";
        assert!(desktop.contains(types), "{desktop}");
        let xml = String::from_utf8(mime_types.unwrap()).unwrap();
        assert!(xml.contains("<glob pattern=\"*.note\"/>"), "{xml}");
        assert_eq!(icon.unwrap(), png());
    }
    // A setting that breaks a rule stops the build, on every system.
    assert!(!bad.status.success());
    let err = String::from_utf8_lossy(&bad.stderr);
    assert!(err.contains("`[build] categories`"), "{err}");
}

/// Every command that reads the project checks the app's settings and
/// its icon as `kavach build` does (spec 10.17), so a project that runs
/// also builds: `check`, `test`, and `run` in the interpreter and with
/// `--native`. A wrong one names its line in `kavach.toml`.
#[test]
fn every_command_checks_the_app_settings() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-run-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("icon.png"), png()).unwrap();
    std::fs::write(dir.join("main.kav"), "fn main() {\n    print(\"hi\")\n}\n").unwrap();
    let commands: [&[&str]; 4] = [&["run"], &["run", "--native"], &["check"], &["test"]];
    let wrong = [
        (
            "identifier = \".notes\"\n",
            "`identifier = \".notes\"` in `[build]`",
        ),
        ("", "the icon must be a PNG file\n  --> kavach.toml:7"),
    ];
    for (extra, says) in wrong {
        std::fs::write(dir.join("kavach.toml"), notes_toml(extra)).unwrap();
        // The second time, the icon isn't a PNG picture.
        if extra.is_empty() {
            std::fs::write(dir.join("icon.png"), "not a picture").unwrap();
        }
        for args in commands {
            let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
                .args(args)
                .arg("main.kav")
                .current_dir(&dir)
                .output()
                .unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
            assert!(out.stdout.is_empty(), "{args:?}: {err}");
            assert!(err.contains(says), "{args:?}: {err}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
