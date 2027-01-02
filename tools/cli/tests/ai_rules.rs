// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The rules for AI tools in a project (spec 13.16): `kavach new` writes
//! them, `kavach ai-rules` adds them, and every command they name works.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What a command printed, and its exit code.
fn kavach(dir: &Path, args: &[&str], input: &str) -> (String, i32) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that reads nothing may have ended already.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    let text = [out.stdout, out.stderr].concat();
    let text = String::from_utf8(text).unwrap().replace("\r\n", "\n");
    (text, out.status.code().unwrap())
}

/// An empty folder, and `shop` made in it by `kavach new`.
fn shop(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let (said, code) = kavach(&base, &["new", "shop"], "");
    assert_eq!(code, 0, "{said}");
    base.join("shop")
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_new_project_has_the_rules() {
    let shop = shop("ai-rules-new");
    let rules = read(shop.join("AGENTS.md"));
    assert!(rules.starts_with("# Kavach: rules for AI tools\n"));
    // Each session pays for them: about 4 characters are a token.
    assert!(rules.len() < 2400, "{} bytes", rules.len());
    assert_eq!(read(shop.join("CLAUDE.md")), "@AGENTS.md\n");
    // A project inside this one has them above.
    assert_eq!(kavach(&shop, &["new", "tools"], "").1, 0);
    assert!(shop.join("tools/src/main.kav").is_file());
    assert!(!shop.join("tools/AGENTS.md").exists());
    assert!(!shop.join("tools/CLAUDE.md").exists());
}

#[test]
fn a_developers_own_file_is_never_changed_unasked() {
    let shop = shop("ai-rules-own");
    let (agents, claude) = (shop.join("AGENTS.md"), shop.join("CLAUDE.md"));
    let rules = read(agents.clone());
    let all = "AGENTS.md has them already\nCLAUDE.md has them already\n";
    assert_eq!(kavach(&shop, &["ai-rules"], ""), (all.into(), 0));
    assert_eq!(read(agents.clone()), rules);

    // Both gone: written again, from a folder below too.
    std::fs::remove_file(&agents).unwrap();
    std::fs::remove_file(&claude).unwrap();
    let wrote = "wrote AGENTS.md\nwrote CLAUDE.md\n";
    let below = shop.join("src");
    assert_eq!(kavach(&below, &["ai-rules"], ""), (wrote.into(), 0));
    assert_eq!(read(agents.clone()), rules);

    // The developer's own files, whatever their line ends.
    for (own, gap) in [
        ("# Our rules\n\nBe kind.\n", "\n"),
        ("# Our rules", "\n\n"),
        ("# Our rules\r\n", "\r\n"),
        ("# Our rules\n\n", ""),
        ("", ""),
    ] {
        std::fs::write(&agents, own).unwrap();
        std::fs::write(&claude, own).unwrap();
        let (said, code) = kavach(&shop, &["ai-rules"], "");
        assert_eq!(code, 1, "{said}");
        assert_eq!(
            said.matches("is yours, so it was left").count(),
            2,
            "{said}"
        );
        assert_eq!(read(agents.clone()), own);
        assert_eq!(read(claude.clone()), own);

        let added = "added to AGENTS.md\nadded to CLAUDE.md\n";
        assert_eq!(
            kavach(&shop, &["ai-rules", "--append"], ""),
            (added.into(), 0)
        );
        let ends = |text: &str| {
            if own.contains('\r') {
                text.replace('\n', "\r\n")
            } else {
                text.to_string()
            }
        };
        assert_eq!(read(agents.clone()), format!("{own}{gap}{}", ends(&rules)));
        assert_eq!(
            read(claude.clone()),
            format!("{own}{gap}{}", ends("@AGENTS.md\n"))
        );
        // A second time adds nothing.
        let again = kavach(&shop, &["ai-rules", "--append"], "");
        assert_eq!(again, (all.into(), 0));
    }
}

#[test]
fn a_wrong_use_writes_nothing() {
    let shop = shop("ai-rules-wrong");
    let base = shop.parent().unwrap();
    let (said, code) = kavach(base, &["ai-rules"], "");
    // The test folder itself may lie in a project of the machine's: not here.
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("no `kavach.toml` here"), "{said}");
    assert!(!base.join("AGENTS.md").exists());
    std::fs::remove_file(shop.join("AGENTS.md")).unwrap();
    assert_eq!(kavach(&shop, &["ai-rules", "--apend"], "").1, 2);
    assert_eq!(kavach(&shop, &["ai-rules", "x"], "").1, 2);
    assert!(!shop.join("AGENTS.md").exists());
}

/// The commands between backquotes that start with `kavach `.
fn commands(rules: &str) -> Vec<String> {
    let parts = rules.split('`').skip(1).step_by(2);
    let parts = parts.filter_map(|code| code.strip_prefix("kavach "));
    parts.map(|c| c.replace("\\|", "|")).collect()
}

/// A command's arguments: `"…"` is one, and so is `'…'`.
fn words(command: &str) -> Vec<String> {
    let command = command.replace('\'', "\"");
    let mut words = Vec::new();
    for (i, part) in command.split('"').enumerate() {
        if i % 2 == 1 {
            words.push(part.to_string());
        } else {
            words.extend(part.split_whitespace().map(String::from));
        }
    }
    words
}

#[test]
fn every_command_the_rules_name_works() {
    let shop = shop("ai-rules-commands");
    let orders = "/// What is paid.\npub fn total(prices: [Int]) -> Int\n    require prices.len() < 100\n    example total([2, 3]) == 5\n{\n    let sum = 0\n    for price in prices {\n        sum += price % 1000\n    }\n    sum\n}\n\npub fn spare() -> Int {\n    7\n}\n";
    let main = "use orders\n\nfn main() {\n    print(orders.total([1, 2]))\n}\n";
    let named = commands(&read(shop.join("AGENTS.md")));
    assert!(named.len() >= 15, "{named:?}");
    for command in named {
        // Each from the same program.
        let _ = std::fs::remove_file(shop.join("src/billing.kav"));
        std::fs::write(shop.join("src/orders.kav"), orders).unwrap();
        std::fs::write(shop.join("src/main.kav"), main).unwrap();
        let mut args = words(&command);
        let mut input = String::new();
        if command.starts_with("edit replace orders.total") {
            input = orders.split("\n\npub fn spare").next().unwrap().into();
        } else if command.starts_with("edit text") {
            args[3] = "price % 1000".into();
            args[4] = "price % 1001".into();
        } else if command.starts_with("edit after") {
            input = "fn added() -> Int {\n    1\n}\n".into();
        } else if let Some(at) = args.iter_mut().find(|a| a.contains('#')) {
            // The mark is the one `read` gives.
            let place = at.split('#').next().unwrap().to_string();
            let (lines, _) = kavach(&shop, &["read", &place], "");
            let (mark, code) = lines.split_once('\n').unwrap();
            *at = mark.to_string();
            input = code.to_string();
        } else if command.starts_with("delete") {
            // Something uses it: refused. What nothing uses goes.
            let (said, code) = kavach(&shop, &["delete", "orders.total"], "");
            assert!(code != 0 && said.contains("main"), "{said}");
            args[1] = "orders.spare".into();
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (said, code) = kavach(&shop, &args, &input);
        assert_eq!(code, 0, "{args:?}: {said}");
        let (said, code) = kavach(&shop, &["run"], "");
        assert!(said.starts_with("3\n") && code == 0, "{args:?}: {said}");
    }
}
