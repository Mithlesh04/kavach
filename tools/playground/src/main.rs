// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The playground's engine (decisions 0078 and 0170). With no
//! arguments it reads a Kavach program on standard input, checks it with
//! the same pipeline every tool uses, and writes the messages as JSON on
//! standard output. With `run <file>` it runs the program in the file
//! (`run.rs`). The docs site builds it for `wasm32-wasip1` and runs it in
//! the reader's browser; natively it works the same, so it can be tested
//! with `cargo test`.

mod run;

use kavach_driver::{Options, Severity, compile, render};
use kavach_runtime_core::json::{Tree, write};
use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [mode, path] if mode == "run" => return ExitCode::from(run::run(path)),
        _ => {
            eprintln!("usage: kavach-playground [run <file>]");
            return ExitCode::from(2);
        }
    }
    let mut src = String::new();
    if std::io::stdin().read_to_string(&mut src).is_err() {
        print!("{}", write(&answer(Err("the input isn't UTF-8 text")), 0));
        return ExitCode::SUCCESS;
    }
    print!("{}", write(&answer(Ok(&src)), 0));
    ExitCode::SUCCESS
}

/// The engine's whole answer: the messages, or why there are none.
fn answer(src: Result<&str, &str>) -> Tree {
    match src {
        Err(why) => Tree::Object(vec![("failed".to_string(), Tree::Text(why.to_string()))]),
        Ok(src) => {
            let compiled = compile(src, "playground.kav", Options::default());
            let messages = compiled.messages.iter().map(|m| message(src, m)).collect();
            Tree::Object(vec![("messages".to_string(), Tree::Array(messages))])
        }
    }
}

/// One message: its severity, its byte range in the source, its text,
/// and the full rendering the CLI would print.
fn message(src: &str, m: &kavach_driver::Message) -> Tree {
    let severity = match m.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    Tree::Object(vec![
        ("severity".to_string(), Tree::Text(severity.to_string())),
        ("start".to_string(), Tree::Int(i64::from(m.span.start))),
        ("end".to_string(), Tree::Int(i64::from(m.span.end))),
        ("text".to_string(), Tree::Text(m.text.clone())),
        (
            "rendered".to_string(),
            Tree::Text(render(src, "playground.kav", m)),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_good_program_has_no_messages() {
        let json = write(&answer(Ok("print(\"hi\")\n")), 0);
        assert_eq!(json, r#"{"messages":[]}"#);
    }

    #[test]
    fn an_error_is_reported_with_its_place() {
        let src = "print(missing)\n";
        let json = write(&answer(Ok(src)), 0);
        assert!(json.contains(r#""severity":"error""#), "{json}");
        assert!(json.contains(r#""start":"#), "{json}");
    }
}
