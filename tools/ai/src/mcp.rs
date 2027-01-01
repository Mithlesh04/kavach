// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach mcp` (spec 13.8): a Model Context Protocol server on stdin and
//! stdout, so any AI assistant can call the Kavach tools directly. It has
//! one tool, which takes a command line (decision 0333). It runs locally;
//! code never leaves the machine.

use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// What an assistant reads once, at the start: every word of it costs.
const DESCRIPTION: &str = "Find, read, change and run Kavach code. `cmd` is one command:
o <place>... [--short]: outline, no function bodies
f <text> [--comments]: find declarations by name
u <name>: uses of a name
r <place>...: read lines; the #mark it gives is needed to change lines
n <place> [--kinds]: count lines, or functions, types, tests, contracts
q uses|fails|type <name>: who can touch or fail with it; a type's members
context <name> [--budget N]: code and the outline of what it uses
e replace|before|after|delete <place>: change it, new code in `code`
e -: several changes in `code`: `>>> replace <place>`, its code, ..., last `>>> end`
rename <name> <new>; mv <from> <to>; rm <file or name>: every use follows
c: check; x [-- args]: run; t [place]: test; v \"<expression>\": its value
p 40-80, p --find <text>: more of the last x, t, c or v output
fix; fmt
A place: orders.total, Order.amount, orders, src/orders.kav, orders:40-80#a3f1, orders.total/sig, /doc, /body, /uses, /require, /ensure, /example, Order/invariant, Seller/can, orders/use. before or after /body: inside its braces.
Changes are saved only when the program compiles.";

/// The commands it takes, short and long: none that publishes, spends or
/// answers for a person, as `approve` does.
const COMMANDS: &str = "o outline f find u callers r read n count q query context e edit \
    rename mv move rm delete c check x run t test v eval p output fix fmt";

/// Those whose answer is made short (spec 13.14).
const LONG_ANSWERS: &[&str] = &["check", "run", "test", "eval"];

/// Serves MCP requests, one JSON message per line, until `input` ends; the
/// tool's commands are run by `program`, this `kavach`.
pub fn serve(program: &Path, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(request) => handle(program, &request),
            Err(e) => Some(
                json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": e.to_string()}}),
            ),
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// The reply to one message; `None` for notifications.
fn handle(program: &Path, request: &Value) -> Option<Value> {
    let id = request.get("id")?.clone();
    let method = request["method"].as_str().unwrap_or("");
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": request["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "kavach", "version": env!("CARGO_PKG_VERSION")},
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": [tool()]})),
        "tools/call" => Ok(call(
            program,
            &request["params"]["name"],
            &request["params"]["arguments"],
        )),
        _ => Err(json!({"code": -32601, "message": format!("unknown method `{method}`")})),
    };
    Some(match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(error) => json!({"jsonrpc": "2.0", "id": id, "error": error}),
    })
}

fn tool() -> Value {
    let text = |description: &str| json!({"type": "string", "description": description});
    json!({
        "name": "kavach",
        "description": DESCRIPTION,
        "inputSchema": {
            "type": "object",
            "properties": {
                "cmd": text("The command, as `r orders.total`"),
                "code": text("The new code, for `e`"),
                "dir": text("The project's folder, if it isn't the current one"),
            },
            "required": ["cmd"],
        },
    })
}

/// Runs the tool; failures are reported as tool errors, not protocol
/// errors.
fn call(program: &Path, name: &Value, args: &Value) -> Value {
    let outcome = match name.as_str() {
        Some("kavach") => command(program, args),
        _ => Err(format!("unknown tool {name}: there is one, `kavach`")),
    };
    let (text, failed) = match outcome {
        Ok((text, worked)) => (text, !worked),
        Err(text) => (text, true),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": failed})
}

/// What `program`, this `kavach`, says to the command, and whether it
/// worked.
fn command(program: &Path, args: &Value) -> Result<(String, bool), String> {
    let text = |key: &str| args[key].as_str().unwrap_or("");
    let mut words = words(text("cmd"))?;
    if words.first().is_some_and(|w| w == "kavach" || w == "kv") {
        words.remove(0);
    }
    let Some(name) = words.first().cloned() else {
        return Err("missing argument `cmd`".to_string());
    };
    if matches!(name.as_str(), "v" | "eval") {
        words = evaluating(text("cmd"), words);
    }
    if !COMMANDS.split_whitespace().any(|c| c == name) {
        return Err(format!("`{name}` isn't offered here: a person runs it"));
    }
    if words.iter().any(|w| w == "--real-ai") {
        return Err("`--real-ai` costs money: a person runs it".to_string());
    }
    if LONG_ANSWERS.contains(&name.as_str()) && words.get(1).is_none_or(|w| w != "--short") {
        words.insert(1, "--short".to_string());
    }
    let mut command = Command::new(program);
    command
        .args(&words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if !text("dir").is_empty() {
        command.current_dir(text("dir"));
    }
    let said = |e: std::io::Error| format!("can't run `{name}`: {e}");
    let mut child = command.spawn().map_err(said)?;
    if let Some(mut input) = child.stdin.take() {
        // One that reads no code may have ended.
        let _ = input.write_all(text("code").as_bytes());
    }
    let out = child.wait_with_output().map_err(said)?;
    let all = [out.stdout, out.stderr].concat();
    Ok((
        String::from_utf8_lossy(&all).into_owned(),
        out.status.success(),
    ))
}

/// The `words` of `line`, an `eval`, with its expression whole when it is
/// written with no quotes around it: `v total("a b") + 1`.
fn evaluating(line: &str, mut words: Vec<String>) -> Vec<String> {
    let mut rest = line.trim();
    let mut options = 0;
    let next = |rest: &mut &str| {
        let (word, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        *rest = after.trim_start();
        word.to_string()
    };
    // `kavach v`, `v`.
    if !matches!(next(&mut rest).as_str(), "v" | "eval") {
        next(&mut rest);
    }
    while rest.starts_with("--") {
        options += 1;
        if next(&mut rest) != "--short" {
            next(&mut rest);
            options += 1;
        }
    }
    let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
    let quoted = quote.is_some_and(|q| rest.len() > 1 && rest.ends_with(q));
    if !rest.is_empty() && !(quoted && words.len() == options + 2) {
        words.truncate(options + 1);
        words.push(rest.to_string());
    }
    words
}

/// `line` in words, as a shell makes them: `"a b"` and `'a b'` are one,
/// and `\\"` in the first is a quote. Any other `\\` is itself, as in a
/// path on Windows.
fn words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('"'), '\\') if matches!(chars.peek(), Some('"' | '\\')) => {
                word.get_or_insert_default().extend(chars.next());
            }
            (Some(q), _) if c == q => quote = None,
            (None, '"' | '\'') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None, _) if c.is_whitespace() => out.extend(word.take()),
            _ => word.get_or_insert_default().push(c),
        }
    }
    if let Some(q) = quote {
        return Err(format!("a {q} in `cmd` has no end"));
    }
    out.extend(word);
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_command_line_is_split_as_a_shell_does() {
        for (line, words) in [
            (
                "r orders.total  cart:3",
                &["r", "orders.total", "cart:3"][..],
            ),
            (r#"v "f(\"a b\")""#, &["v", "f(\"a b\")"]),
            (r#"v 'f("a\n")'"#, &["v", r#"f("a\n")"#]),
            (r"r src\orders.kav", &["r", r"src\orders.kav"]),
            (r#"f """#, &["f", ""]),
            ("", &[]),
        ] {
            assert_eq!(super::words(line).unwrap(), words, "{line}");
        }
        assert!(super::words("v \"a").is_err());
    }

    #[test]
    fn an_expression_needs_no_quotes_around_it() {
        for (line, words) in [
            (r#"v "f(1)""#, &["v", "f(1)"][..]),
            (r#"v 'f("a")'"#, &["v", r#"f("a")"#]),
            ("v 1 + 1", &["v", "1 + 1"]),
            (r#"eval f("a  b")"#, &["eval", r#"f("a  b")"#]),
            (r#"v "a" + "b""#, &["v", r#""a" + "b""#]),
            (r#"v "a".upper()"#, &["v", r#""a".upper()"#]),
            (
                r#"v --in cart tax(1, 2)"#,
                &["v", "--in", "cart", "tax(1, 2)"],
            ),
            (r#"v --in cart "tax(1)""#, &["v", "--in", "cart", "tax(1)"]),
            ("v --short 1 - 2", &["v", "--short", "1 - 2"]),
            ("v", &["v"]),
        ] {
            let split = super::words(line).unwrap();
            assert_eq!(super::evaluating(line, split), words, "{line}");
        }
    }
}
