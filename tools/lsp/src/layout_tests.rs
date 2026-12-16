// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The server in projects of the usual layout and of their own (spec
//! 10.3, decision 0305): a module open in the editor is checked with its
//! program, also file by file while typing (13.12).

use crate::editor_tests::Project;
use crate::tests::{notify, request, run};
use serde_json::{Value, json};

const MAIN: &str = "use orders\n\nfn main() {\n    print(orders.count())\n}\n";
const ORDERS: &str = "pub fn count() -> Int {\n    1\n}\n";

/// Each layout's section, main file, module and tests file.
const LAYOUTS: [(&str, &str, &str, &str); 3] = [
    ("", "src/main.kav", "src/orders.kav", "tests/story.kav"),
    (
        "[layout]\nsource = \"the app\"\nmain = \"cmd/start.kav\"\ntests = \"checks\"\n",
        "the app/cmd/start.kav",
        "the app/orders.kav",
        "checks/story.kav",
    ),
    (
        "[layout]\nsource = \".\"\n",
        "main.kav",
        "orders.kav",
        "tests/story.kav",
    ),
];

/// The last diagnostics sent for `uri`, as their codes; `None` if none
/// were sent.
fn codes(sent: &[Value], uri: &str) -> Option<Vec<String>> {
    let last = (sent.iter())
        .rfind(|m| m["params"]["uri"] == *uri && m["params"]["diagnostics"].is_array())?;
    let list = last["params"]["diagnostics"].as_array()?;
    Some(
        list.iter()
            .map(|d| d["code"].as_str().unwrap_or("").to_string())
            .collect(),
    )
}

#[test]
fn a_module_is_checked_with_its_program_in_every_layout() {
    for (i, (layout, main, orders, story)) in LAYOUTS.into_iter().enumerate() {
        let toml = format!("[package]\nname = \"demo\"\n\n{layout}");
        let p = Project::new(
            &format!("lay out {i}"),
            &[
                ("kavach.toml", &toml),
                (main, MAIN),
                (orders, ORDERS),
                (story, "fn broken( {\n"),
            ],
        );
        let open = |file: &str, text: &str| {
            let document = json!({"uri": p.uri(file), "version": 1, "text": text});
            notify("textDocument/didOpen", json!({"textDocument": document}))
        };
        let change = |text: &str| {
            let document = json!({"uri": p.uri(orders), "version": 2});
            let changes = json!([{"text": text}]);
            notify(
                "textDocument/didChange",
                json!({"textDocument": document, "contentChanges": changes}),
            )
        };
        let (sent, _) = run(&[
            request(1, "initialize", json!({})),
            open(orders, ORDERS),
            request(
                2,
                "textDocument/references",
                json!({"textDocument": {"uri": p.uri(orders)}, "position": {"line": 0, "character": 8}, "context": {"includeDeclaration": false}}),
            ),
            // Only a body changed: this file is checked alone.
            change("pub fn count() -> Int {\n    \"one\"\n}\n"),
            // A declaration changed: the main file's call is wrong too.
            change("pub fn count(n: Int) -> Int {\n    n\n}\n"),
        ]);
        // Used by the main file, so it isn't an unused `pub fn`.
        let uses = sent.iter().find(|m| m["id"] == 2).unwrap();
        assert_eq!(uses["result"][0]["uri"], p.uri(main), "{layout}: {uses}");
        assert_eq!(codes(&sent, &p.uri(orders)), Some(vec![]), "{layout}");
        let of_main = codes(&sent, &p.uri(main)).unwrap_or_default();
        assert_eq!(of_main.len(), 1, "{layout}: {of_main:?}");
        // A file of the tests folder is no part of the program.
        assert_eq!(codes(&sent, &p.uri(story)), None, "{layout}");
    }
}

/// A story in the tests folder is checked with the project's modules (spec
/// 11.8), as `kavach check tests/story.kav` checks it.
#[test]
fn a_story_is_checked_with_its_project() {
    for (i, (layout, main, orders, story)) in LAYOUTS.into_iter().enumerate() {
        let toml = format!("[package]\nname = \"demo\"\n\n{layout}");
        let text = "use orders\n\ntest \"one\" {\n    assert orders.count() == 1\n}\n";
        let files = [
            ("kavach.toml", &*toml),
            (main, MAIN),
            (orders, ORDERS),
            (story, text),
        ];
        let p = Project::new(&format!("story {i}"), &files);
        let checked = |text: &str| {
            let document = json!({"uri": p.uri(story), "version": 1, "text": text});
            let (sent, _) = run(&[
                request(1, "initialize", json!({})),
                notify("textDocument/didOpen", json!({"textDocument": document})),
            ]);
            codes(&sent, &p.uri(story))
        };
        assert_eq!(checked(text), Some(vec![]), "{layout}");
        let wrong = checked(&text.replace("count()", "cuont()"));
        assert_eq!(wrong, Some(vec!["unknown-name".into()]), "{layout}");
    }
}

/// A wrong `[layout]` is shown, and the file still checked alone.
#[test]
fn a_wrong_layout_is_shown() {
    let toml = "[package]\nname = \"demo\"\n\n[layout]\nsource = \"app\"\n";
    let p = Project::new(
        "wrong-layout",
        &[("kavach.toml", toml), ("src/one.kav", "")],
    );
    let document = json!({"uri": p.uri("src/one.kav"), "text": "fn main() {\n}\n"});
    let (sent, _) = run(&[
        request(1, "initialize", json!({})),
        notify("textDocument/didOpen", json!({"textDocument": document})),
    ]);
    let all = format!("{sent:?}");
    assert!(
        all.contains("there is no such folder beside kavach.toml"),
        "{all}"
    );
}

/// A long text file that `[limits] include` names is shown on the document
/// checked, as the editor may never open that file (spec 12.1).
#[test]
fn a_long_text_file_is_shown_on_the_document() {
    let toml = "[limits]\nfile_lines = 3\ninclude = [\"**/*.kav\", \"docs/*.md\"]\n";
    let main = "fn main() {\n}\n";
    let p = Project::new(
        "counted",
        &[
            ("kavach.toml", toml),
            ("src/main.kav", main),
            ("docs/guide.md", "1\n2\n3\n4\n"),
        ],
    );
    let document = json!({"uri": p.uri("src/main.kav"), "text": main});
    let (sent, _) = run(&[
        request(1, "initialize", json!({})),
        notify("textDocument/didOpen", json!({"textDocument": document})),
    ]);
    let shown = codes(&sent, &p.uri("src/main.kav"));
    assert_eq!(shown, Some(vec!["too-long".to_string()]));
    assert!(format!("{sent:?}").contains("docs/guide.md: guide.md has 4 lines (limit 3)"));
}
