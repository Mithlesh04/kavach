// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Standard library functions the catalog gives an op (decision 0168),
//! carried out by op as native code carries them out: files, the
//! console, the command line, holds on the program's stop and regular
//! expressions (spec 14.3–14.8).
//! `std_lib.rs` checks a file's folder and fakes first.

use crate::interp::Interp;
use crate::std_lib::write_atomically;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_kir::RtOp;
use kavach_runtime_core::regex::Pattern;
use std::io::IsTerminal;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `module.name(args)`, carried out by `op`; `path` is the first
    /// argument as text.
    pub(crate) fn std_op(
        &mut self,
        op: RtOp,
        module: &str,
        name: &str,
        path: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let path = path.to_string();
        // A file call runs on the runtime's pool while other tasks take
        // their turns (spec 9.7), as in native code.
        let p = path.clone();
        Ok(match op {
            RtOp::FsReadText => {
                let read = self.off_worker(span, move || std::fs::read_to_string(p))?;
                self.str_value(&read.map_err(|e| self.fs_error(&path, e))?)
            }
            RtOp::FsLines => return self.open_reader(&path, None),
            RtOp::FsChunks => {
                let size = match args.get(1) {
                    Some(Value::Int(n, _)) => (*n).max(1) as usize,
                    _ => 1,
                };
                return self.open_reader(&path, Some(size));
            }
            RtOp::FsReadBytes => {
                let read = self.off_worker(span, move || std::fs::read(p))?;
                Value::Bytes(read.map_err(|e| self.fs_error(&path, e))?.into())
            }
            // The interpreter reads a mapped part whole (spec 14.3).
            RtOp::FsMap => {
                let b = std::fs::read(&path).map_err(|e| self.fs_error(&path, e))?;
                Value::Bytes(mapped_part(b, args).into())
            }
            RtOp::FsWriteBytes | RtOp::FsWriteDurable => {
                let data = match args.get(1) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                let durable = op == RtOp::FsWriteDurable;
                let written = self.off_worker(span, move || {
                    if durable {
                        kavach_runtime_core::files::write_durably(&p, &data)
                    } else {
                        write_atomically(&p, &data)
                    }
                })?;
                written.map_err(|e| self.fs_error(&path, e))?;
                Value::Unit
            }
            RtOp::FsWriteText | RtOp::FsAppendText => {
                let (body, replace) = (text(1), op == RtOp::FsWriteText);
                let done = self.off_worker(span, move || {
                    if replace {
                        return write_atomically(&p, body);
                    }
                    use std::io::Write;
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&p)
                        .and_then(|mut f| f.write_all(body.as_bytes()))
                })?;
                done.map_err(|e| self.fs_error(&path, e))?;
                Value::Unit
            }
            RtOp::FsExists => {
                Value::Bool(self.off_worker(span, move || std::path::Path::new(&p).exists())?)
            }
            RtOp::FsList => {
                let listed = self.off_worker(span, move || {
                    let entries = std::fs::read_dir(&p)?;
                    let mut names: Vec<String> = entries
                        .flatten()
                        .map(|e| e.file_name().to_string_lossy().to_string())
                        .collect();
                    names.sort();
                    Ok::<_, std::io::Error>(names)
                })?;
                let names = listed.map_err(|e| self.fs_error(&path, e))?;
                Value::List(Rc::new(names.iter().map(|n| self.str_value(n)).collect()))
            }
            RtOp::FsRemove => {
                let done = self.off_worker(span, move || {
                    let p = std::path::Path::new(&p);
                    if p.is_dir() {
                        std::fs::remove_dir(p)
                    } else {
                        std::fs::remove_file(p)
                    }
                })?;
                done.map_err(|e| self.fs_error(&path, e))?;
                Value::Unit
            }
            RtOp::FsCreateDir => {
                let done = self.off_worker(span, move || std::fs::create_dir_all(p))?;
                done.map_err(|e| self.fs_error(&path, e))?;
                Value::Unit
            }
            RtOp::IoReadLine | RtOp::IoReadHidden if self.under_test() => Value::None,
            RtOp::IoReadHidden => {
                self.show_live();
                match kavach_runtime_core::input::read_hidden() {
                    Some(line) => self.str_value(&line),
                    None => Value::None,
                }
            }
            // Tests capture what is printed (spec 11.5): not a terminal.
            RtOp::IoIsTerminal => {
                Value::Bool(!self.under_test() && std::io::stdout().is_terminal())
            }
            RtOp::IoColors => Value::Bool(!self.under_test() && kavach_runtime_core::log::colors()),
            RtOp::IoWrite => {
                if let Some(Value::Str(s)) = args.first() {
                    self.out.push_str(s);
                }
                self.show_live();
                Value::Unit
            }
            RtOp::IoReadLine => {
                // A question printed first shows before the program waits.
                self.show_live();
                let mut line = String::new();
                match std::io::stdin().read_line(&mut line) {
                    Ok(0) | Err(_) => Value::None,
                    Ok(_) => self.str_value(line.trim_end_matches(['\n', '\r'])),
                }
            }
            RtOp::CliArgs => Value::List(Rc::new(
                self.args
                    .clone()
                    .iter()
                    .map(|a| self.str_value(a))
                    .collect(),
            )),
            RtOp::CliExit => {
                let code = match args.first() {
                    Some(Value::Int(n, _)) => *n as i32,
                    _ => 0,
                };
                return Err(Flow::Exit(code));
            }
            // Holds on the program's stop, for `cli.on_stop` (decision 0088).
            RtOp::CliStopHold => {
                let ms = match args.first() {
                    Some(Value::Int(n, _)) => *n as i64,
                    _ => 0,
                };
                let id = kavach_runtime_core::stop_holds::hold(ms);
                Value::Int(i128::from(id), Prim::Int)
            }
            RtOp::CliStopAsked => Value::Bool(kavach_runtime_core::stop_holds::asked()),
            RtOp::CliStopDone => {
                if let Some(Value::Int(n, _)) = args.first() {
                    kavach_runtime_core::stop_holds::done(*n as i64);
                }
                Value::Unit
            }
            RtOp::CliStopOn => {
                if let Some(Value::Int(n, _)) = args.first() {
                    kavach_runtime_core::stop_holds::stop_on(*n as i64);
                }
                Value::Unit
            }
            RtOp::RegexNew | RtOp::RegexAdvanced => {
                let (source, advanced) = (text(0), op == RtOp::RegexAdvanced);
                let Ok(pattern) = Pattern::new(&source, advanced) else {
                    // `BadPattern(at)`, the fault's place (spec 14.8).
                    let at = kavach_runtime_core::regex::fault_at(&source, advanced);
                    let at = Value::Int(at as i128, Prim::Int);
                    let bad = self.builtin_variant("RegexError", "BadPattern", vec![("at", at)]);
                    return Err(Flow::Fail(bad));
                };
                Value::Regex(Rc::new(pattern))
            }
            _ => return Err(self.panic(format!("std.{module} has no function `{name}`"), span)),
        })
    }
}

/// The part of a mapped file `fs.map_part(path, at, len)` asks for:
/// clamped to it as a slice is, and a `len` below 0 the rest of the file.
pub(crate) fn mapped_part(mut data: Vec<u8>, args: &[Value<'_>]) -> Vec<u8> {
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(n, _)) => *n as i64,
        _ => 0,
    };
    let len = if int(2) < 0 { i64::MAX } else { int(2) };
    let (start, end) = kavach_runtime_core::files::readers::span(data.len() as u64, int(1), len);
    data.truncate(end as usize);
    data.drain(..start as usize);
    data
}
