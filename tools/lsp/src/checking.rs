// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Checks on a thread of their own, so the server answers the editor
//! (hover, completion, colors) while a file is being checked. What a
//! check found comes back as an event among the editor's messages
//! (`rpc::Event`), and is published only if nothing changed since.

use crate::Checked;
use crate::rpc::Event;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

/// A document to check, as it was at `version`, with the text of every
/// open document by its absolute path.
pub(crate) struct Job {
    pub(crate) uri: String,
    pub(crate) path: String,
    pub(crate) text: String,
    pub(crate) open: Vec<(PathBuf, String)>,
    pub(crate) version: u64,
    /// Checked file by file (`quick.rs`).
    pub(crate) quick: bool,
    /// Not saved yet: `path` is its URI, and it is checked alone.
    pub(crate) alone: bool,
}

/// A check done; `checked` is `None` when a newer job for the same
/// document made it pointless, and an error when the check panicked
/// (the panic's message).
pub(crate) struct Done {
    pub(crate) uri: String,
    pub(crate) path: String,
    pub(crate) version: u64,
    pub(crate) quick: bool,
    pub(crate) checked: Option<Result<Checked, String>>,
}

/// The checking thread's stack: as big as the one `kavach check` gives
/// the compiler, which walks expressions recursively (spec 1.8 sets no
/// limit on how deep one is).
const STACK: usize = 256 * 1024 * 1024;

/// Starts the checking thread: it takes jobs from the channel returned,
/// and sends what it found to `events`.
pub(crate) fn start(events: Sender<Event>) -> Sender<Job> {
    let (to, jobs) = channel();
    let thread = std::thread::Builder::new()
        .name("kavach-lsp-check".into())
        .stack_size(STACK)
        .spawn(move || work(jobs, events));
    if let Err(e) = thread {
        eprintln!("kavach lsp: can't start the checking thread: {e}");
    }
    to
}

/// Runs `f`; a panic in it becomes an error holding its message, so the
/// server lives on and can say what happened.
pub(crate) fn caught<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|panic| {
        match (panic.downcast_ref::<&str>(), panic.downcast_ref::<String>()) {
            (Some(s), _) => (*s).to_string(),
            (_, Some(s)) => s.clone(),
            _ => "no message".to_string(),
        }
    })
}

fn work(jobs: Receiver<Job>, events: Sender<Event>) {
    let mut outlines = crate::quick::Outlines::default();
    while let Ok(job) = jobs.recv() {
        // Jobs that came while the last check ran: each document is
        // checked once, at its newest version.
        let mut batch = vec![job];
        batch.extend(jobs.try_iter());
        let newer = |j: &Job| {
            batch
                .iter()
                .any(|k| k.uri == j.uri && k.version > j.version)
        };
        let skip: Vec<bool> = batch.iter().map(newer).collect();
        for (job, skip) in batch.into_iter().zip(skip) {
            // One left out is still sent: the server counts it as done.
            let checked = (!skip).then(|| {
                let checked = caught(|| check(&job, &mut outlines));
                if checked.is_err() {
                    // A panic may have left them half-built.
                    outlines = crate::quick::Outlines::default();
                }
                checked
            });
            let done = Done {
                uri: job.uri,
                path: job.path,
                version: job.version,
                quick: job.quick,
                checked,
            };
            if events.send(Event::Checked(Box::new(done))).is_err() {
                return;
            }
        }
    }
}

fn check(job: &Job, outlines: &mut crate::quick::Outlines) -> Checked {
    if job.alone {
        return Arc::new(crate::diagnostics::check_alone(&job.path, &job.text));
    }
    let quick = job.quick.then_some(outlines);
    Arc::new(crate::diagnostics::check(
        &job.path,
        &job.text,
        |p| {
            let full = std::fs::canonicalize(p).ok()?;
            job.open
                .iter()
                .find(|(path, _)| *path == full)
                .map(|(_, text)| text.clone())
        },
        quick,
    ))
}

#[cfg(test)]
mod tests {
    use crate::rpc;
    use serde_json::{Value, json};

    const URI: &str = "file:///tmp/kavach-lsp-thread.kav";

    /// The editor's messages, framed as on the wire.
    fn wire(messages: &[Value]) -> std::io::Cursor<Vec<u8>> {
        let mut bytes = Vec::new();
        for m in messages {
            rpc::write(&mut bytes, m).unwrap();
        }
        std::io::Cursor::new(bytes)
    }

    fn published(output: &[u8]) -> Vec<String> {
        let mut rest = output;
        let mut out = Vec::new();
        while let Some(m) = rpc::read(&mut rest).unwrap() {
            let m = m.unwrap();
            if m["method"] == "textDocument/publishDiagnostics" {
                out.push(m["params"]["diagnostics"].to_string());
            }
        }
        out
    }

    /// Checked on the checking thread, and published even though the
    /// input ended before the check did.
    #[test]
    fn a_check_on_its_own_thread_is_published() {
        let input = wire(&[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
            json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
                "textDocument": {"uri": URI, "text": "print(missing)\n"}}}),
        ]);
        let mut output = Vec::new();
        crate::serve_from(&mut rpc::Threaded::new(input), &mut output).unwrap();
        let out = published(&output);
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(out[0].contains("`missing`"), "{out:?}");
    }

    /// A program nested as deep as `kavach check` takes is checked on
    /// the checking thread, without running out of stack.
    #[test]
    fn a_deep_program_is_checked() {
        let depth = 2000;
        let text = format!("print({}1{})\n", "(".repeat(depth), ")".repeat(depth));
        let input = wire(&[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
            json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
                "textDocument": {"uri": URI, "text": text}}}),
        ]);
        let mut output = Vec::new();
        crate::serve_from(&mut rpc::Threaded::new(input), &mut output).unwrap();
        assert_eq!(published(&output), ["[]"]);
    }

    /// A file not saved yet is checked alone, on the checking thread or
    /// not.
    #[test]
    fn an_untitled_file_gets_diagnostics() {
        let open = json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
            "textDocument": {"uri": "untitled:Untitled-1", "text": "print(missing)\n"}}});
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
        let mut threaded = Vec::new();
        let input = wire(&[init.clone(), open.clone()]);
        crate::serve_from(&mut rpc::Threaded::new(input), &mut threaded).unwrap();
        let mut plain = Vec::new();
        crate::serve(wire(&[init, open]), &mut plain).unwrap();
        for output in [threaded, plain] {
            let out = published(&output);
            assert_eq!(out.len(), 1, "{out:?}");
            assert!(out[0].contains("`missing` is not defined"), "{out:?}");
        }
    }

    /// A panic becomes an error with its message.
    #[test]
    fn a_panic_is_caught() {
        assert_eq!(super::caught(|| 1), Ok(1));
        let found = super::caught(|| -> u8 { panic!("checker bug {}", 7) });
        assert_eq!(found, Err("checker bug 7".to_string()));
    }

    /// A check that panicked is published as one internal error, and
    /// the server goes on.
    #[test]
    fn a_crashed_check_is_an_internal_error() {
        let mut server = crate::Server::default();
        let open = json!({"textDocument": {"uri": URI, "text": "print(1)\n"}});
        server.notification("textDocument/didOpen", &open);
        server.dirty.clear();
        server.pending = 1;
        let done = super::Done {
            uri: URI.to_string(),
            path: "/tmp/kavach-lsp-thread.kav".to_string(),
            version: server.version,
            quick: false,
            checked: Some(Err("checker bug".to_string())),
        };
        let out = server.done(done);
        assert_eq!(out.len(), 1, "{out:?}");
        let message = out[0]["params"]["diagnostics"][0]["message"]
            .as_str()
            .unwrap();
        assert!(message.contains("internal error"), "{message}");
        assert!(message.contains("checker bug"), "{message}");
        assert_eq!(server.pending, 0);
    }

    /// A check of a text that changed since is not published: the
    /// document is checked again.
    #[test]
    fn a_stale_check_is_done_again() {
        let mut server = crate::Server::default();
        let open = json!({"textDocument": {"uri": URI, "text": "print(1)\n"}});
        server.notification("textDocument/didOpen", &open);
        server.dirty.clear();
        server.pending = 1;
        let checked = server.checked("/tmp/kavach-lsp-thread.kav", "print(1)\n");
        let done = super::Done {
            uri: URI.to_string(),
            path: "/tmp/kavach-lsp-thread.kav".to_string(),
            version: server.version - 1,
            quick: false,
            checked: Some(Ok(checked)),
        };
        assert!(server.done(done).is_empty());
        assert_eq!(server.dirty, [URI]);
        assert_eq!(server.pending, 0);
    }
}
