// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Fs` fake in a native test that `kavach test` gives `with Fs =
//! fake` (spec 11.2, 11.8): every file op goes to the interpreter's disk
//! in memory (`kavach_runtime_core::fake_fs`), empty at the start and
//! never full, and the real disk is never touched. Readers and writers
//! of the fake disk have numbers below 0.

use crate::heap::{alloc_slots, new_str, release, str_of};
use crate::rt::type_of;
use kavach_kir::RtOp;
use kavach_runtime_core::fake_fs::Disk;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The fake disk, when `kavach test` gives this native test one.
pub(crate) fn disk() -> Option<MutexGuard<'static, Disk>> {
    static DISK: OnceLock<Option<Mutex<Disk>>> = OnceLock::new();
    let disk = DISK.get_or_init(|| {
        // A `test` block's disk, as the interpreter gives it (11.8).
        crate::rt_std::faking("Fs").then(|| Mutex::new(Disk::new(1, true)))
    });
    Some(disk.as_ref()?.lock().unwrap_or_else(|e| e.into_inner()))
}

/// A file op of `rt_std` (operands owned) on the fake disk; `None`, with
/// nothing taken, when there is none.
pub(crate) fn std_op(op: RtOp, a: i64, b: i64, code: i64) -> Option<i64> {
    let mut disk = disk()?;
    let path = str_of(a);
    release(a);
    let ty = type_of(code);
    let done = match op {
        RtOp::FsReadText => disk.read_text(&path).map(|s| new_str(s, ty)),
        RtOp::FsReadBytes => disk.read(&path).map(|d| crate::rt_bytes::new_bytes(d, ty)),
        RtOp::FsWriteBytes | RtOp::FsWriteDurable => {
            let data = crate::rt_bytes::with_bytes(b, <[u8]>::to_vec);
            release(b);
            disk.write(&path, data, false).map(|()| 0)
        }
        RtOp::FsWriteText | RtOp::FsAppendText => {
            let data = str_of(b).into_bytes();
            release(b);
            disk.write(&path, data, op == RtOp::FsAppendText)
                .map(|()| 0)
        }
        RtOp::FsExists => Ok(i64::from(disk.exists(&path))),
        RtOp::FsList => disk.list(&path).map(|names| {
            let item = crate::rt_std::item_of(code);
            let slots = names.into_iter().map(|n| new_str(n, item) as u64).collect();
            alloc_slots(ty, 0, slots)
        }),
        RtOp::FsRemove => disk.remove(&path).map(|()| 0),
        _ => disk.create_dir(&path).map(|()| 0),
    };
    drop(disk);
    Some(done.unwrap_or_else(|e| crate::rt_std::fail("", &path, e)))
}

/// An op of `rt_file_info` on the fake disk: `None` when there is none.
/// `b` and `c` are its numbers: the read-only flag, the permission bits,
/// or the owner's and the group's ids.
pub(crate) fn file_info_op(
    op: RtOp,
    path: &str,
    to: &str,
    (b, c): (i64, i64),
    code: i64,
) -> Option<i64> {
    let mut disk = disk()?;
    if op == RtOp::FileInfoStat {
        let n = disk.stat(path);
        drop(disk);
        return Some(match n {
            Ok(n) => alloc_slots(type_of(code), 0, n.iter().map(|v| *v as u64).collect()),
            Err(e) => crate::rt_std::fail("read", path, e),
        });
    }
    let done = match op {
        RtOp::FileInfoSetReadOnly => disk.set_read_only(path, b != 0),
        RtOp::FileInfoSetPermissions => disk.set_permissions(path, b),
        RtOp::FileInfoChown => disk.set_owner(path, b, c),
        RtOp::FileInfoRename => disk.move_tree("rename", path, to),
        RtOp::FileInfoCopy => disk.move_tree("copy", path, to),
        RtOp::FileInfoCopyAll => disk.move_tree("copy_all", path, to),
        RtOp::FileInfoSymlink => disk.symlink(path, to),
        _ => disk.move_tree("remove_all", path, ""),
    };
    drop(disk);
    Some(done.map_or_else(|e| crate::rt_std::fail("change", path, e), |()| 0))
}

/// The bytes of the file at `path` on the fake disk (`fs.lines`,
/// `fs.chunks`): `None` when there is none.
pub(crate) fn read(path: &str) -> Option<std::io::Result<Vec<u8>>> {
    Some(disk()?.read(path))
}

/// `fs.map` on the fake disk: a copy of the part, as the interpreter
/// gives; `None` when there is none.
pub(crate) fn map(path: &str, at: i64, len: i64) -> Option<std::io::Result<Vec<u8>>> {
    Some(read(path)?.map(|d| {
        let (start, end) = kavach_runtime_core::files::readers::span(d.len() as u64, at, len);
        d[start as usize..end as usize].to_vec()
    }))
}

/// The path of a reader's or writer's op: owned operand `a` when it
/// opens one, checked against `uses Fs("…")` (8.1), else its own.
fn opened(open: bool, a: i64, own: impl FnOnce() -> String) -> Result<String, i64> {
    if !open {
        return Ok(own());
    }
    let path = str_of(a);
    release(a);
    match crate::rt_scopes::allowed(&path) {
        true => Ok(path),
        false => Err(crate::rt_files::denied(&path)),
    }
}

/// A `FileReader` op of `rt_readers` on the fake disk: `None` when there
/// is none.
pub(crate) fn reader_op(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> Option<i64> {
    let mut disk = disk()?;
    let open = op == RtOp::FsReaderOpen;
    let path = match opened(open, a, || disk.reader_path(a)) {
        Ok(path) => path,
        Err(denied) => return Some(denied),
    };
    let done = match op {
        RtOp::FsReaderOpen => disk.reader_open(&path).map_err(|e| ("open", e)),
        RtOp::FsReaderRead => (disk.reader_read(a, b, c))
            .map(|d| crate::rt_bytes::new_bytes(d, type_of(code)))
            .map_err(|e| ("read", e)),
        RtOp::FsReaderSize => disk.reader_size(a).map_err(|e| ("size", e)),
        _ => {
            disk.reader_close(a);
            Ok(0)
        }
    };
    drop(disk);
    Some(done.unwrap_or_else(|(what, e)| crate::rt_std::fail(what, &path, e)))
}

/// A `FileWriter` op of `rt_writers` on the fake disk: `None` when there
/// is none, or for a reader's op.
pub(crate) fn writer_op(op: RtOp, a: i64, b: i64) -> Option<i64> {
    let ops = [
        RtOp::FsWriterOpen,
        RtOp::FsWriterWrite,
        RtOp::FsWriterFinish,
        RtOp::FsWriterClose,
    ];
    if !ops.contains(&op) {
        return None;
    }
    let mut disk = disk()?;
    let open = op == RtOp::FsWriterOpen;
    let path = match opened(open, a, || disk.writer_path(a)) {
        Ok(path) => path,
        Err(denied) => return Some(denied),
    };
    let done = match op {
        RtOp::FsWriterOpen => disk.writer_open(&path).map_err(|e| ("open", e)),
        RtOp::FsWriterWrite => {
            let wrote = crate::rt_bytes::with_bytes(b, |data| disk.writer_write(a, data));
            release(b);
            wrote.map(|()| 0).map_err(|e| ("write", e))
        }
        RtOp::FsWriterFinish => disk.writer_finish(a).map_err(|e| ("finish", e)),
        _ => {
            disk.writer_close(a);
            Ok(0)
        }
    };
    drop(disk);
    Some(done.unwrap_or_else(|(what, e)| crate::rt_std::fail(what, &path, e)))
}
