// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A module's file given to a command (spec 10.5): it works on the module
//! as part of its project, whose program starts at the main file.

#[path = "common/projects.rs"]
mod projects;

use projects::{Layout, folder, kavach, project, write};
use std::path::{Path, PathBuf};

const LAYOUTS: [Layout; 2] = [
    Layout {
        toml: "",
        source: "src/",
        main: "src/main.kav",
        tests: "tests/",
    },
    Layout {
        toml: "[layout]\nsource = \".\"\n",
        source: "",
        main: "main.kav",
        tests: "tests/",
    },
];

/// `shop` (`common/projects.rs`) with one more module, that uses another.
fn shop(name: &str, l: &Layout) -> PathBuf {
    let dir = project(name, l);
    write(
        &dir.join(l.source).join("orders.kav"),
        "use billing.invoice\n\npub fn due() -> Int {\n    invoice.total() + 1\n}\n",
    );
    let main = std::fs::read_to_string(dir.join(l.main)).unwrap();
    let main = main.replace("print(total())", "print(total() + orders.due())");
    write(&dir.join(l.main), &format!("use orders\n{main}"));
    dir
}

#[test]
fn a_module_is_checked_with_its_project() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = shop(&format!("check {i}"), l);
        let orders = format!("{}orders.kav", l.source);
        let invoice = format!("{}billing/invoice.kav", l.source);
        let beside = format!("{}billing/invoice.test.kav", l.source);
        for file in [&orders, &invoice, &beside] {
            let (code, _, err) = kavach(&dir, &["check", file]);
            assert_eq!((code, err), (0, format!("{file}: no errors\n")), "{l:?}");
            let (code, out, _) = kavach(&dir, &["check", "--format", "json", file]);
            assert_eq!((code, out.as_str()), (0, ""), "{l:?} {file}");
            // The path as the system writes it, and from the file's folder.
            let full = dir.join(file);
            let (code, _, err) = kavach(&dir, &["check", &full.to_string_lossy()]);
            assert_eq!(code, 0, "{l:?} {file}: {err}");
            let name = full.file_name().unwrap().to_string_lossy().to_string();
            let (code, _, err) = kavach(full.parent().unwrap(), &["check", &name]);
            assert_eq!(code, 0, "{l:?} {file}: {err}");
        }
        // A mistake is named as it is without a file.
        write(
            &dir.join(&orders),
            "pub fn due() -> Int {\n    \"one\"\n}\n",
        );
        let (_, _, plain) = kavach(&dir, &["check"]);
        assert!(plain.contains(&format!("--> {orders}:2:5")), "{plain}");
        for file in [&orders, &invoice] {
            let (code, _, err) = kavach(&dir, &["check", file]);
            assert_eq!((code, &err), (1, &plain), "{l:?} {file}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// `outline` prints the file given and no other; `query` and `context`
/// answer from the whole program.
#[test]
fn tools_for_ai_take_a_module() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = shop(&format!("ai module {i}"), l);
        let orders = format!("{}orders.kav", l.source);
        let invoice = format!("{}billing/invoice.kav", l.source);
        let (code, out, err) = kavach(&dir, &["outline", &orders]);
        let want = "use billing.invoice\n\npub fn due() -> Int { … }\n";
        assert_eq!((code, out.as_str()), (0, want), "{l:?}: {err}");
        let (code, out, err) = kavach(&dir.join(l.source), &["outline", "orders"]);
        assert_eq!((code, out.as_str()), (0, want), "{l:?}: {err}");
        let (code, out, err) = kavach(&dir, &["outline", l.main]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("fn main()") && !out.contains("due"), "{out}");
        for file in [l.main, &orders, &invoice] {
            let (code, out, err) = kavach(&dir, &["query", "callers", "total", file]);
            assert_eq!(code, 0, "{l:?} {file}: {err}");
            let mut lines: Vec<&str> = out.lines().collect();
            lines.sort_unstable();
            let called = format!("{orders}:4  in due: invoice.total() + 1");
            assert!(lines.contains(&called.as_str()), "{l:?} {file}: {out}");
            let in_main = format!("{}:", l.main);
            assert!(out.contains(&in_main), "{l:?} {file}: {out}");
            let (code, out, err) = kavach(&dir, &["context", "due", file]);
            assert_eq!(code, 0, "{l:?} {file}: {err}");
            assert!(out.contains("invoice.total() + 1"), "{out}");
        }
        // A variable at a line of the file given.
        let due = "pub fn due() -> Int {\n    const more = [1.5]\n    more.len()\n}\n";
        write(&dir.join(&orders), due);
        let (code, out, err) = kavach(&dir, &["query", "type", "more:3", &orders]);
        assert_eq!((code, out.as_str()), (0, "more: [Float]\n"), "{err}");
        for args in [&["audit", &orders][..], &["proto", &orders]] {
            let (code, _, err) = kavach(&dir, args);
            assert_eq!(code, 0, "{l:?} {args:?}: {err}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// A module of an application has nothing to run but a function (10.9).
#[test]
fn a_module_is_not_run_as_the_program() {
    let l = &LAYOUTS[0];
    let dir = shop("run module", l);
    // `due` again, in the main file.
    let main = std::fs::read_to_string(dir.join(l.main)).unwrap();
    write(
        &dir.join(l.main),
        &format!("{main}\nfn due() -> Int {{\n    0\n}}\n"),
    );
    for args in [
        &["run"][..],
        &["run", "--native"],
        &["run", "--dry-run"],
        &["run", "--hot"],
        &["build"],
    ] {
        let (code, out, err) = kavach(&dir, &[args, &["src/orders.kav"]].concat());
        assert_eq!((code, out.as_str()), (1, ""), "{args:?}: {err}");
        let why = "error: src/orders.kav has no `fn main` and no statements";
        assert!(err.contains(why), "{args:?}: {err}");
        assert!(err.contains("`kavach run` runs the project's"), "{err}");
    }
    for (file, want) in [("src/orders.kav", "31\n"), ("src/main.kav", "0\n")] {
        let (code, out, err) = kavach(&dir, &["run", file, "--fn", "due"]);
        assert_eq!((code, out.as_str()), (0, want), "{file}: {err}");
    }
    // One with a `main` of its own: the project has one already.
    write(&dir.join("src/tool.kav"), "fn main() {\n    print(1)\n}\n");
    let (code, _, err) = kavach(&dir, &["run", "src/tool.kav"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("--> src/tool.kav:1:4"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A file or a folder no file can `use` has a warning, with the name to
/// give it (spec 10.1); one that needs no name has none.
#[test]
fn a_name_no_module_can_have_is_a_warning() {
    let dir = folder("names of files");
    let file = |path: &str, text: &str| write(&Path::new(&dir).join(path), text);
    let toml = "[package]\nname = \"shop\"\n\n[layout]\nmain = \"start-here.kav\"\nlib = \"the-lib.kav\"\n";
    file("kavach.toml", toml);
    file(
        "src/start-here.kav",
        "use ok\n\nfn main() {\n    print(ok.two())\n}\n",
    );
    file("src/the-lib.kav", "pub(out) fn one() -> Int {\n    1\n}\n");
    file("src/ok.kav", "pub fn two() -> Int {\n    2\n}\n");
    file(
        "src/ok.test.kav",
        "test \"two\" {\n    assert two() == 2\n}\n",
    );
    file(
        "tests/any-name.kav",
        "test \"a story\" {\n    assert true\n}\n",
    );
    let (code, _, err) = kavach(&dir, &["test"]);
    assert_eq!((code, err.as_str()), (0, ""));
    for name in [
        "my-orders",
        "2nd",
        "agent",
        "late fees/one",
        "late fees/two",
    ] {
        file(&format!("src/{name}.kav"), "");
    }
    file("src/my-orders.test.kav", "");
    let (code, out, err) = kavach(&dir, &["run"]);
    assert_eq!((code, out.as_str()), (0, "2\n"), "{err}");
    let want = [
        "`2nd.kav`: its name starts with a digit, so it can't name a module. Rename it, as `n2nd.kav` (spec 10.1)\n --> src/2nd.kav:1:1",
        "`agent.kav`: `agent` is a keyword, so it can't name a module. Rename it, as `my_agent.kav` (spec 10.1)\n --> src/agent.kav:1:1",
        "the modules in the folder `late fees`: its name has a space, so it can't be part of a module's name. Rename it, as `late_fees` (spec 10.1)\n --> src/late fees/one.kav:1:1",
        "`my-orders.kav`: its name has a `-`, so it can't name a module. Rename it, as `my_orders.kav` (spec 10.1)\n --> src/my-orders.kav:1:1",
    ];
    for warning in want {
        assert!(
            err.contains(&format!("warning: no file can `use` {warning}")),
            "{err}"
        );
    }
    assert_eq!(err.matches("warning: ").count(), want.len(), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();

    // A file in no project is no module of any.
    let dir = folder("lone name");
    write(&dir.join("my-script.kav"), "print(1)\n");
    let (code, _, err) = kavach(&dir, &["run", "my-script.kav"]);
    assert_eq!((code, err.as_str()), (0, ""));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Without a main file, as in a library, the file given is the start; and
/// a library is built without its package's main file.
#[test]
fn a_library_and_its_programs() {
    let dir = folder("library program");
    let file = |path: &str, text: &str| write(&Path::new(&dir).join(path), text);
    file("kavach.toml", "[package]\nname = \"shapes\"\n");
    file(
        "src/lib.kav",
        "pub(out) fn area(w: Int) -> Int\n    require w >= 0 and w < 100\n{\n    w * 4\n}\n",
    );
    let demo = "use shapes\n\nfn main() {\n    print(shapes.area(2))\n}\n";
    file("src/demo.kav", demo);
    let (code, out, err) = kavach(&dir, &["run", "src/demo.kav"]);
    assert_eq!((code, out.as_str()), (0, "8\n"), "{err}");
    std::fs::rename(dir.join("src/demo.kav"), dir.join("src/main.kav")).unwrap();
    let (code, _, err) = kavach(&dir, &["build", "--lib"]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = kavach(&dir, &["run"]);
    assert_eq!((code, out.as_str()), (0, "8\n"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A project reached through a link (a junction on Windows) names its
/// files from where the command runs, as any other: the current folder
/// resolves to the link's target, the files' paths don't.
#[test]
fn a_project_behind_a_link_names_its_files_from_there() {
    let real = folder("behind a link");
    write(&real.join("kavach.toml"), "[package]\nname = \"shop\"\n");
    write(
        &real.join("src/main.kav"),
        "fn main() {\n    const n: Int = \"one\"\n    print(n)\n}\n",
    );
    let link = real.with_file_name(format!("kavach link {}", std::process::id()));
    // A link on Linux is a file; a junction on Windows, a folder.
    let unlink = |l: &Path| std::fs::remove_file(l).or_else(|_| std::fs::remove_dir(l));
    let _ = unlink(&link);
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real, &link).unwrap();
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(&link)
            .arg(&real)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
    let (code, _, err) = kavach(&link, &["check"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("--> src/main.kav:2:"), "{err}");
    unlink(&link).unwrap();
    std::fs::remove_dir_all(&real).unwrap();
}
