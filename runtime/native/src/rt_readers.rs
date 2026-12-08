// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.fs`'s `FileReader` in native code (spec 14.3), from
//! `kavach_runtime_core::files::readers`, by the reader's number, as the
//! interpreter does (`compiler/interp/src/std_readers.rs`). A path is
//! checked against `uses Fs("…")` when its reader opens. Carried by
//! `kv_rt_writers`, the entry of open files, so only a program that opens
//! files this way links it.

use crate::heap::release;
use crate::shapes::str_of;
use kavach_kir::RtOp;
use kavach_runtime_core::files::readers;

/// `a` is the path (owned) for `FsReaderOpen`, else the reader's number;
/// a read takes `c` bytes from `b`, a `Bytes` of type `code`. Opening,
/// a read and the size run on the runtime's pool while other tasks take
/// their turns (spec 9.7).
pub(crate) fn reader_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    use crate::rt_waits::off_worker as off;
    // Under `kavach test`'s `Fs` fake, the disk in memory, with no need
    // of the pool (spec 11.2).
    if let Some(v) = crate::rt_fake_fs::reader_op(op, a, b, c, code) {
        return v;
    }
    match op {
        RtOp::FsReaderOpen => {
            let path = str_of(a);
            release(a);
            if !crate::rt_scopes::allowed(&path) {
                return crate::rt_files::denied(&path);
            }
            crate::reads::note(op, &path, "");
            let p = path.clone();
            off(line, move || readers::open(&p))
                .unwrap_or_else(|e| crate::rt_std::fail("open", &path, e))
        }
        RtOp::FsReaderRead => match off(line, move || readers::read(a, b, c)) {
            Ok(data) => crate::rt_bytes::new_bytes(data, crate::rt::type_of(code)),
            Err(e) => crate::rt_std::fail("read", &readers::path(a), e),
        },
        RtOp::FsReaderSize => off(line, move || readers::size(a))
            .unwrap_or_else(|e| crate::rt_std::fail("size", &readers::path(a), e)),
        _ => {
            readers::close(a);
            0
        }
    }
}
