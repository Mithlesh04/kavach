// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The one tool of `kavach mcp` (spec 13.8, 13.13): each command an
//! assistant gives it, in a project.

use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const MAIN: &str = "use prices\n\nfn main() {\n    print(prices.of(2))\n}\n";
const PRICES: &str = "/// The price of one.\npub fn of(id: Int) -> Int {\n    id * 10\n}\n\nfn old() {}\n\npub fn nobody() {\n    old()\n}\n";

/// Gives the server `calls`, all at once: what it answered to each, and
/// whether it was an error.
fn ask(dir: &Path, calls: &[Value]) -> Vec<(String, bool)> {
    let mut server = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("mcp")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = server.stdin.take().unwrap();
    for (id, arguments) in calls.iter().enumerate() {
        let call = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": {"name": "kavach", "arguments": arguments}});
        writeln!(input, "{call}").unwrap();
    }
    drop(input);
    let out = server.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let answer = |line: &str| {
        let reply: Value = serde_json::from_str(line).unwrap();
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        let failed = reply["result"]["isError"] == true;
        (text.replace("\r\n", "\n"), failed)
    };
    text.lines().map(answer).collect()
}

#[test]
fn an_assistant_reads_changes_and_runs() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-mcp-tool-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";
    fs::write(dir.join("kavach.toml"), toml).unwrap();
    fs::write(dir.join("src/main.kav"), MAIN).unwrap();
    fs::write(dir.join("src/prices.kav"), PRICES).unwrap();
    let steps: &[(Value, &str, bool)] = &[
        (json!({"cmd": "r prices.of/body"}), "id * 10", false),
        (json!({"cmd": "kavach u prices.of"}), "main:4", false),
        (json!({"cmd": "x"}), "20\n", false),
        (json!({"cmd": "run"}), "20\n", false),
        (json!({"cmd": "v \"prices.of(7)\""}), "70\n", false),
        (json!({"cmd": "kavach v prices.of(7) + 1"}), "71\n", false),
        (
            json!({"cmd": "e replace prices.of", "code": "pub fn of(id: Int) -> Int {\n    id * 11\n}\n"}),
            "saved prices:",
            false,
        ),
        (json!({"cmd": "x"}), "22\n", false),
        // A change that breaks the program isn't saved.
        (
            json!({"cmd": "e replace prices.of", "code": "pub fn of(id: Int) -> Int { \"a\" }"}),
            "nothing was changed",
            true,
        ),
        (
            json!({"cmd": "rename prices.of price_of"}),
            "src/main.kav: 1 change",
            false,
        ),
        (
            json!({"cmd": "mv prices shop.prices"}),
            "moved src/prices.kav",
            false,
        ),
        (json!({"cmd": "x"}), "22\n", false),
        (json!({"cmd": "c"}), "warning unused: `nobody`", false),
        (
            json!({"cmd": "p --find nobody"}),
            "1: src/shop/prices.kav:",
            false,
        ),
        (
            json!({"cmd": "r src", "dir": dir.join("nowhere")}),
            "can't run",
            true,
        ),
        (
            json!({"cmd": "approve 1 --as Anna"}),
            "isn't offered here",
            true,
        ),
        (json!({"cmd": "t --real-ai"}), "costs money", true),
        (json!({"cmd": "r \"a"}), "has no end", true),
        (json!({}), "missing argument `cmd`", true),
    ];
    let calls: Vec<Value> = steps.iter().map(|(call, ..)| call.clone()).collect();
    let answers = ask(&dir, &calls);
    assert_eq!(answers.len(), steps.len());
    for ((call, says, fails), (said, failed)) in steps.iter().zip(answers) {
        assert!(said.contains(says) && failed == *fails, "{call}: {said}");
    }
    let _ = fs::remove_dir_all(&dir);
}
