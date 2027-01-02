// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach mcp` (spec 13.8): a Model Context Protocol server on stdin and
//! stdout, so any AI assistant can call the Kavach tools directly. It has
//! one tool, which takes a command line (decision 0333). It runs locally;
//! code never leaves the machine.

use crate::line::{Runs, run_line};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;

/// What an assistant reads once, at the start: every word of it costs.
const DESCRIPTION: &str = "Find, read, change and run Kavach code. `cmd` is a command, or several: `f total | r` reads what it finds, `a && b`, `a ; b`:
o <place>... [--short]: outline, no function bodies
f <text> [--comments]: find declarations by name
u <name>: uses of a name
r <place>... [--find <text>]: read lines; the #mark it gives is needed to change lines
n <place> [--kinds]: count lines, or functions, types, tests, contracts
q uses|fails|type <name>: who can touch or fail with it; a type's members
context <name> [--budget N]: code and the outline of what it uses
e replace|before|after|delete <place>: change it, new code in `code`
e text <place> '<old>' '<new>': change a text that is there once; no reading before it
e -: several changes in `code`: `>>> replace <place>`, its code, ..., last `>>> end`
rename <name> <new>; mv <from> <to>; rm <file or name>: every use follows
c: check; x [-- args]: run; t [place]: test; v \"<expression>\": its value
p 40-80, p --find <text>: more of the last x, t, c or v output
fix; fmt
A place: orders.total, Order.amount, orders, src/orders.kav, orders:40-80#a3f1, orders.total/sig, /doc, /body, /uses, /require, /ensure, /example, Order/invariant, Seller/can, orders/use. before or after /body: inside its braces.
Changes are saved only when the program compiles.";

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
    if text("cmd").trim().is_empty() {
        return Err("missing argument `cmd`".to_string());
    }
    let runs = Runs {
        program,
        code: text("code"),
        dir: text("dir"),
    };
    run_line(text("cmd"), &runs)
}
