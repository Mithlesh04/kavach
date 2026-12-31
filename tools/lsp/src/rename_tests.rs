// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Protocol tests of the editor's rename. What a rename finds is tested
//! with `kavach rename`, in `tools/cli/tests/rename.rs`.

use crate::editor_tests::{ORDERS, Project, at};
use serde_json::json;

#[test]
fn rename_changes_every_file_or_says_why_not() {
    let p = Project::orders("rename");
    let rename = |new: &str| json!({"position": {"line": 1, "character": 8}, "newName": new});
    let found = p.ask(
        "src/orders.kav",
        ORDERS,
        &[
            ("textDocument/prepareRename", at(1, 8)),
            ("textDocument/rename", rename("tally")),
            ("textDocument/rename", rename("Tally")),
            ("textDocument/rename", rename("fn")),
            ("textDocument/rename", rename("helper")),
        ],
    );
    assert_eq!(found[0]["placeholder"], "count");
    let changes = found[1]["changes"].as_object().unwrap();
    assert_eq!(changes[&p.uri("src/main.kav")].as_array().unwrap().len(), 1);
    assert_eq!(
        changes[&p.uri("src/orders.kav")].as_array().unwrap().len(),
        2
    );
    let why = |i: usize| found[i]["message"].as_str().unwrap_or("").to_string();
    assert!(why(2).contains("snake_case"), "{}", why(2));
    assert!(why(3).contains("isn't a name"), "{}", why(3));
    assert!(why(4).contains("already declared"), "{}", why(4));
}

/// A field, from where it is read: a name that is the field and the
/// variable in one keeps the variable. A variant named through its union
/// is a use of it.
#[test]
fn a_field_and_a_variant_are_renamed() {
    const MAIN: &str = "type Size = Small | Big(cm: Int)\n\ntype Order {\n    amount: Int\n    size: Size = Size.Small\n}\n\nfn main() {\n    const order = Order(amount: 1)\n    const { amount } = order\n    print(order.amount + amount)\n    print(Size.Small)\n}\n";
    let p = Project::new("fields", &[("src/main.kav", MAIN)]);
    let rename = |line: u32, character: u32, new: &str| json!({"position": {"line": line, "character": character}, "newName": new});
    let found = p.ask(
        "src/main.kav",
        MAIN,
        &[
            ("textDocument/prepareRename", at(10, 18)),
            ("textDocument/rename", rename(10, 18, "total")),
            ("textDocument/rename", rename(11, 17, "Tiny")),
        ],
    );
    assert_eq!(found[0]["placeholder"], "amount");
    let edits = |i: usize| -> Vec<(u64, String)> {
        let list = found[i]["changes"][p.uri("src/main.kav")].as_array();
        (list.unwrap().iter())
            .map(|e| {
                let line = e["range"]["start"]["line"].as_u64().unwrap();
                (line, e["newText"].as_str().unwrap().to_string())
            })
            .collect()
    };
    let to = |line, text: &str| (line, text.to_string());
    assert_eq!(
        edits(1),
        [
            to(3, "total"),
            to(8, "total"),
            to(9, "total: "),
            to(10, "total")
        ]
    );
    assert_eq!(edits(2), [to(0, "Tiny"), to(4, "Tiny"), to(11, "Tiny")]);
}

/// A name several patterns of one arm bind is one name (spec 4.3): it is
/// renamed in each of them.
#[test]
fn a_name_of_several_patterns_is_renamed_in_each() {
    const MAIN: &str = "type Pay = Card(id: Int) | Cash(ref: Int)\n\nfn show(p: Pay) -> Int {\n    match p {\n        Pay.Card(id: at) | Pay.Cash(ref: at) => at + 1\n    }\n}\n\nfn main() {\n    print(show(Pay.Card(id: 1)))\n}\n";
    let p = Project::new("patterns", &[("src/main.kav", MAIN)]);
    let rename = |character: u32| json!({"position": {"line": 4, "character": character}, "newName": "code"});
    let asked = [
        ("textDocument/rename", rename(21)),
        ("textDocument/rename", rename(41)),
        ("textDocument/rename", rename(48)),
    ];
    for found in p.ask("src/main.kav", MAIN, &asked) {
        let edits = found["changes"][p.uri("src/main.kav")].as_array().unwrap();
        let mut at: Vec<u64> = (edits.iter())
            .map(|e| e["range"]["start"]["character"].as_u64().unwrap())
            .collect();
        at.sort();
        assert_eq!(at, [21, 41, 48], "{found}");
        assert!(edits.iter().all(|e| e["newText"] == "code"), "{found}");
    }
}
