// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `--dry-run` of a change by name shows each new line under its file, and
//! saves nothing (spec 13.13).

use std::path::Path;
use std::process::Command;

const ORDERS: &str = "pub type Order {\n    id: Int\n}\n\npub fn total(a: Int) -> Int {\n    a\n}\n\npub fn twice(a: Int) -> Int { total(a) + total(a) }\n";

#[test]
fn a_dry_run_shows_the_new_lines() {
    for ends in ["\n", "\r\n"] {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("shown-{}", ends.len()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        let mut main = "use orders\n\nfn main() {\n    print(orders.twice(1))\n".to_string();
        for i in 0..60 {
            main += &format!("    print(orders.total({i}))\n");
        }
        main += "}\n";
        let files = [
            (
                "kavach.toml",
                "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n".to_string(),
            ),
            ("src/orders.kav", ORDERS.replace('\n', ends)),
            ("src/main.kav", main.replace('\n', ends)),
        ];
        for (path, text) in &files {
            std::fs::write(root.join(path), text).unwrap();
        }
        let said = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
                .current_dir(&root)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().replace('\r', "")
        };

        let shown = said(&["rename", "orders.twice", "double", "--dry-run"]);
        assert_eq!(
            shown,
            "src/main.kav: would make 1 change\n  4: print(orders.double(1))\nsrc/orders.kav: would make 1 change\n  9: pub fn double(a: Int) -> Int { total(a) + total(a) }\n"
        );
        // Two changes on one line are one line; a parameter moves no line.
        let shown = said(&[
            "edit",
            "add-param",
            "orders.total",
            "by: Int",
            "7",
            "--dry-run",
        ]);
        let orders = "src/orders.kav: would make 3 changes\n";
        assert!(
            shown.starts_with("src/main.kav: would make 60 changes\n  5: print(orders.total(0, "),
            "{shown}"
        );
        // 50 lines in all.
        assert!(
            shown.contains("  54: ") && !shown.contains("  55: "),
            "{shown}"
        );
        assert!(
            shown.ends_with(&format!("{orders}12 more lines\n")),
            "{shown}"
        );

        let shown = said(&[
            "edit",
            "add-field",
            "Order",
            "note: String = \"\"",
            "--dry-run",
        ]);
        assert_eq!(
            shown,
            "src/orders.kav: would make 1 change\n  3: note: String = \"\"\n"
        );
        for (path, text) in &files {
            assert_eq!(&std::fs::read_to_string(root.join(path)).unwrap(), text);
        }
        // Saved: only how many, as before.
        let shown = said(&["edit", "add-field", "Order", "note: String = \"\""]);
        assert_eq!(shown, "src/orders.kav: 1 change\n");
    }
}
