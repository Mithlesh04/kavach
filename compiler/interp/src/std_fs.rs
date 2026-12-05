// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A file's details, permissions and owner, renaming, copying a file or a
//! folder and removing a folder with its contents (spec 14.3), through
//! `kavach_runtime_core::file_info` and `copy_all`, as native code does.

use crate::interp::Interp;
use crate::value::{Eval, Value};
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
    pub(crate) fn fs_details_call(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => i64::try_from(*n).unwrap_or(i64::MIN),
            _ => -1,
        };
        let path = text(0);
        let done = match name {
            "stat" => {
                let n = file_info::stat(&path).map_err(|e| self.fs_error(&path, e))?;
                let items = n
                    .iter()
                    .map(|v| Value::Int(i128::from(*v), Prim::Int))
                    .collect();
                return Ok(Value::List(Rc::new(items)));
            }
            "set_read_only" => {
                file_info::set_read_only(&path, matches!(args.get(1), Some(Value::Bool(true))))
            }
            "set_permissions" => file_info::set_permissions(&path, int(1)),
            "rename" => file_info::rename(&path, &text(1)),
            "copy" => file_info::copy(&path, &text(1)),
            "symlink" => file_info::symlink(&path, &text(1)),
            "copy_all" => kavach_runtime_core::copy_all::copy_all(&path, &text(1)),
            "chown_ids" => file_info::set_owner(&path, int(1), int(2)),
            _ => file_info::remove_all(&path),
        };
        done.map_err(|e| self.fs_error(&path, e))?;
        Ok(Value::Unit)
    }
}
