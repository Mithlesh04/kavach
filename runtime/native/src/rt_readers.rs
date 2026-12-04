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
/// a read takes `c` bytes from `b`, a `Bytes` of type `code`.
pub(crate) fn reader_op(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> i64 {
    match op {
        RtOp::FsReaderOpen => {
            let path = str_of(a);
            release(a);
            if !crate::rt_scopes::allowed(&path) {
                return crate::rt_files::denied(&path);
            }
            readers::open(&path).unwrap_or_else(|e| crate::rt_std::fail("open", &path, e))
        }
        RtOp::FsReaderRead => {
            crate::rt_tasks::turn();
            match readers::read(a, b, c) {
                Ok(data) => crate::rt_bytes::new_bytes(data, crate::rt::type_of(code)),
                Err(e) => crate::rt_std::fail("read", &readers::path(a), e),
            }
        }
        RtOp::FsReaderSize => {
            readers::size(a).unwrap_or_else(|e| crate::rt_std::fail("size", &readers::path(a), e))
        }
        _ => {
            readers::close(a);
            0
        }
    }
}
