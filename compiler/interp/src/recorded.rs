// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Recording and replaying a run in the interpreter (spec 10.18,
//! decision 0173): the clock, random numbers, environment variables and
//! file reads ask `kavach_runtime_core::journal::run`, which writes each
//! answer down under `--record` and gives it back under `--replay`;
//! an environment variable's value is a secret, never written.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_runtime_core::journal::Outcome;
use kavach_runtime_core::journal::run as run_journal;
use kavach_runtime_core::json::{self, Tree};
use kavach_runtime_core::{base64, files};
use std::rc::Rc;

/// The `std.fs` reads whose answers a run journal keeps.
pub(crate) const FS_READS: [&str; 7] = [
    "read_text",
    "read_bytes",
    "map",
    "lines",
    "chunks",
    "exists",
    "list",
];

/// Whether this run is recorded or replayed.
pub(crate) fn on() -> bool {
    run_journal::on()
}

/// A question with one text argument, written as code: `env("HOME")`.
fn call_of(name: &str, arg: &str) -> String {
    format!("{name}({})", json::write(&Tree::Text(arg.into()), 0))
}

/// A failed file read, as the journal keeps it: the `FsError` variant and
/// the system's reason.
fn failed_read(path: &str, e: &std::io::Error) -> Outcome {
    Outcome::Err(Tree::Object(vec![
        (
            "variant".into(),
            Tree::Text(files::error_variant(path, e).into()),
        ),
        ("reason".into(), Tree::Text(e.to_string())),
    ]))
}

/// What file read `name` of `path` gets from the disk.
fn read_live(name: &str, path: &str) -> Outcome {
    match name {
        "read_text" => match std::fs::read_to_string(path) {
            Ok(t) => Outcome::Ok(Tree::Text(t)),
            Err(e) => failed_read(path, &e),
        },
        "exists" => Outcome::Ok(Tree::Bool(std::path::Path::new(path).exists())),
        // Sorted, as `fs.list` gives them (spec 14.3).
        "list" => match std::fs::read_dir(path) {
            Ok(entries) => {
                let mut names: Vec<String> = entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect();
                names.sort();
                Outcome::Ok(Tree::Array(names.into_iter().map(Tree::Text).collect()))
            }
            Err(e) => failed_read(path, &e),
        },
        // `read_bytes`, `map`, `lines` and `chunks`: the file's bytes.
        _ => match std::fs::read(path) {
            Ok(b) => Outcome::Ok(Tree::Text(base64::encode(&b, false, true))),
            Err(e) => failed_read(path, &e),
        },
    }
}

impl<'a> Interp<'a> {
    /// The answer to `call`: `live()` recorded, or the journal's. A replay
    /// that differs from the recorded run panics here, at the line that
    /// asked.
    fn journal_answer(
        &self,
        call: &str,
        live: impl FnOnce() -> Outcome,
        span: Span,
    ) -> Result<Outcome, Flow<'a>> {
        run_journal::answer(call, live).map_err(|why| self.panic(why, span))
    }

    fn unreadable(&self, call: &str, span: Span) -> Flow<'a> {
        let why = format!("the run journal's answer to `{call}` can't be read");
        self.panic(why, span)
    }

    /// A whole number from outside (`time.now_ms()`, `random.bits()`).
    pub(crate) fn recorded_int(
        &self,
        call: &str,
        live: impl FnOnce() -> i128,
        span: Span,
    ) -> Result<i128, Flow<'a>> {
        if !on() {
            return Ok(live());
        }
        match self.journal_answer(call, || Outcome::Ok(Tree::Int(live() as i64)), span)? {
            Outcome::Ok(Tree::Int(n)) => Ok(i128::from(n)),
            _ => Err(self.unreadable(call, span)),
        }
    }

    /// Whole numbers from outside, `random_ints(…)`'s.
    pub(crate) fn recorded_ints(
        &self,
        call: &str,
        live: impl FnOnce() -> Vec<i64>,
        span: Span,
    ) -> Result<Vec<i64>, Flow<'a>> {
        let live = || Outcome::Ok(Tree::Array(live().into_iter().map(Tree::Int).collect()));
        let Outcome::Ok(Tree::Array(items)) = self.journal_answer(call, live, span)? else {
            return Err(self.unreadable(call, span));
        };
        let ints = items.iter().map(|t| match t {
            Tree::Int(n) => Some(*n),
            _ => None,
        });
        ints.collect::<Option<_>>()
            .ok_or_else(|| self.unreadable(call, span))
    }

    /// A wait, written down in its place: whether the run is replayed, so
    /// the wait ends at once, as the recorded run waited already.
    pub(crate) fn recorded_sleep(&self, span: Span) -> Result<bool, Flow<'a>> {
        if !on() {
            return Ok(false);
        }
        self.journal_answer("time.sleep()", || Outcome::Ok(Tree::Null), span)?;
        Ok(run_journal::replaying())
    }

    /// Environment variable `name`, as `live()` reads it. Its value is a
    /// secret (spec 10.13), so the journal never holds it: a replay stops
    /// here, unless the variable was not set.
    pub(crate) fn recorded_env(
        &self,
        name: &str,
        live: impl FnOnce() -> Option<String>,
        span: Span,
    ) -> Result<Option<String>, Flow<'a>> {
        if !on() {
            return Ok(live());
        }
        let call = call_of("env", name);
        let live = || Outcome::Ok(live().map_or(Tree::Null, Tree::Text));
        let answer = run_journal::answer_secret(&call, live);
        match answer.map_err(|why| self.panic(why, span))? {
            Outcome::Ok(Tree::Text(v)) => Ok(Some(v)),
            Outcome::Ok(Tree::Null) => Ok(None),
            _ => Err(self.unreadable(&call, span)),
        }
    }

    /// `fs.name(path, …)`, one of [`FS_READS`]: the file's text, bytes,
    /// lines or chunks, whether it exists, or a folder's names, from the
    /// disk recorded, or from the journal. A replayed `lines` or `chunks`
    /// reads the recorded bytes.
    pub(crate) fn recorded_fs(
        &mut self,
        name: &str,
        path: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let call = call_of(&format!("fs.{name}"), path);
        let outcome = self.journal_answer(&call, || read_live(name, path), span)?;
        let text = |t: &Tree| match t {
            Tree::Text(s) => Some(s.clone()),
            _ => None,
        };
        let value = match (name, outcome) {
            (_, Outcome::Err(Tree::Object(fields))) => {
                let field = |n: &str| {
                    fields
                        .iter()
                        .find(|(k, _)| k == n)
                        .and_then(|(_, v)| text(v))
                };
                let (Some(variant), Some(reason)) = (field("variant"), field("reason")) else {
                    return Err(self.unreadable(&call, span));
                };
                return Err(self.fs_error_named(path, &variant, &reason));
            }
            ("read_text", Outcome::Ok(Tree::Text(t))) => self.str_value(&t),
            ("exists", Outcome::Ok(Tree::Bool(b))) => Value::Bool(b),
            ("list", Outcome::Ok(Tree::Array(items))) => {
                let names: Option<Vec<String>> = items.iter().map(text).collect();
                let Some(names) = names else {
                    return Err(self.unreadable(&call, span));
                };
                Value::List(Rc::new(names.iter().map(|n| self.str_value(n)).collect()))
            }
            ("read_bytes" | "map" | "lines" | "chunks", Outcome::Ok(Tree::Text(b))) => {
                let Ok(bytes) = base64::decode(&b, false) else {
                    return Err(self.unreadable(&call, span));
                };
                match name {
                    "lines" => self.reader_of(bytes, path, None),
                    "chunks" => {
                        let size = match args.get(1) {
                            Some(Value::Int(n, _)) => (*n).max(1) as usize,
                            _ => 1,
                        };
                        self.reader_of(bytes, path, Some(size))
                    }
                    _ => Value::Bytes(bytes.into()),
                }
            }
            _ => return Err(self.unreadable(&call, span)),
        };
        Ok(value)
    }
}
