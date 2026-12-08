// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A dependency allowed `unsafe` grants every capability (spec 10.12):
//! `kavach add --unsafe` and `kavach audit` say so in plain words, and
//! nothing checks its C against `can`, while its Kavach code is still
//! checked. Local packages in a temporary folder; no network, and no C
//! compiler, as nothing is linked.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PLAINLY: &str =
    "geometry: unsafe = true: may do anything, its unsafe code and C are not checked";

fn kavach(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A new, empty temporary folder named after `name`.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-unsafe-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn add_and_audit_say_an_unsafe_dependency_may_do_anything() {
    let dir = folder("said");
    let (lib, app) = (dir.join("geometry"), dir.join("app"));
    write(
        &lib.join("kavach.toml"),
        "[package]\nname = \"geometry\"\nunsafe = true\n",
    );
    write(
        &lib.join("src/lib.kav"),
        "extern c \"c\" {\n    fn llabs(n: Int) -> Int\n}\n\npub(out) fn size(n: Int) -> Int {\n    unsafe { llabs(n) }\n}\n",
    );
    write(&app.join("kavach.toml"), "[package]\nname = \"app\"\n");
    write(
        &app.join("src/main.kav"),
        "use geometry\n\nfn main() {\n    print(geometry.size(-2))\n}\n",
    );
    let added = kavach(
        &app,
        &["add", "geometry", "--path", "../geometry", "--unsafe"],
    );
    let audit = kavach(&app, &["audit", "src/main.kav"]);
    let fails = kavach(&app, &["audit", "--fail-on-unsafe", "src/main.kav"]);
    let _ = fs::remove_dir_all(&dir);

    let said = String::from_utf8_lossy(&added.stderr);
    assert!(added.status.success(), "{said}");
    assert!(said.contains(PLAINLY), "{said}");

    let text = String::from_utf8_lossy(&audit.stdout);
    assert!(audit.status.success(), "{text}");
    // Listed under unsafe code, before the next part of the audit.
    let unsafe_part = text.split("revealed secrets:").next().unwrap_or("");
    assert!(unsafe_part.starts_with("unsafe code:\n"), "{text}");
    assert!(unsafe_part.contains(&format!("  {PLAINLY}\n")), "{text}");
    assert!(!unsafe_part.contains("  nothing"), "{text}");

    // An unsafe dependency is unsafe code CI can refuse.
    assert_eq!(fails.status.code(), Some(1));
}

/// The package's C writes a file, and its entry grants no `can`: the
/// program checks, as nothing checks C. A function of its Kavach code
/// that prints is still refused without `Console` in `can`.
#[test]
fn can_is_not_checked_against_an_unsafe_dependencys_c() {
    let dir = folder("c");
    let (lib, app) = (dir.join("store"), dir.join("app"));
    write(
        &lib.join("kavach.toml"),
        "[package]\nname = \"store\"\nunsafe = true\n\n[c]\nsources = [\"c/store.c\"]\n",
    );
    write(
        &lib.join("c/store.c"),
        "#include <stdio.h>\nint save(int n) {\n    FILE *f = fopen(\"saved.txt\", \"w\");\n    if (!f) return -1;\n    fprintf(f, \"%d\\n\", n);\n    fclose(f);\n    return n;\n}\n",
    );
    let c_only = "extern c \"store\" {\n    fn save(n: Int32) -> Int32\n}\n\n/// Writes `n` to a file, through C.\npub(out) fn keep(n: Int32) -> Int32 {\n    unsafe { save(n) }\n}\n";
    write(&lib.join("src/lib.kav"), c_only);
    write(
        &app.join("kavach.toml"),
        "[package]\nname = \"app\"\n\n[dependencies]\nstore = { path = \"../store\", unsafe = true }\n",
    );
    write(
        &app.join("src/main.kav"),
        "use store\n\nfn main() {\n    print(store.keep(7))\n}\n",
    );
    let checked = kavach(&app, &["check", "src/main.kav"]);

    // The same package with a Kavach function that prints.
    let prints = "\npub(out) fn shout(text: String) uses Console {\n    print(text)\n}\n";
    write(&lib.join("src/lib.kav"), &format!("{c_only}{prints}"));
    write(
        &app.join("src/main.kav"),
        "use store\n\nfn main() {\n    print(store.keep(7))\n    store.shout(\"saved\")\n}\n",
    );
    let refused = kavach(&app, &["check", "src/main.kav"]);
    let _ = fs::remove_dir_all(&dir);

    let said = String::from_utf8_lossy(&checked.stderr);
    assert!(checked.status.success(), "{said}");
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success(), "{said}");
    assert!(
        said.contains(
            "`shout` in the package `store` uses Console, which the package isn't granted"
        ),
        "{said}"
    );
}
