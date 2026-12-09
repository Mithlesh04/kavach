// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A file's details, permissions and owner in native code, renaming,
//! copying a file or a folder and removing a folder with its contents
//! (spec 14.3), through `kavach_runtime_core::file_info` and `copy_all`,
//! as the interpreter does. An entry of
//! its own, so only a program that uses them links them (decision 0024).

use crate::heap::{alloc_slots, release, str_of};
use crate::rt::type_of;
use kavach_kir::RtOp;
use kavach_runtime_core::file_info;

// `a` is the path (owned); `b` the second path (owned) of `rename`,
// `copy` and `copy_all`, the read-only flag, the permission bits, or the
// owner's id, with `c` the group's.
crate::rt_data::entry!(kv_rt_file_info, |op, a, b, c, code, line| {
    crate::rt_tasks::turn();
    let path = str_of(a);
    release(a);
    let two_paths = matches!(
        op,
        RtOp::FileInfoRename | RtOp::FileInfoCopy | RtOp::FileInfoCopyAll | RtOp::FileInfoSymlink
    );
    let to = if two_paths {
        let to = str_of(b);
        release(b);
        to
    } else {
        String::new()
    };
    // Outside the folders of `uses Fs("…")` (spec 8.1): both paths count.
    if !crate::rt_scopes::allowed(&path) {
        return crate::rt_files::denied(&path);
    }
    if two_paths && !crate::rt_scopes::allowed(&to) {
        return crate::rt_files::denied(&to);
    }
    // Under `kavach test`'s `Fs` fake, the disk in memory, with no need
    // of the pool (spec 11.2).
    if let Some(v) = crate::rt_fake_fs::file_info_op(op, &path, &to, (b, c), code) {
        return v;
    }
    crate::reads::note(op, &path, &to);
    // The call runs on the runtime's pool while other tasks take their
    // turns (spec 9.7).
    use crate::rt_waits::off_worker as off;
    if op == RtOp::FileInfoStat {
        let p = path.clone();
        return match off(line, move || file_info::stat(&p)) {
            Ok(n) => alloc_slots(type_of(code), 0, n.iter().map(|v| *v as u64).collect()),
            Err(e) => crate::rt_std::fail("read", &path, e),
        };
    }
    let p = path.clone();
    let done = off(line, move || match op {
        RtOp::FileInfoSetReadOnly => file_info::set_read_only(&p, b != 0),
        RtOp::FileInfoSetPermissions => file_info::set_permissions(&p, b),
        RtOp::FileInfoRename => file_info::rename(&p, &to),
        RtOp::FileInfoCopy => file_info::copy(&p, &to),
        RtOp::FileInfoSymlink => file_info::symlink(&p, &to),
        RtOp::FileInfoCopyAll => kavach_runtime_core::copy_all::copy_all(&p, &to),
        RtOp::FileInfoChown => file_info::set_owner(&p, b, c),
        _ => file_info::remove_all(&p),
    });
    match done {
        Ok(()) => 0,
        Err(e) => crate::rt_std::fail("change", &path, e),
    }
});
