// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which path the `FsError` of a copy or a rename names (spec 14.3): a
//! folder in the way is at the new path, not the one moved. The real
//! disk, a dry run's and the fake one all say it with `in_the_way`.

use std::io::{Error, ErrorKind};

/// An error about another path than the operation's first.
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

/// The error `e` of a copy or a rename onto `to`: `IsFolder` and
/// `NotEmpty` are about the folder there. One about a path further in,
/// which a copy of a folder met first, stays.
pub(crate) fn in_the_way(to: &str, e: Error) -> Error {
    let named = e.get_ref().is_some_and(|e| e.is::<At>());
    let kind = e.kind();
    if named || !matches!(kind, ErrorKind::IsADirectory | ErrorKind::DirectoryNotEmpty) {
        return e;
    }
    let path = to.to_string();
    Error::new(kind, At { path, why: e })
}

/// The path the `FsError` of `e` names: the one `e` is about, or `path`,
/// the operation's own.
pub fn error_path<'e>(path: &'e str, e: &'e Error) -> &'e str {
    match e.get_ref().and_then(|e| e.downcast_ref::<At>()) {
        Some(at) => &at.path,
        None => path,
    }
}
