// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files a native program reads, for `kavach run --watch --native`
//! (spec 10.5), noted in `kavach_runtime_core::reads` as the interpreter
//! notes them (`compiler/interp/src/reads.rs`). Off unless the run is
//! watched: one atomic load per call.

use kavach_kir::RtOp;
use kavach_runtime_core::reads::noted;

/// What `op` does to its paths, checked against `uses Fs("…")` already:
/// a read notes `path`; a write, a move, a copy, a removal or a watch
/// leaves the paths it changes to the program.
pub(crate) fn note(op: RtOp, path: &str, to: &str) {
    match op {
        RtOp::FsReadText
        | RtOp::FsReadBytes
        | RtOp::FsMap
        | RtOp::FsLines
        | RtOp::FsChunks
        | RtOp::FsReaderOpen => noted(path, false),
        RtOp::FileInfoRename => {
            noted(path, true);
            noted(to, true);
        }
        RtOp::FileInfoCopy | RtOp::FileInfoCopyAll | RtOp::FileInfoSymlink => noted(to, true),
        RtOp::FsWriteText
        | RtOp::FsWriteBytes
        | RtOp::FsWriteDurable
        | RtOp::FsAppendText
        | RtOp::FsRemove
        | RtOp::FileInfoRemoveAll
        | RtOp::FsWriterOpen
        | RtOp::FsWatchOpen => noted(path, true),
        _ => {}
    }
}
