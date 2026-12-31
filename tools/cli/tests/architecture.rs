// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[architecture]` (spec 12.4): a workspace's rules hold in its members,
//! and a section that guards nothing is an error in `kavach.toml`. The
//! rules inside one project are in `tests/conformance/12-maintainability`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-architecture-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn check(dir: &Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("check")
        .current_dir(dir)
        .output()
        .unwrap();
    let text = [&out.stdout[..], &out.stderr[..]].concat();
    (out.status.code(), String::from_utf8_lossy(&text).into())
}

#[test]
fn a_workspaces_rules_hold_in_its_members() {
    let dir = folder("members");
    let root = |rules: &str| {
        let text = format!("[workspace]\nmembers = [\"libs/*\"]\n\n[architecture]\n{rules}");
        write(&dir.join("kavach.toml"), &text);
    };
    let member = |name: &str, needs: &str, code: &str| {
        let toml = format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n\n[dependencies]\n{needs}"
        );
        write(&dir.join(format!("libs/{name}/kavach.toml")), &toml);
        write(&dir.join(format!("libs/{name}/src/lib.kav")), code);
    };
    member("orders", "", "pub(out) fn total() -> Int { 1 }\n");
    member(
        "payments",
        "orders = { path = \"../orders\" }\n",
        "use orders\n\npub(out) fn fee() -> Int { orders.total() }\n",
    );
    root("layers = [\"libs\"]\n");
    assert_eq!(check(&dir).0, Some(0), "{}", check(&dir).1);

    root("[architecture.modules]\n\"libs/payments\" = { may_use = [] }\n");
    // From the root, and in the member's own folder.
    for from in [dir.clone(), dir.join("libs/payments")] {
        let (code, said) = check(&from);
        assert_eq!(code, Some(1), "{said}");
        let why =
            "error: `libs/payments` may not use `libs/orders`: its `may_use` allows nothing else";
        assert!(said.contains(why), "{said}");
        assert!(said.contains("lib.kav:1:5"), "{said}");
    }
    root("layers = [\"libs/orders\", \"libs/payments\"]\n");
    let (code, said) = check(&dir.join("libs/payments"));
    assert_eq!(code, Some(1), "{said}");
    let why = "the layer `libs/payments` may not use `libs/orders`, which comes before it";
    assert!(said.contains(why), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_section_that_guards_nothing_is_an_error() {
    let dir = folder("settings");
    write(&dir.join("src/main.kav"), "fn main() {\n    print(1)\n}\n");
    write(
        &dir.join("src/billing.kav"),
        "pub fn fee() -> Int { 1 }\n\ntest \"fee\" {\n    assert fee() == 1\n}\n",
    );
    let cases = [
        ("layers = [\"billing\"]\n", ""),
        (
            "layers = [\"biling\"]\n",
            "[architecture] names `biling`, and there is no such folder or module (spec 12.4)\n  --> kavach.toml:5",
        ),
        (
            "layers = \"billing\"\n",
            "`layers` in [architecture] is a list of folders, like [\"libs\"]",
        ),
        (
            "layer = [\"billing\"]\n",
            "unknown key `layer` in [architecture]: expected `layers` or `modules`",
        ),
        (
            "modules = { \"billing\" = { may_not_use = [] } }\n",
            "`billing` in [architecture.modules] takes `may_use` alone",
        ),
        (
            "[architecture.modules]\n\"billing\" = { may_use = [\"libs\"] }\n",
            "names `libs`, and there is no such folder or module (spec 12.4)\n  --> kavach.toml:6",
        ),
    ];
    for (rules, why) in cases {
        let toml = format!("[package]\nname = \"shop\"\n\n[architecture]\n{rules}");
        write(&dir.join("kavach.toml"), &toml);
        let (code, said) = check(&dir);
        match why.is_empty() {
            true => assert_eq!(code, Some(0), "{rules}: {said}"),
            false => {
                assert_eq!(code, Some(1), "{rules}: {said}");
                assert!(said.contains(why), "{rules}: {said}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
