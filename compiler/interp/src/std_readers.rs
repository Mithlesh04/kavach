// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.fs`'s `FileReader` in the interpreter (spec 14.3), from
//! `kavach_runtime_core::files::readers`, by the reader's number, as native code
//! does. A path is checked against `uses Fs("…")` when its reader opens.
//! Under `kavach test` the file is the fake file system's (11.5): each
//! read takes its part of the file as it is then.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_core::files::readers;

impl<'a> Interp<'a> {
    /// `fs.reader_open_id`, `reader_read_id`, `reader_size_id` and
    /// `reader_close_id`. Opening, a read and the size run on the
    /// runtime's pool while other tasks take their turns (spec 9.7).
    pub(crate) fn reader_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n as i64,
            _ => 0,
        };
        let id = int(0);
        if self.faking("Fs") {
            return self.fake_reader_call(name, id, int(1), int(2), args);
        }
        Ok(match name {
            "reader_open_id" => {
                let path = match args.first() {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                if !kavach_runtime_core::fs_scope::inside(&self.fs_scopes, &path) {
                    let e = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
                    return Err(self.fs_error(&path, e));
                }
                crate::reads::noted(&path, false);
                let p = path.clone();
                let opened = self.off_worker(span, move || readers::open(&p))?;
                let n = opened.map_err(|e| self.fs_error(&path, e))?;
                Value::Int(i128::from(n), Prim::Int)
            }
            "reader_read_id" => {
                let (at, n) = (int(1), int(2));
                let read = self.off_worker(span, move || readers::read(id, at, n))?;
                let data = read.map_err(|e| self.fs_error(&readers::path(id), e))?;
                Value::Bytes(data.into())
            }
            "reader_size_id" => {
                let size = self.off_worker(span, move || readers::size(id))?;
                let n = size.map_err(|e| self.fs_error(&readers::path(id), e))?;
                Value::Int(i128::from(n), Prim::Int)
            }
            _ => {
                readers::close(id);
                Value::Unit
            }
        })
    }

    /// The same on the fake file system of `kavach test`, whose readers
    /// native code shares (`kavach_runtime_core::fake_fs`).
    fn fake_reader_call(
        &mut self,
        name: &str,
        id: i64,
        at: i64,
        n: i64,
        args: &[Value<'a>],
    ) -> Eval<'a> {
        let Some(world) = self.fake.clone() else {
            return Ok(Value::Unit);
        };
        let mut w = world.borrow_mut();
        let disk = &mut w.disk;
        let path = match (name, args.first()) {
            ("reader_open_id", Some(Value::Str(s))) => s.to_string(),
            _ => disk.reader_path(id),
        };
        let int = |n: i64| Value::Int(i128::from(n), Prim::Int);
        let done = match name {
            "reader_open_id" => disk.reader_open(&path).map(int),
            "reader_read_id" => disk.reader_read(id, at, n).map(|d| Value::Bytes(d.into())),
            "reader_size_id" => disk.reader_size(id).map(int),
            _ => {
                disk.reader_close(id);
                Ok(Value::Unit)
            }
        };
        done.map_err(|e| self.fs_error(&path, e))
    }
}
