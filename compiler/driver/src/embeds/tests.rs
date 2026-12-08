// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::{Embedded, Found, LARGE, parts, read, read_schemas, root_of};
use kavach_ast::Span;
use kavach_checker::{EmbedKind, EmbedUse, LiteralUse};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn paths_stay_inside_the_package() {
    for (path, want) in [
        ("assets/logo.png", Ok(vec!["assets", "logo.png"])),
        ("./assets//logo.png", Ok(vec!["assets", "logo.png"])),
        ("assets/../logo.png", Ok(vec!["logo.png"])),
        ("assets", Ok(vec!["assets"])),
        (".", Ok(vec![])),
        ("../secrets.txt", Err("leaves the package")),
        ("assets/../../x", Err("leaves the package")),
        ("/etc/passwd", Err("an absolute path")),
        ("C:/Windows/win.ini", Err("an absolute path")),
        ("assets\\logo.png", Err("write paths with `/`")),
        ("", Err("the path is empty")),
    ] {
        match (parts(path), want) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{path}"),
            (Err(got), Err(want)) => assert!(got.contains(want), "{path}: {got}"),
            (got, want) => panic!("{path}: got {got:?}, want {want:?}"),
        }
    }
}

/// A package in a folder of its own, with these files.
fn package(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("kavach-embeds-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("kavach.toml"), "[package]\nname = \"p\"\n").unwrap();
    for (path, bytes) in files {
        let at = root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, bytes).unwrap();
    }
    root
}

fn call(kind: EmbedKind, path: &str) -> EmbedUse {
    EmbedUse {
        kind,
        path: path.into(),
        call: (0, 1),
        at: Span::new(0, 1),
    }
}

/// What reading `path` from `src/main.kav` gives, or its error.
fn read_from(root: &Path, kind: EmbedKind, path: &str) -> Result<Embedded, String> {
    let main = root.join("src/main.kav").to_string_lossy().to_string();
    let mut found = read(&[call(kind, path)], |_| main.as_str());
    match found.errors.pop() {
        Some((_, why)) => Err(why),
        None => Ok(found.embedded.remove(&(0, 1)).unwrap()),
    }
}

#[test]
fn files_are_read_from_the_package_root() {
    let root = package(
        "read",
        &[
            ("assets/hi.txt", b"hi\r\n"),
            ("assets/icons/b.bin", &[0, 255]),
            ("assets/icons/a/c.bin", &[1]),
            ("assets/icons/.DS_Store", b"x"),
            ("assets/icons/.git/HEAD", b"x"),
            ("assets/bad.txt", &[b'o', b'k', 0xff]),
        ],
    );
    assert_eq!(root_of(&root.join("src/main.kav")), root);
    let bytes = |b: &[u8]| -> std::sync::Arc<[u8]> { b.into() };
    let hi = read_from(&root, EmbedKind::Bytes, "assets/hi.txt");
    assert_eq!(hi, Ok(Embedded::Bytes(bytes(b"hi\r\n"))));
    let text = read_from(&root, EmbedKind::Text, "assets/hi.txt");
    assert_eq!(text, Ok(Embedded::Text("hi\r\n".into())));
    let dir = read_from(&root, EmbedKind::Dir, "assets/icons");
    let want = vec![
        ("a/c.bin".into(), bytes(&[1])),
        ("b.bin".into(), bytes(&[0, 255])),
    ];
    assert_eq!(dir, Ok(Embedded::Dir(want)));
    for (kind, path, why) in [
        (
            EmbedKind::Bytes,
            "assets/none.txt",
            "there is no `assets/none.txt`",
        ),
        (EmbedKind::Bytes, "assets", "is a folder"),
        (EmbedKind::Text, "assets/icons", "is a folder"),
        (EmbedKind::Dir, "assets/hi.txt", "is a file"),
        (
            EmbedKind::Text,
            "assets/bad.txt",
            "isn't UTF-8 text: its byte 2",
        ),
        (EmbedKind::Bytes, "../outside.txt", "leaves the package"),
    ] {
        match read_from(&root, kind, path) {
            Err(got) => assert!(got.contains(why), "{path}: {got}"),
            Ok(got) => panic!("{path}: read {got:?}, want an error {why:?}"),
        }
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_large_file_is_warned_about() {
    let big = vec![7u8; LARGE + 1];
    let root = package("large", &[("big.bin", &big), ("small.bin", &[1])]);
    let main = root.join("src/main.kav").to_string_lossy().to_string();
    let uses = [call(EmbedKind::Bytes, "big.bin")];
    let found = read(&uses, |_| main.as_str());
    assert!(found.errors.is_empty());
    assert!(
        found.warnings[0].1.contains("16 MiB"),
        "{:?}",
        found.warnings
    );
    let uses = [call(EmbedKind::Bytes, "small.bin")];
    assert!(read(&uses, |_| main.as_str()).warnings.is_empty());
    let _ = fs::remove_dir_all(&root);
}

/// A link to a file outside the package is refused; where links can't
/// be made (Windows without the right), there is nothing to check.
#[cfg(unix)]
#[test]
fn a_link_out_of_the_package_is_refused() {
    let root = package("link", &[]);
    let outside = root.with_extension("secret");
    fs::write(&outside, b"secret").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("leak.txt")).unwrap();
    let got = read_from(&root, EmbedKind::Bytes, "leak.txt");
    assert!(got.is_err_and(|e| e.contains("leads outside")));
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_file(&outside);
}

/// A `sql"…"` literal at `at`, whose tag reads `path` (spec 10.15).
fn literal(at: u32, path: &str) -> LiteralUse {
    LiteralUse {
        tag: "sql".into(),
        check: 0,
        text: "select 1".into(),
        span: Span::new(at as usize, at as usize + 10),
        param: None,
        pieces: vec!["select 1".into()],
        holes: Vec::new(),
        gives: false,
        schema: Some((path.into(), Span::new(1, 2))),
        schema_optional: false,
        schema_text: None,
    }
}

#[test]
fn a_schema_file_is_read_once_and_watched() {
    let root = package("schema", &[("db/schema.sql", b"create table t (id int);")]);
    let main = root.join("src/main.kav").to_string_lossy().to_string();
    let mut uses = [literal(10, "db/schema.sql"), literal(30, "db/schema.sql")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    for u in &uses {
        assert_eq!(u.schema_text.as_deref(), Some("create table t (id int);"));
    }
    assert_eq!(found.files.len(), 1, "read once, and watched");
    // A missing file: one error, at the first literal that needs it.
    let mut uses = [literal(10, "db/none.sql"), literal(30, "db/none.sql")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert_eq!(found.errors.len(), 1, "{:?}", found.errors);
    assert_eq!(found.errors[0].0.start, 10);
    assert!(found.errors[0].1.contains("there is no `db/none.sql`"));
    assert!(uses.iter().all(|u| u.schema_text.is_none()));
    // A path that leaves the package: shown where the tag names it, once.
    let mut uses = [literal(10, "../x.sql"), literal(30, "../x.sql")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert_eq!(found.errors.len(), 1, "{:?}", found.errors);
    assert_eq!(found.errors[0].0, Span::new(1, 2));
    assert!(found.errors[0].1.contains("leaves the package"));
    let _ = fs::remove_dir_all(&root);
}

/// `schema? "…"` (spec 10.15): a missing file is `""`, with no error, and
/// watched; a file that is there is read; a folder is still an error.
#[test]
fn an_optional_schema_file_may_be_missing() {
    let root = package(
        "schema-optional",
        &[("db/schema.sql", b"create table t (id int);")],
    );
    let main = root.join("src/main.kav").to_string_lossy().to_string();
    let optional = |at: u32, path: &str| LiteralUse {
        schema_optional: true,
        ..literal(at, path)
    };
    let mut uses = [optional(10, "db/none.sql"), optional(30, "db/none.sql")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    assert!(uses.iter().all(|u| u.schema_text.as_deref() == Some("")));
    assert_eq!(
        found.files,
        [root.join("db").join("none.sql")],
        "watched, once"
    );
    let mut uses = [optional(10, "db/schema.sql")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    assert_eq!(
        uses[0].schema_text.as_deref(),
        Some("create table t (id int);")
    );
    let mut uses = [optional(10, "db")];
    let mut found = Found::default();
    read_schemas(&mut uses, |_| main.as_str(), &mut found);
    assert_eq!(found.errors.len(), 1, "{:?}", found.errors);
    assert!(found.errors[0].1.contains("is a folder"));
    assert!(uses[0].schema_text.is_none());
    let _ = fs::remove_dir_all(&root);
}
