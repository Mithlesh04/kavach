// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix` with no file (spec 10.5, 12.7): at a workspace's root it
//! fixes every file of every member, saying how many fixes each got, and
//! what is gone from Kavach is written the new way, so the code compiles.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A tag declared in the program, its text in `"""`, and a `.slice`.
const ORDERS: &str = r#"pub type Query {
    text: String
}

pub literal sql: Query check check_sql

fn check_sql(text: String) -> [LiteralProblem] {
    if text.contains("selct") {
        return [LiteralProblem(at: 0, message: "misspelled")]
    }
    []
}

fn main() {
    const ids = [1, 2, 3, 4]
    const q = sql"""
        select id
        from orders
        """
    print(ids.slice(1, 3))
    print(q.text)
}
"#;

const STATS: &str =
    "fn main() {\n    const xs = [3, 1, 2]\n    print(xs.skip(1))\n    print(xs.reverse())\n}\n";

#[test]
fn a_workspace_is_fixed_in_one_command() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-workspace-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(
        &dir.join("kavach.toml"),
        "[workspace]\nmembers = [\"packages/*\"]\n",
    );
    for (name, src) in [("orders", ORDERS), ("stats", STATS)] {
        let member = dir.join("packages").join(name);
        write(
            &member.join("kavach.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
        write(&member.join("src/main.kav"), src);
    }

    let out = kavach(&dir, &["fix"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("packages/orders/src/main.kav: Write the text in backticks"),
        "{said}"
    );
    assert!(
        said.contains("packages/orders/src/main.kav: 2 fixes"),
        "{said}"
    );
    assert!(
        said.contains("packages/stats/src/main.kav: 2 fixes"),
        "{said}"
    );

    let orders = fs::read_to_string(dir.join("packages/orders/src/main.kav")).unwrap();
    let want = ORDERS
        .replace("sql\"\"\"", "sql`")
        .replace("        \"\"\"", "        `")
        .replace("ids.slice(1, 3)", "ids[1:3]");
    assert_eq!(orders, want);
    let stats = fs::read_to_string(dir.join("packages/stats/src/main.kav")).unwrap();
    let want = STATS
        .replace("xs.skip(1)", "xs[1:]")
        .replace("xs.reverse()", "xs[::-1]");
    assert_eq!(stats, want);

    // The workspace compiles, the text means what it did, and nothing is
    // left to fix.
    let out = kavach(&dir, &["check"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = kavach(&dir.join("packages/orders"), &["run"]);
    let printed = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        printed,
        "[2, 3]\nselect id\nfrom orders\n",
        "{}",
        text(&out)
    );
    let out = kavach(&dir, &["fix"]);
    assert!(text(&out).contains("nothing to fix"), "{}", text(&out));
    let _ = fs::remove_dir_all(&dir);
}
