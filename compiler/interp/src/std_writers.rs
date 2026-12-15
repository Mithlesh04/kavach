// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.fs`'s `FileWriter` in the interpreter (spec 14.3), from
//! `kavach_runtime_core::writers`, by the writer's number, as native code
//! does. A path is checked against `uses Fs("…")` when its writer opens;
//! after that the calls name the writer. Under `kavach test` the file is
//! the fake file system's (11.5): the pieces are gathered here and written
//! there at `finish`.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_core::writers;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `fs.writer_open_id`, `writer_write_id`, `writer_finish_id` and
    /// `writer_close_id`. Opening and `finish` run on the runtime's pool
    /// while other tasks take their turns; a write, gathered in memory,
    /// keeps the turn (spec 9.7).
    pub(crate) fn writer_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let id = match args.first() {
            Some(Value::Int(n, _)) => *n as i64,
            _ => 0,
        };
        if self.faking("Fs") {
            return self.fake_writer_call(name, id, args);
        }
        Ok(match name {
            "writer_open_id" => {
                let path = match args.first() {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                if !kavach_runtime_core::fs_scope::inside(&self.fs_scopes, &path) {
                    let e = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
                    return Err(self.fs_error(&path, e));
                }
                crate::reads::noted(&path, true);
                let p = path.clone();
                let opened = self.off_worker(span, move || writers::open(&p))?;
                let n = opened.map_err(|e| self.fs_error(&path, e))?;
                Value::Int(i128::from(n), Prim::Int)
            }
            "writer_write_id" => {
                let data = match args.get(1) {
                    Some(Value::Bytes(b)) => Rc::clone(b),
                    _ => Rc::new(Vec::new()),
                };
                writers::write(id, &data).map_err(|e| self.fs_error(&writers::path(id), e))?;
                Value::Unit
            }
            "writer_finish_id" => {
                let sync = matches!(args.get(1), Some(Value::Bool(true)));
                let done = self.off_worker(span, move || writers::finish(id, sync))?;
                let n = done.map_err(|e| self.fs_error(&writers::path(id), e))?;
                Value::Int(i128::from(n), Prim::Int)
            }
            _ => {
                writers::close(id);
                Value::Unit
            }
        })
    }

    /// The same on the fake file system of `kavach test`, whose writers
    /// native code shares (`kavach_runtime_core::fake_fs`).
    fn fake_writer_call(&mut self, name: &str, id: i64, args: &[Value<'a>]) -> Eval<'a> {
        if let ("writer_open_id", Some(Value::Str(path))) = (name, args.first()) {
            self.dry_note("fs.create_writer", &format!("{path:?}"), None);
        }
        let Some(world) = self.fake.clone() else {
            return Ok(Value::Unit);
        };
        let mut w = world.borrow_mut();
        let disk = &mut w.disk;
        let path = match (name, args.first()) {
            ("writer_open_id", Some(Value::Str(s))) => s.to_string(),
            _ => disk.writer_path(id),
        };
        let int = |n: i64| Value::Int(i128::from(n), Prim::Int);
        let done = match name {
            "writer_open_id" => disk.writer_open(&path).map(int),
            "writer_write_id" => {
                let data = match args.get(1) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                disk.writer_write(id, &data).map(|()| Value::Unit)
            }
            "writer_finish_id" => disk.writer_finish(id).map(int),
            _ => {
                disk.writer_close(id);
                Ok(Value::Unit)
            }
        };
        done.map_err(|e| self.fs_error(&path, e))
    }
}
