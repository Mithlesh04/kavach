// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which tests `kavach test` runs (spec 11.9): a whole project's, stories
//! in `tests/` too (11.8), one module's or one story's, in an application,
//! a library, a workspace and a lone file.

#[path = "common/projects.rs"]
mod projects;

use projects::{Layout, folder, kavach, project, write};
use std::path::Path;

/// The usual layout, and one with every folder named another way.
const LAYOUTS: [Layout; 2] = [
    Layout {
        toml: "",
        source: "src/",
        main: "src/main.kav",
        tests: "tests/",
    },
    Layout {
        toml: "[layout]\nsource = \"the app\"\nmain = \"start.kav\"\ntests = \"my checks\"\n",
        source: "the app/",
        main: "the app/start.kav",
        tests: "my checks/",
    },
];

const STORY: &str =
    "use billing.invoice.{total}\n\ntest \"an order is billed\" {\n    assert total() == 30\n}\n";

/// What ran, of what `shop` has: `invoice` (its `test` block, the
/// functions `price` and `total`), `main`'s `double`, and two stories.
fn ran(dir: &Path, args: &[&str]) -> Vec<&'static str> {
    let (code, out, err) = kavach(dir, &[&["test"], args, &["--seed", "7"]].concat());
    assert_eq!(code, 0, "{args:?}: {out}{err}");
    [
        "test \"twice the price\"",
        "total  1 cases",
        "double: example",
        "test \"an order is billed\"",
        "test \"a late order\"",
        "days  1 cases",
    ]
    .into_iter()
    .filter(|t| out.contains(&format!("✓ {t}")))
    .collect()
}

/// `shop`, whose main file has a function, with two stories: one in a
/// folder, named as no module can be, with a function of its own.
fn shop(name: &str, l: &Layout) -> std::path::PathBuf {
    let dir = project(name, l);
    let main = std::fs::read_to_string(dir.join(l.main)).unwrap();
    let double = "\nfn double(n: Int) -> Int\n    require n > -100 and n < 100\n    example double(2) == 4\n{\n    n * 2\n}\n";
    let main = main.replace("print(total())", "print(double(total()) - total())");
    write(&dir.join(l.main), &format!("{main}{double}"));
    write(&dir.join(l.tests).join("billing_story.kav"), STORY);
    let late = "use billing.invoice\n\nfn days() -> Int {\n    3\n}\n\ntest \"a late order\" {\n    assert invoice.total() > days()\n}\n";
    write(&dir.join(l.tests).join("late/late-order.kav"), late);
    dir
}

#[test]
fn an_applications_tests() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = shop(&format!("app {i}"), l);
        let all = [
            "test \"twice the price\"",
            "total  1 cases",
            "double: example",
            "test \"an order is billed\"",
            "test \"a late order\"",
            "days  1 cases",
        ];
        let invoice = format!("{}billing/invoice.kav", l.source);
        let beside = format!("{}billing/invoice.test.kav", l.source);
        let story = format!("{}billing_story.kav", l.tests);
        let late = format!("{}late/late-order.kav", l.tests);
        assert_eq!(ran(&dir, &[]), all, "{l:?}");
        assert_eq!(ran(&dir, &[l.main]), all, "{l:?}");
        assert_eq!(ran(&dir.join(l.tests), &[]), all, "{l:?}");
        assert_eq!(ran(&dir, &[&invoice]), all[..2], "{l:?}");
        assert_eq!(ran(&dir, &[&beside]), all[..2], "{l:?}");
        let here = dir.join(l.source).join("billing");
        assert_eq!(ran(&here, &["invoice.kav"]), all[..2], "{l:?}");
        assert_eq!(ran(&dir, &[&story]), all[3..4], "{l:?}");
        assert_eq!(ran(&dir, &[&late]), all[4..], "{l:?}");

        // `--fn` and `--test` name what these runs have.
        assert_eq!(ran(&dir, &["--fn", "total"]), all[1..2], "{l:?}");
        assert_eq!(ran(&dir, &[&invoice, "--fn", "total"]), all[1..2]);
        assert_eq!(ran(&dir, &["--test", "a late order"]), all[4..5]);
        assert_eq!(ran(&dir, &[&late, "--test", "a late order"]), all[4..5]);
        for (args, why) in [
            (
                &["test", &invoice, "--fn", "double"],
                "declares no function `double`",
            ),
            (
                &["test", &story, "--test", "a late order"],
                "has no `test` block \"a late order\"",
            ),
        ] {
            let (code, _, err) = kavach(&dir, args);
            assert_eq!(code, 1, "{args:?}: {err}");
            assert!(err.contains(why), "{args:?}: {err}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// The report names what no person checked in stories too (11.9), and
/// their found cases have a file of their own (11.4), replayed.
#[test]
fn stories_are_in_the_report_and_have_found_cases() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = shop(&format!("report {i}"), l);
        let helper = "fn next(n: Int) -> Int {\n    n + 1\n}\n";
        write(&dir.join(l.tests).join("helper.kav"), helper);
        let (code, out, _) = kavach(&dir, &["test", "--seed", "7"]);
        assert_eq!(code, 1, "{out}");
        let found = format!("{}found/tests.helper.kavf", l.tests);
        assert!(out.contains(&format!("saved to {found}")), "{out}");
        let unchecked = "nothing checked by hand (no example, ensure, invariant or test) in:\n";
        let named = format!("{unchecked}  {}helper.kav\n", l.tests);
        assert!(out.contains(&named), "{out}");
        // Alone, it replays its own found case.
        let story = format!("{}helper.kav", l.tests);
        write(&dir.join(&story), &helper.replace("n + 1", "n / 2"));
        let saved = std::fs::read_to_string(dir.join(&found)).unwrap();
        assert!(saved.contains("next("), "{saved}");
        let (code, out, err) = kavach(&dir, &["test", &story, "--keep"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(!dir.join(&found).exists(), "{err}");
        let kept = std::fs::read_to_string(dir.join(&story)).unwrap();
        assert!(kept.contains("    example next("), "{kept}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// A module's found cases have one file, whichever way its tests run.
#[test]
fn a_modules_found_cases_have_one_file() {
    let l = &LAYOUTS[0];
    let dir = project("one found file", l);
    write(
        &dir.join("src/billing/fees.kav"),
        "pub fn fee(n: Int) -> Int {\n    n + 1\n}\n",
    );
    for args in [&["test"][..], &["test", "src/billing/fees.kav"]] {
        let (code, out, err) = kavach(&dir, args);
        assert_eq!(code, 1, "{out}{err}");
        let file = "tests/found/billing.fees.kavf";
        assert!(out.contains(&format!("saved to {file}")), "{out}");
        std::fs::remove_file(dir.join(file)).unwrap();
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A story is no module: nothing can `use` it, and it has no `main`.
#[test]
fn a_story_is_checked_as_part_of_the_project() {
    let l = &LAYOUTS[0];
    let dir = project("stories", l);
    let check = |text: &str, args: &[&str]| {
        write(&dir.join("tests/refund.kav"), text);
        let (code, out, err) = kavach(&dir, args);
        (code, out + &err)
    };
    let (code, said) = check(STORY, &["check", "tests/refund.kav"]);
    assert_eq!(code, 0, "{said}");
    let wrong = STORY
        .replace("{total}", "{totl}")
        .replace("total()", "totl()");
    for args in [&["check", "tests/refund.kav"][..], &["test"]] {
        let (code, said) = check(&wrong, args);
        assert_eq!(code, 1, "{args:?}: {said}");
        assert!(said.contains("--> tests/refund.kav:1"), "{args:?}: {said}");
    }
    // Only `kavach test` and the story's own commands read it.
    for command in ["check", "run", "build"] {
        let (code, said) = check(&wrong, &[command]);
        assert_eq!(code, 0, "{command}: {said}");
    }
    let (code, said) = check("fn main() {\n}\n", &["test"]);
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("can have `main`"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_librarys_tests() {
    let dir = folder("library");
    write(&dir.join("kavach.toml"), "[package]\nname = \"shapes\"\n");
    write(
        &dir.join("src/lib.kav"),
        "use sizes\n\npub(out) fn area() -> Int\n    example area() == 12\n{\n    sizes.height() * 3\n}\n",
    );
    write(
        &dir.join("src/sizes.kav"),
        "pub fn height() -> Int\n    example height() == 4\n{\n    4\n}\n",
    );
    write(
        &dir.join("tests/areas.kav"),
        "use shapes\nuse sizes.{height}\n\ntest \"areas\" {\n    assert shapes.area() > height()\n}\n",
    );
    let (area, height, story) = ("✓ area: example", "✓ height: example", "✓ test \"areas\"");
    for (args, want) in [
        (&["test"][..], &[area, height, story][..]),
        (&["test", "src/lib.kav"], &[area, height, story]),
        (&["test", "src/sizes.kav"], &[height]),
        (&["test", "tests/areas.kav"], &[story]),
    ] {
        let (code, out, err) = kavach(&dir, args);
        assert_eq!(code, 0, "{args:?}: {out}{err}");
        for line in [area, height, story] {
            assert_eq!(
                out.contains(line),
                want.contains(&line),
                "{args:?}: {line}: {out}"
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// At a workspace's root each member's stories run; in a member, its own.
#[test]
fn a_workspaces_tests() {
    let dir = folder("workspace");
    write(
        &dir.join("kavach.toml"),
        "[workspace]\nmembers = [\"parts/*\"]\n",
    );
    for name in ["one", "two"] {
        let part = dir.join("parts").join(name);
        write(
            &part.join("kavach.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
        write(
            &part.join("src/lib.kav"),
            "pub(out) fn n() -> Int {\n    1\n}\n",
        );
        write(
            &part.join("tests/story.kav"),
            &format!("use {name}\n\ntest \"of {name}\" {{\n    assert {name}.n() == 1\n}}\n"),
        );
    }
    let (code, out, err) = kavach(&dir, &["test"]);
    assert_eq!(code, 0, "{out}{err}");
    for name in ["one", "two"] {
        assert!(out.contains(&format!("✓ test \"of {name}\"")), "{out}");
    }
    let (code, out, err) = kavach(&dir.join("parts/one"), &["test"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("of one") && !out.contains("of two"), "{out}");
    let (code, out, err) = kavach(&dir, &["test", "parts/two/tests/story.kav"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("of two") && !out.contains("of one"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A story that reaches C runs in native code (11.2), as does the test of a
/// module named as none can be: both are named another way there.
#[test]
fn stories_that_reach_c_run_in_native_code() {
    let dir = folder("native story");
    write(
        &dir.join("kavach.toml"),
        "[package]\nname = \"maths\"\nunsafe = true\n",
    );
    write(
        &dir.join("src/main.kav"),
        "use roots\n\nfn main() {\n    print(roots.root(4.0))\n}\n",
    );
    write(
        &dir.join("src/roots.kav"),
        "extern c \"m\" {\n    fn sqrt(x: Float) -> Float\n}\n\npub fn root(x: Float) -> Float\n    example root(9.0) == 3.0\n{\n    unsafe { sqrt(x) }\n}\n",
    );
    write(
        &dir.join("tests/big-roots.kav"),
        "use roots.{root}\n\nfn big() -> Float {\n    10000.0\n}\n\ntest \"a big root\" {\n    assert root(big()) == 100.0\n}\n",
    );
    let (code, out, err) = kavach(&dir, &["test"]);
    assert_eq!(code, 0, "{out}{err}");
    for line in [
        "✓ root: example",
        "✓ test \"a big root\"",
        "2 passed, 0 failed",
    ] {
        assert!(out.contains(line), "{out}");
    }
    let (code, out, err) = kavach(&dir, &["test", "tests/big-roots.kav"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("1 passed, 0 failed"), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();
}
