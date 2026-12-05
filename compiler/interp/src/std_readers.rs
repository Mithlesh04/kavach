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
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    /// The paths of readers of the fake file system, by number.
    static FAKES: RefCell<HashMap<i64, String>> = RefCell::new(HashMap::new());
}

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

    /// The same on the fake file system of `kavach test`.
    fn fake_reader_call(
        &mut self,
        name: &str,
        id: i64,
        at: i64,
        n: i64,
        args: &[Value<'a>],
    ) -> Eval<'a> {
        if name == "reader_close_id" {
            FAKES.with(|f| f.borrow_mut().remove(&id));
            return Ok(Value::Unit);
        }
        let path = match (name, args.first()) {
            ("reader_open_id", Some(Value::Str(s))) => s.to_string(),
            _ => FAKES.with(|f| f.borrow().get(&id).cloned().unwrap_or_default()),
        };
        // The file as it is now: missing, a folder or its bytes.
        let at_path = self.str_value(&path);
        let data = match self.fake_fs("read_bytes", &[at_path])? {
            Value::Bytes(b) => b,
            _ => Rc::new(Vec::new()),
        };
        Ok(match name {
            "reader_open_id" => {
                // Below 0, apart from real readers' numbers.
                static NEXT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);
                let n = NEXT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                FAKES.with(|f| f.borrow_mut().insert(n, path));
                Value::Int(i128::from(n), Prim::Int)
            }
            "reader_read_id" => {
                let (start, end) = readers::span(data.len() as u64, at, n);
                Value::Bytes(data[start as usize..end as usize].to_vec().into())
            }
            _ => Value::Int(data.len() as i128, Prim::Int),
        })
    }
}
