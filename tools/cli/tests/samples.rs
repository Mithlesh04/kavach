// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Samples in a tests folder, each a program with a `main` and some wrong on
//! purpose (spec 13.13): no part of the project's tests, so they stop no
//! command, and what they write is listed apart.

use std::fs;
use std::path::Path;
use std::process::Command;

fn kavach(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = (Command::new(env!("CARGO_BIN_EXE_kavach")).args(args))
        .current_dir(dir)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&text).to_string(),
    )
}

#[test]
fn a_sample_stops_neither_callers_nor_rename() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-samples-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let files = [
        (
            "kavach.toml",
            "[package]\nname = \"shapes\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
        ),
        (
            "src/lib.kav",
            "pub(out) fn area(w: Int) -> Int {\n    w * w\n}\n",
        ),
        (
            "tests/story.kav",
            "use shapes\n\ntest \"a square\" {\n    assert shapes.area(3) == 9\n}\n",
        ),
        (
            "tests/samples/wrong.kav",
            "use shapes\n\nfn main() {\n    print(shapes.area(\"three\"))\n}\n",
        ),
    ];
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let (ok, said) = kavach(&dir, &["callers", "area"]);
    assert!(ok, "{said}");
    let (known, apart) = said.split_once("in files of no program").expect(&said);
    assert!(known.contains("shapes.area(3) == 9"), "{said}");
    assert!(
        !known.contains("three") && apart.contains("three"),
        "{said}"
    );

    let (ok, said) = kavach(&dir, &["rename", "area", "surface"]);
    assert!(ok, "{said}");
    assert!(said.contains("wrong.kav is a program of its own"), "{said}");
    let read = |path: &str| fs::read_to_string(dir.join(path)).unwrap();
    assert!(read("src/lib.kav").contains("fn surface("));
    assert!(read("tests/story.kav").contains("shapes.surface(3)"));
    assert_eq!(read("tests/samples/wrong.kav"), files[3].1);
    let _ = fs::remove_dir_all(&dir);
}
