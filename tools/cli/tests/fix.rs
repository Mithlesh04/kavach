// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix` with no file (spec 10.5, 12.7): at a workspace's root it
//! fixes every file of every member, saying how many fixes each got, and
//! what is gone from Kavach is written the new way, so the code compiles;
//! a tag's checker's fix is written too (10.15).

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

/// A package whose tag's checker suggests a fix (spec 10.15): `kavach
/// check --format json` gives it as the message's edit, as the MCP server
/// does, and `kavach fix` writes it into the program that uses the tag.
#[test]
fn a_tag_checkers_fix_is_applied() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-literal-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(
        &dir.join("kavach.toml"),
        "[package]\nname = \"shop\"\n\n[dependencies]\npg = { path = \"pg\" }\n",
    );
    write(&dir.join("pg/kavach.toml"), "[package]\nname = \"pg\"\n");
    write(
        &dir.join("pg/src/lib.kav"),
        "pub(out) type Query {\n    text: String\n}\n\npub(out) literal sql: Query check check_sql\n\nfn check_sql(text: String) -> [LiteralProblem] {\n    const at = text.index_of(\"selct\") ?? -1\n    if at < 0 {\n        return []\n    }\n    [LiteralProblem(at: at, length: 5, message: \"no keyword `selct`\", fix: \"select\")]\n}\n\npub(out) fn text_of(q: Query) -> String {\n    q.text\n}\n",
    );
    let program = "use pg.{sql, text_of}\n\nfn main() {\n    print(text_of(sql\"selct id from orders\"))\n}\n";
    write(&dir.join("src/main.kav"), program);

    let out = kavach(&dir, &["check", "--format", "json", "src/main.kav"]);
    let said = text(&out);
    assert!(
        said.contains("\"fix\":{\"replace\":\"selct\",\"with\":\"select\",\"safe\":true}"),
        "{said}"
    );
    let out = kavach(&dir, &["fix"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(said.contains("src/main.kav: Write `select`"), "{said}");
    let fixed = fs::read_to_string(dir.join("src/main.kav")).unwrap();
    assert_eq!(fixed, program.replace("selct", "select"));
    let out = kavach(&dir, &["run"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "select id from orders\n",
        "{}",
        text(&out)
    );
    let _ = fs::remove_dir_all(&dir);
}

/// Each `?.` on a value that is never missing becomes a `.` (spec 2.7);
/// one on an optional field stays.
#[test]
fn an_extra_question_dot_becomes_a_dot() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-dots-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let code = "type Team {\n    name: String\n    lead: String?\n}\n\nfn main() {\n    const team: Team? = Team(name: \" ab \", lead: \"anna\")\n    print(team?.name?.trim()?.upper(), team?.name, team?.lead?.upper())\n}\n";
    write(&dir.join("a.kav"), code);
    let out = kavach(&dir, &["fix", "a.kav"]);
    let fixed = fs::read_to_string(dir.join("a.kav")).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let want = code.replace("name?.trim()?.upper", "name.trim().upper");
    assert_eq!(fixed, want, "{}", text(&out));
}

/// A `const` changed by an assignment becomes a `let` (spec 12.7), as
/// one changed by a method does.
#[test]
fn a_changed_const_becomes_a_let() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-const-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let code = "fn main() {\n    const total = 1\n    total = 2\n    const xs = [1]\n    xs.push(total)\n    print(xs)\n}\n";
    write(&dir.join("a.kav"), code);
    let out = kavach(&dir, &["fix", "a.kav"]);
    let fixed = fs::read_to_string(dir.join("a.kav")).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(fixed, code.replace("const", "let"), "{}", text(&out));
}

/// A module constant a function changes gets no fix: as a `let`, the
/// function couldn't read it (spec 1.13). One a script's own statement
/// changes becomes a `let`.
#[test]
fn a_module_constant_a_function_changes_has_no_fix() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-module-const-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let code = "const visits = 0\n\nfn record() {\n    visits += 1\n}\n\nfn main() {\n    record()\n    print(visits)\n}\n";
    let script = "const total = 1\ntotal = 2\nprint(total)\n";
    write(&dir.join("a.kav"), code);
    write(&dir.join("b.kav"), script);
    let checked = kavach(&dir, &["check", "--format", "json", "a.kav"]);
    let out = kavach(&dir, &["fix", "b.kav"]);
    let fixed = fs::read_to_string(dir.join("b.kav")).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let said = text(&checked);
    assert!(said.contains("\"code\":\"cannot-change\""), "{said}");
    assert!(!said.contains("\"fix\""), "{said}");
    assert_eq!(fixed, script.replace("const", "let"), "{}", text(&out));
}
