// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which path the `FsError` of a rename, a copy or a link names (spec
//! 14.3): the one that caused it. The real disk, a dry run's and the fake
//! one all say it here.

use std::io::{Error, ErrorKind as K};

/// An error, and the path that caused it.
#[derive(Debug)]
struct At {
    path: String,
    why: Error,
}

impl std::fmt::Display for At {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.why.fmt(f)
    }
}

impl std::error::Error for At {}

/// `e`, caused by `path`; by the path it names already, if it does.
pub(crate) fn caused_by(path: &str, e: Error) -> Error {
    if e.get_ref().is_some_and(|e| e.is::<At>()) {
        return e;
    }
    let path = path.to_string();
    Error::new(e.kind(), At { path, why: e })
}

/// The error `e` of a rename or a copy of `from` onto `to`, with the path
/// that caused it. The system says what went wrong, not at which path. A
/// folder or a file in the way, and a full disk, are at `to`. For "not
/// found" and "denied", `from_is_fine` looks at `from` after the failure:
/// if nothing is wrong with it, it was `to`. That is a best answer: both
/// may be at fault, or another program may have changed one since.
pub(crate) fn at_fault(from: &str, to: &str, e: Error, from_is_fine: impl Fn() -> bool) -> Error {
    let path = match e.kind() {
        K::IsADirectory | K::DirectoryNotEmpty | K::AlreadyExists => to,
        K::StorageFull | K::QuotaExceeded | K::ReadOnlyFilesystem => to,
        K::NotFound | K::NotADirectory | K::PermissionDenied | K::InvalidFilename
            if from_is_fine() =>
        {
            to
        }
        _ => from,
    };
    caused_by(path, e)
}

/// The path the `FsError` of `e` names: the one that caused it, or
/// `path`, the operation's own.
pub fn error_path<'e>(path: &'e str, e: &'e Error) -> &'e str {
    match e.get_ref().and_then(|e| e.downcast_ref::<At>()) {
        Some(at) => &at.path,
        None => path,
    }
}
