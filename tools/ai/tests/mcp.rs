// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The MCP server answers the protocol and runs the tools (spec 13.8).

use serde_json::{Value, json};
use std::path::Path;

/// Sends `requests` (one per line) and returns the replies.
fn exchange(requests: &[Value]) -> Vec<Value> {
    let input: String = requests.iter().map(|r| format!("{r}\n")).collect();
    let mut output = Vec::new();
    kavach_ai::serve(input.as_bytes(), &mut output).unwrap();
    String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn example(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
        .to_string_lossy()
        .to_string()
}

#[test]
fn speaks_the_protocol() {
    let replies = exchange(&[
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "nonsense"}),
    ]);
    assert_eq!(replies.len(), 3, "notifications get no reply");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "kavach");
    let tools: Vec<&str> = replies[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        tools,
        [
            "kavach_outline",
            "kavach_query",
            "kavach_context",
            "kavach_check",
            "kavach_run",
            "kavach_test",
            "kavach_edit"
        ]
    );
    assert_eq!(replies[2]["error"]["code"], -32601);
    assert_eq!(
        exchange(&[json!("not an object")]).len(),
        0,
        "a message without an id is a notification"
    );
}

#[test]
fn runs_the_tools() {
    let call = |name: &str, args: Value| {
        let reply = &exchange(&[
            json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": name, "arguments": args}}),
        ])[0];
        (
            reply["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .to_string(),
            reply["result"]["isError"].as_bool().unwrap(),
        )
    };
    let errors = example("03-errors/errors.kav");

    let (outline, failed) = call("kavach_outline", json!({"file": errors}));
    assert!(!failed && outline.contains("fn parse_age(text: String) -> Int ! AgeError { … }"));

    let (run, failed) = call("kavach_run", json!({"file": errors}));
    assert!(!failed && run.starts_with("exit code: 0") && run.contains("age = 31"));

    let (context, _) = call(
        "kavach_context",
        json!({"file": errors, "name": "age_next_year", "budget": 500}),
    );
    assert!(
        context.contains("const age = try parse_age(text)") && context.contains("type AgeError")
    );

    let (message, failed) = call("kavach_query", json!({"file": errors}));
    assert!(failed && message.contains("missing argument `kind`"));
}

#[test]
fn a_run_that_never_ends_is_stopped() {
    let dir = std::env::temp_dir().join(format!("kavach-mcp-limit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    std::fs::write(
        &file,
        "fn main() {\n    let n = 0\n    while true {\n        n += 1\n    }\n}\n",
    )
    .unwrap();
    let started = std::time::Instant::now();
    let reply = &exchange(&[json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": {"name": "kavach_run", "arguments": {"file": file.to_str().unwrap(), "time_limit": 1}}})])
        [0];
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.starts_with("stopped: it ran longer than 1 second,")
            && text.contains("exit code: 124"),
        "{text}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    let _ = std::fs::remove_dir_all(&dir);
}

/// `kavach_check` compiles a project's file as `kavach check` does: with
/// the project's other modules, so `use shop` is no error.
#[test]
fn a_project_checks_as_the_cli_checks_it() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(
            "../../tests/conformance/10-modules/a-modules-members-are-what-it-offers/src/main.kav",
        )
        .to_string_lossy()
        .to_string();
    let reply = &exchange(&[json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
        "params": {"name": "kavach_check", "arguments": {"file": file}}})])[0];
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    // Warnings only, as `kavach check` gives: `shop` offers more than
    // `main` uses.
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains(r#""code":"unused""#), "{text}");
    assert!(!text.contains(r#""severity":"error""#), "{text}");
}

/// `kavach_edit` changes a file by a declaration's name, and leaves it
/// alone when the program would not compile.
#[test]
fn an_edit_is_saved_only_when_it_compiles() {
    let dir = std::env::temp_dir().join(format!("kavach-mcp-edit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("one.kav");
    std::fs::write(
        &file,
        "fn half(n: Int) -> Int {\n    n / 2\n}\n\nfn main() {\n    print(half(4))\n}\n",
    )
    .unwrap();
    let edit = |kind: &str, text: &str| {
        let arguments = json!({"kind": kind, "name": "half", "text": text, "file": file});
        let reply = &exchange(&[json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": {"name": "kavach_edit", "arguments": arguments}})])[0];
        let result = &reply["result"];
        let text = result["content"][0]["text"].as_str().unwrap().to_string();
        (result["isError"] == true, text)
    };
    let (failed, text) = edit("replace", "fn half(n: Int) -> Int { \"no\" }");
    assert!(failed && text.contains("nothing was changed"), "{text}");
    assert!(std::fs::read_to_string(&file).unwrap().contains("n / 2"));
    let (failed, text) = edit("rename", "halved");
    assert!(!failed && text.contains("one.kav: 2 changes"), "{text}");
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("print(halved(4))")
    );
    assert!(edit("move", "x").0);
    let _ = std::fs::remove_dir_all(&dir);
}
