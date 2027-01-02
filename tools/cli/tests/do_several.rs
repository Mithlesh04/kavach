// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach do` (spec 13.15): several commands in one call.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SHOP: &str = "fn total(a: Int) -> Int
    example total(1) == 2
{
    a + 1
}

fn total_twice(a: Int) -> Int {
    total(total(a))
}

fn main() {
    print(total_twice(1))
}
";

fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), SHOP).unwrap();
    dir
}

fn run(dir: &Path, line: &str, code: &str) -> (String, bool) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["do", line])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(code.as_bytes());
    let out = child.wait_with_output().unwrap();
    let all = [out.stdout, out.stderr].concat();
    let said = String::from_utf8_lossy(&all).replace("\r\n", "\n");
    (said, out.status.success())
}

#[test]
fn what_one_command_found_goes_to_the_next() {
    let dir = project("do-pipes");
    let (said, worked) = run(&dir, "f ^total | r", "");
    assert!(worked, "{said}");
    assert!(said.contains("fn total(a: Int) -> Int\n"), "{said}");
    assert!(said.contains("    total(total(a))\n"), "{said}");
    // The functions that use it, whole.
    let (said, _) = run(&dir, "u total_twice | r", "");
    assert!(said.contains("fn main() {\n    print("), "{said}");
    // One after the other, for a command that takes one name.
    let (said, _) = run(&dir, "f ^total | u", "");
    let wanted = "# main.total\nmain:2 in total: example total(1) == 2\n\
                  main:8 in total_twice: total(total(a))\n\
                  # main.total_twice\nmain:12 in main: print(total_twice(1))\n";
    assert_eq!(said, wanted);
    // Nothing found is the answer.
    let none = ("no name has `gone` in it\n".to_string(), false);
    assert_eq!(run(&dir, "f gone | r | n", ""), none);
}

#[test]
fn a_command_goes_on_only_when_the_last_one_worked() {
    let dir = project("do-steps");
    let code = ">>> replace total/body\n{\n    a + 2\n}\n>>> replace total/example\nexample total(1) == 3\n>>> end\n";
    let (said, worked) = run(&dir, "e - && c && v --in main total(5)", code);
    assert!(worked, "{said}");
    assert!(said.starts_with("> e -\nsaved main:"), "{said}");
    assert!(said.ends_with("> v --in main total(5)\n7\n"), "{said}");

    let wrong = ">>> replace total/body\n{\n    gone\n}\n>>> end\n";
    let (said, worked) = run(&dir, "e - && x ; n total", wrong);
    assert!(said.contains("nothing was"), "{said}");
    assert!(
        !said.contains("> x") && said.contains("> n total\n"),
        "{said}"
    );
    assert!(worked);
    let (said, worked) = run(&dir, "r gone && x", "");
    assert!(!worked && !said.contains("> x"), "{said}");
}

#[test]
fn only_what_can_be_undone_is_offered() {
    let dir = project("do-refused");
    for (line, why) in [
        ("f total | rm", "`rm` can't take what `|` gives"),
        ("c && approve 1", "`approve` isn't offered here"),
        ("t main --real-ai", "costs money"),
        ("f total |", "no command before or after `|`"),
    ] {
        let (said, worked) = run(&dir, line, "");
        assert!(said.contains(why) && !worked, "{line}: {said}");
    }
    let now = std::fs::read_to_string(dir.join("src/main.kav")).unwrap();
    assert_eq!(now, SHOP);
}

/// With no place, `count` counts the folder it runs in (spec 13.13).
#[test]
fn count_with_no_place_counts_the_folder() {
    let dir = project("do-count");
    let more = "// Nothing here yet.\nfn empty() {\n}\n";
    std::fs::write(dir.join("src/more.kav"), more).unwrap();
    let (said, worked) = run(&dir, "n", "");
    assert!(worked && said.ends_with(" total\n"), "{said}");
    assert!(said.contains("\n2 1 0 more\n"), "{said}");
    assert_eq!(run(&dir, "n .", ""), (said, true));
    let (kinds, worked) = run(&dir, "n --kinds", "");
    assert!(worked && kinds.contains("more: 1 fn"), "{kinds}");
}
