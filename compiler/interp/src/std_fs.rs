// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A file's details, permissions and owner, renaming, copying a file or a
//! folder and removing a folder with its contents (spec 14.3), through
//! `kavach_runtime_core::file_info` and `copy_all`, as native code does.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_core::file_info;
use std::rc::Rc;

/// The `std.fs` functions about a file's details, permissions, moves and
/// links, run by `fs_details_call`.
pub(crate) const DETAILS: [&str; 9] = [
    "stat",
    "set_read_only",
    "set_permissions",
    "rename",
    "copy",
    "symlink",
    "remove_all",
    "copy_all",
    "chown_ids",
];

impl<'a> Interp<'a> {
    /// The call runs on the runtime's pool while other tasks take their
    /// turns (spec 9.7), as in native code.
    pub(crate) fn fs_details_call(
        &mut self,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => i64::try_from(*n).unwrap_or(i64::MIN),
            _ => -1,
        };
        let path = text(0);
        let (p, to) = (path.clone(), text(1));
        if name == "stat" {
            let n = self.off_worker(span, move || file_info::stat(&p))?;
            let items = n
                .map_err(|e| self.fs_error(&path, e))?
                .iter()
                .map(|v| Value::Int(i128::from(*v), Prim::Int))
                .collect();
            return Ok(Value::List(Rc::new(items)));
        }
        let read_only = matches!(args.get(1), Some(Value::Bool(true)));
        let (one, two, name) = (int(1), int(2), name.to_string());
        let done = self.off_worker(span, move || match name.as_str() {
            "set_read_only" => file_info::set_read_only(&p, read_only),
            "set_permissions" => file_info::set_permissions(&p, one),
            "rename" => file_info::rename(&p, &to),
            "copy" => file_info::copy(&p, &to),
            "symlink" => file_info::symlink(&p, &to),
            "copy_all" => kavach_runtime_core::copy_all::copy_all(&p, &to),
            "chown_ids" => file_info::set_owner(&p, one, two),
            _ => file_info::remove_all(&p),
        })?;
        done.map_err(|e| self.fs_error(&path, e))?;
        Ok(Value::Unit)
    }
}
