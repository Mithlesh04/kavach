// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Protocol tests of what an editor shows about a project: opening
//! modules and embedded files, hover, completion, references, "N uses",
//! the call hierarchy and rename.

use crate::tests::{notify, request, run};
use crate::uri;
use serde_json::{Value, json};
use std::path::PathBuf;

const MAIN: &str = "use billing.invoice\nuse orders\nuse std.math\n\nfn main() {\n    const placed = [1, 2].freeze()\n    let names = [\"a\"]\n    names.push(\"b\")\n    print(orders.count() + invoice.total() + placed.len() + names.len())\n}\n";
const ORDERS: &str = "/// How many orders there are.\npub fn count() -> Int\n    ensure result > 0\n    example count() == 1\n{\n    helper()\n}\n\nfn helper() -> Int {\n    1\n}\n";

/// A project in a folder of its own, removed when dropped.
pub(crate) struct Project(PathBuf);

impl Project {
    pub(crate) fn new(name: &str, files: &[(&str, &str)]) -> Project {
        let dir = std::env::temp_dir().join(format!("kavach-lsp-{name}-{}", std::process::id()));
        for (file, text) in [("kavach.toml", "[package]\nname = \"demo\"\n")]
            .iter()
            .chain(files)
        {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Project(dir)
    }

    /// The orders project: two modules, and a folder of two.
    fn orders(name: &str) -> Project {
        Project::new(
            name,
            &[
                ("src/main.kav", MAIN),
                ("src/orders.kav", ORDERS),
                (
                    "src/billing/invoice.kav",
                    "pub fn total() -> Int {\n    2\n}\n",
                ),
                ("src/billing/tax.kav", "pub fn rate() -> Int {\n    3\n}\n"),
            ],
        )
    }

    pub(crate) fn uri(&self, file: &str) -> String {
        uri::from_path(&self.0.join(file).to_string_lossy())
    }

    /// The answers to `asks` about `file`, opened with `text`: each
    /// request's result, or its error.
    fn ask(&self, file: &str, text: &str, asks: &[(&str, Value)]) -> Vec<Value> {
        let uri = self.uri(file);
        let mut messages = vec![
            request(1, "initialize", json!({})),
            notify(
                "textDocument/didOpen",
                json!({"textDocument": {"uri": uri, "text": text}}),
            ),
        ];
        for (i, (method, params)) in asks.iter().enumerate() {
            let mut params = params.clone();
            params["textDocument"] = json!({"uri": uri});
            messages.push(request(i as u64 + 2, method, params));
        }
        let (sent, _) = run(&messages);
        (0..asks.len() as u64)
            .map(|i| {
                let m = sent.iter().find(|m| m["id"] == i + 2).unwrap();
                m.get("error").unwrap_or(&m["result"]).clone()
            })
            .collect()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn at(line: u64, character: u64) -> Value {
    json!({"position": {"line": line, "character": character}})
}

#[test]
fn modules_folders_and_embedded_files_open() {
    let p = Project::orders("open");
    let def = "textDocument/definition";
    let found = p.ask(
        "src/main.kav",
        MAIN,
        &[
            (def, at(0, 14)), // `invoice` in `use billing.invoice`
            (def, at(0, 6)),  // `billing`: a folder
            (def, at(8, 11)), // `orders` in `orders.count()`
            (def, at(2, 9)),  // `math` in `use std.math`
        ],
    );
    assert_eq!(found[0]["uri"], p.uri("src/billing/invoice.kav"));
    assert_eq!(
        found[0]["range"]["start"],
        json!({"line": 0, "character": 0})
    );
    let folder: Vec<&Value> = found[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| &l["uri"])
        .collect();
    assert_eq!(
        folder,
        [
            &json!(p.uri("src/billing/invoice.kav")),
            &json!(p.uri("src/billing/tax.kav"))
        ]
    );
    assert_eq!(found[2]["uri"], p.uri("src/orders.kav"));
    let std = found[3]["uri"].as_str().unwrap_or("");
    assert!(std.ends_with("/stdlib/math/math.kav"), "{}", found[3]);
    let assets = Project::new(
        "embed",
        &[
            ("assets/data.bin", "abc"),
            (
                "src/main.kav",
                "const data = embed(\"assets/data.bin\")\n\nfn main() {\n    print(data.len())\n}\n",
            ),
        ],
    );
    let main = std::fs::read_to_string(assets.0.join("src/main.kav")).unwrap();
    let links = assets.ask(
        "src/main.kav",
        &main,
        &[("textDocument/documentLink", json!({}))],
    );
    let link = &links[0][0];
    assert!(
        link["target"]
            .as_str()
            .unwrap()
            .ends_with("/assets/data.bin"),
        "{link}"
    );
    assert_eq!(link["range"]["start"]["line"], 0);
}

#[test]
fn hover_shows_the_declaration_docs_and_facts() {
    let p = Project::orders("hover");
    let hover = "textDocument/hover";
    let found = p.ask(
        "src/main.kav",
        MAIN,
        &[(hover, at(8, 18)), (hover, at(5, 11)), (hover, at(6, 9))],
    );
    let text = |i: usize| found[i]["contents"]["value"].as_str().unwrap().to_string();
    let count = text(0);
    for part in [
        "```kavach\npub fn count() -> Int\n```",
        "How many orders there are.",
        "module `orders`",
        "orders.kav:2](file://",
        "```kavach\nensure result > 0\nexample count() == 1\n```",
    ] {
        assert!(count.contains(part), "{part} in {count}");
    }
    let placed = text(1);
    assert!(
        placed.contains("frozen at line 6: it never changes"),
        "{placed}"
    );
    let names = text(2);
    assert!(
        names.contains("freed after its last use (line 9)"),
        "{names}"
    );
}

/// The labels a completion answered with.
fn labels(answer: &Value) -> Vec<String> {
    (answer["items"].as_array().unwrap().iter())
        .map(|i| i["label"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn completion_offers_modules_their_names_and_imports() {
    let p = Project::orders("complete");
    let complete = |text: &str, line: u64, character: u64| {
        p.ask(
            "src/main.kav",
            text,
            &[("textDocument/completion", at(line, character))],
        )
        .remove(0)
    };
    let with_line = |line: &str| MAIN.replace("use std.math\n", &format!("use std.math\n{line}\n"));
    assert!(labels(&complete(&with_line("use bil"), 3, 7)).contains(&"billing".to_string()));
    assert_eq!(
        labels(&complete(&with_line("use billing."), 3, 12)),
        ["invoice", "tax"]
    );
    let std = labels(&complete(&with_line("use std."), 3, 8));
    assert!(
        std.contains(&"fs".to_string()) && std.contains(&"json".to_string()),
        "{std:?}"
    );
    assert_eq!(
        labels(&complete(&with_line("use orders.{"), 3, 12)),
        ["count"]
    );
    let dot = MAIN.replace("print(orders.count()", "print(orders.");
    assert_eq!(labels(&complete(&dot, 8, 17)), ["count"]);
    // Letters in order, locals first; another module's name adds its `use`.
    let typed = MAIN.replace(
        "    print(orders",
        "    let order_total = 1\n    print(tot)\n    print(rat)\n    print(orders",
    );
    let tot = complete(&typed, 9, 13);
    let local = (tot["items"].as_array().unwrap().iter())
        .find(|i| i["label"] == "order_total")
        .unwrap();
    assert!(local["sortText"].as_str().unwrap().starts_with('0'));
    let rat = complete(&typed, 10, 13);
    let rate = (rat["items"].as_array().unwrap().iter())
        .find(|i| i["label"] == "rate")
        .unwrap();
    let edit = &rate["additionalTextEdits"][0];
    assert_eq!(edit["newText"], "use billing.tax.{rate}\n");
    assert_eq!(edit["range"]["start"], json!({"line": 3, "character": 0}));
}

/// After a `.`, a method shows its signature and `///` docs; a built-in
/// method, its signature from the catalog.
#[test]
fn completion_after_a_dot_shows_a_methods_docs() {
    const MAIN: &str = "type Order {\n    id: Int\n\n    /// What the order is called.\n    fn label(self) -> String {\n        \"order\"\n    }\n}\n\nfn main() {\n    const order = Order(id: 1)\n    const name = \"a\"\n    print(order.)\n}\n";
    let p = Project::new("dot-docs", &[("src/main.kav", MAIN)]);
    let complete = |text: &str, character: u64| {
        let found = p.ask(
            "src/main.kav",
            text,
            &[("textDocument/completion", at(12, character))],
        );
        found[0]["items"].as_array().unwrap().clone()
    };
    let methods = complete(MAIN, 16);
    let label = methods.iter().find(|i| i["label"] == "label").unwrap();
    assert_eq!(label["detail"], "label(self) -> String");
    assert_eq!(label["documentation"]["value"], "What the order is called.");
    let text = MAIN.replace("print(order.)", "print(name.)");
    let methods = complete(&text, 15);
    let upper = methods.iter().find(|i| i["label"] == "upper").unwrap();
    assert_eq!(upper["detail"], "String.upper() -> String");
}

#[test]
fn references_and_uses_above_declarations() {
    let p = Project::orders("uses");
    let found = p.ask(
        "src/orders.kav",
        ORDERS,
        &[
            ("textDocument/references", json!({"position": {"line": 8, "character": 4}, "context": {"includeDeclaration": true}})),
            ("textDocument/codeLens", json!({})),
        ],
    );
    let lines: Vec<&Value> = found[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| &l["range"]["start"]["line"])
        .collect();
    assert_eq!(lines, [8, 5], "the declaration, then the call");
    let lens = found[1].as_array().unwrap();
    let helper = lens
        .iter()
        .find(|l| l["range"]["start"]["line"] == 8)
        .unwrap();
    assert_eq!(helper["command"]["title"], "1 use");
    // "▶ Run" above the example runs its function's tests (spec 10.9).
    let run = |l: &&Value| l["command"]["command"] == "kavach.run";
    let example = lens.iter().find(run).unwrap();
    assert_eq!(example["range"]["start"]["line"], 3);
    let args = example["command"]["arguments"][0].as_array().unwrap();
    assert_eq!(args[0], "test");
    assert!(
        args[1].as_str().unwrap().ends_with("orders.kav"),
        "{args:?}"
    );
    assert_eq!(args[2..], [json!("--fn"), json!("count")]);
    // And above `fn main`, the program.
    let main = p.ask(
        "src/main.kav",
        MAIN,
        &[("textDocument/codeLens", json!({}))],
    );
    let main = main[0].as_array().unwrap().iter().find(run).unwrap();
    assert_eq!(main["range"]["start"]["line"], 4);
    assert_eq!(main["command"]["arguments"][0][0], "run");
    // And above a `test` block, that block alone.
    let text = format!("{ORDERS}\ntest \"counts\" {{\n    assert count() == 1\n}}\n");
    let found = p.ask(
        "src/orders.kav",
        &text,
        &[("textDocument/codeLens", json!({}))],
    );
    let block = found[0].as_array().unwrap().iter().rev().find(run).unwrap();
    let args = block["command"]["arguments"][0].as_array().unwrap();
    assert_eq!(args[2..], [json!("--test"), json!("counts")]);
}

#[test]
fn the_call_hierarchy_goes_both_ways() {
    let p = Project::orders("calls");
    let prepared = p.ask(
        "src/orders.kav",
        ORDERS,
        &[("textDocument/prepareCallHierarchy", at(1, 8))],
    );
    let item = prepared[0][0].clone();
    assert_eq!(item["name"], "count");
    let found = p.ask(
        "src/orders.kav",
        ORDERS,
        &[
            ("callHierarchy/incomingCalls", json!({"item": item})),
            ("callHierarchy/outgoingCalls", json!({"item": item})),
        ],
    );
    let names = |v: &Value, side: &str| -> Vec<String> {
        (v.as_array().unwrap().iter())
            .map(|c| c[side]["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(
        names(&found[0], "from").contains(&"main".to_string()),
        "{}",
        found[0]
    );
    // `count` calls `helper`, and itself in its `example`.
    assert!(
        names(&found[1], "to").contains(&"helper".to_string()),
        "{}",
        found[1]
    );
}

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

/// A method called on a value is a use of the method the checker found it
/// reached: definition, hover, references, rename and the call hierarchy.
#[test]
fn a_method_call_is_a_use_of_its_method() {
    const MAIN: &str = "type Order {\n    id: Int\n\n    fn label(self) -> String {\n        \"order\"\n    }\n}\n\nfn main() {\n    const order = Order(id: 1)\n    print(order.label())\n}\n";
    let p = Project::new("methods", &[("src/main.kav", MAIN)]);
    let call = at(10, 17); // `label` in `order.label()`
    let mut references = call.clone();
    references["context"] = json!({"includeDeclaration": true});
    let mut rename = call.clone();
    rename["newName"] = json!("title");
    let found = p.ask(
        "src/main.kav",
        MAIN,
        &[
            ("textDocument/definition", call.clone()),
            ("textDocument/hover", call.clone()),
            ("textDocument/references", references),
            ("textDocument/rename", rename),
            ("textDocument/prepareCallHierarchy", call),
        ],
    );
    assert_eq!(found[0]["uri"], p.uri("src/main.kav"));
    assert_eq!(
        found[0]["range"]["start"],
        json!({"line": 3, "character": 7})
    );
    let hover = found[1]["contents"]["value"].as_str().unwrap_or("");
    for part in ["fn label(self) -> String", "1 use"] {
        assert!(hover.contains(part), "{part} in {hover}");
    }
    let lines: Vec<&Value> = (found[2].as_array().unwrap().iter())
        .map(|l| &l["range"]["start"]["line"])
        .collect();
    assert_eq!(lines, [3, 10], "the declaration, then the call");
    let edits = found[3]["changes"][p.uri("src/main.kav")]
        .as_array()
        .unwrap();
    assert_eq!(edits.len(), 2, "{}", found[3]);
    assert_eq!(found[4][0]["name"], "label");
    let calls = p.ask(
        "src/main.kav",
        MAIN,
        &[
            ("callHierarchy/incomingCalls", json!({"item": found[4][0]})),
            ("textDocument/prepareCallHierarchy", at(8, 4)),
        ],
    );
    assert_eq!(calls[0][0]["from"]["name"], "main", "{}", calls[0]);
    let outgoing = p.ask(
        "src/main.kav",
        MAIN,
        &[("callHierarchy/outgoingCalls", json!({"item": calls[1][0]}))],
    );
    let to: Vec<&Value> = (outgoing[0].as_array().unwrap().iter())
        .map(|c| &c["to"]["name"])
        .collect();
    assert!(to.contains(&&json!("label")), "{}", outgoing[0]);
}

/// A file with its own `Channel` (spec 1.15): hover and completion show
/// that one there, and Kavach's elsewhere.
#[test]
fn an_own_channel_is_the_files_own_in_the_editor() {
    let tv = "/// One on the air.\npub type Channel {\n    pub name: String\n}\n\npub fn first() -> Channel {\n    Channel(name: \"News\")\n}\n";
    let main = "use tv\n\nfn main() {\n    const (put, take) = Channel<Int>(capacity: 1)\n    put.put(1)\n    print(take.try_take(), tv.first().name)\n}\n";
    let p = Project::new("own-channel", &[("src/main.kav", main), ("src/tv.kav", tv)]);
    let (hover, complete) = ("textDocument/hover", "textDocument/completion");
    let found = p.ask("src/tv.kav", tv, &[(hover, at(6, 6)), (complete, at(6, 6))]);
    let text = found[0]["contents"]["value"].as_str().unwrap();
    assert!(text.contains("One on the air."), "{text}");
    let channels = |answer: &Value| labels(answer).iter().filter(|l| *l == "Channel").count();
    assert_eq!(channels(&found[1]), 1);
    let found = p.ask(
        "src/main.kav",
        main,
        &[(hover, at(3, 26)), (complete, at(3, 26))],
    );
    assert!(!found[0].to_string().contains("on the air"), "{}", found[0]);
    let items = found[1]["items"].as_array().unwrap();
    let alone = |i: &&Value| i["label"] == "Channel" && i["additionalTextEdits"].is_null();
    assert_eq!(items.iter().filter(alone).count(), 1);
}
