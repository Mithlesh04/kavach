// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-plugin-host` (spec 8.10, decision 0219): the program a plugin
//! runs in. It locks itself into the sandbox before it reads anything,
//! then reads the game's first line (the plugin and what to check it
//! with), checks the plugin, and answers the game's calls one at a time,
//! each a line of JSON. A capability the plugin calls is asked of the
//! game in a line of its own, whose answer comes back the same way.

use kavach_driver::plugins::{Load, child_sources, rejected, reply_text};
use kavach_runtime_core::json::{self, Tree};
use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::rc::Rc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let memory = (args.iter().position(|a| a == "--memory"))
        .and_then(|i| args.get(i + 1))
        .and_then(|m| m.parse().ok())
        .unwrap_or(64 << 20);
    if let Err(why) = kavach_runtime_process::sandbox::process(memory) {
        eprintln!("the sandbox couldn't be made: {why}");
        std::process::exit(3);
    }
    // The plugin runs on a thread with room for deep calls, started
    // before the last lock, which allows no more threads.
    let worker = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(serve);
    let code = match worker {
        Ok(w) => w.join().unwrap_or(101),
        Err(e) => {
            eprintln!("the sandbox couldn't be made: {e}");
            3
        }
    };
    std::process::exit(code);
}

/// Prints one line to the game.
fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

fn rejected_line(errors: &[String]) -> String {
    let errors = errors.iter().map(|e| Tree::Text(e.clone())).collect();
    reply_text("Rejected", vec![("errors", Tree::Array(errors))])
}

/// The value of `{"<name>": {"<field>": …}}`.
fn part(line: &str, name: &str, field: &str) -> Option<Tree> {
    let tree = json::parse(line, &json::Limits::default()).ok()?;
    let find = |t: &Tree, key: &str| match t {
        Tree::Object(f) => f.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()),
        _ => None,
    };
    find(&find(&tree, name)?, field)
}

fn text(t: Option<Tree>) -> String {
    match t {
        Some(Tree::Text(s)) => s,
        _ => String::new(),
    }
}

fn serve() -> i32 {
    if let Err(why) = kavach_runtime_process::sandbox::thread() {
        eprintln!("the sandbox couldn't be made: {why}");
        return 3;
    }
    if std::env::args().any(|a| a == "--probe-sandbox") {
        probe();
        return 0;
    }
    let input = Rc::new(RefCell::new(std::io::stdin().lock()));
    let read = {
        let input = input.clone();
        move || {
            let mut line = String::new();
            match input.borrow_mut().read_line(&mut line) {
                Ok(1..) => Some(line.trim_end().to_string()),
                _ => None,
            }
        }
    };
    let Some(first) = read() else { return 0 };
    let Some(load) = Load::read(&first) else {
        say(&rejected_line(&[
            "the game's first line couldn't be read".into()
        ]));
        return 0;
    };
    let (sources, mut errors) = child_sources(&load);
    let options = kavach_driver::Options {
        defaults: vec![(String::new(), Vec::new())],
        ..Default::default()
    };
    let compiled = kavach_driver::compile_sources(sources, options);
    errors.extend(rejected(&compiled, &load));
    if !errors.is_empty() {
        say(&rejected_line(&errors));
        return 0;
    }
    say(&reply_text("Loaded", Vec::new()));
    let ask_read = read.clone();
    let ask = Box::new(move |call: &str, args: String| {
        let fields = vec![
            ("call", Tree::Text(call.into())),
            ("args", Tree::Text(args)),
        ];
        say(&reply_text("Ask", fields));
        match ask_read() {
            Some(line) => text(part(&line, "Answer", "json")),
            // The game has gone: so does the plugin.
            None => std::process::exit(0),
        }
    });
    let outcome = kavach_interp::serve_plugin(&compiled, "mod_code", &load.name, ask, |calls| {
        while let Some(line) = read() {
            let method = text(part(&line, "Call", "method"));
            let args = text(part(&line, "Call", "args"));
            let reply = calls.call(&method, &args, load.steps);
            say(&reply_text("Reply", vec![("json", Tree::Text(reply))]));
        }
    });
    match outcome {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("{why}");
            101
        }
    }
}

/// For the tests (`tools/cli/tests/plugins.rs`): what the sandbox
/// refuses, given a file of the user's and a port listening on this
/// machine. On Linux the network or a program ends this one.
fn probe() {
    let args: Vec<String> = std::env::args().collect();
    let at = args
        .iter()
        .position(|a| a == "--probe-sandbox")
        .unwrap_or(0);
    let (file, port) = (
        args.get(at + 1).cloned().unwrap_or_default(),
        args.get(at + 2),
    );
    say(if std::fs::read(&file).is_ok() {
        "file: read"
    } else {
        "file: refused"
    });
    let port: u16 = port.and_then(|p| p.parse().ok()).unwrap_or(9);
    let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let net = std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(2));
    say(if net.is_ok() {
        "net: connected"
    } else {
        "net: refused"
    });
    let ran = std::process::Command::new("whoami").output().is_ok();
    say(if ran {
        "process: started"
    } else {
        "process: refused"
    });
}
