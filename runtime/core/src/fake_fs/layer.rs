// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach run --dry-run` puts in the fake disk's place (spec 8.5):
//! files that are the real ones, with the run's changes over them
//! (`dry_disk.rs`). Each method is the `std.fs` call it is named for, by
//! path, and reads or changes as that call does.

use std::io::Result;

/// How a file is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// A new file takes the place of what is there, a link too, as
    /// `fs.write_text` does.
    Replace,
    /// At the end of the file, as `fs.append_text` does.
    Append,
    /// The file there gets new contents, as a `FileWriter` does.
    InPlace,
}

/// A dry run's files.
pub trait Layer: std::fmt::Debug + Send {
    /// Whether `path`, and what is under it, is as on the real disk.
    fn unchanged(&self, path: &str) -> bool;
    /// The path `path` leads to, through its links.
    fn leads_to(&self, path: &str) -> String;
    fn read(&self, path: &str) -> Result<Vec<u8>>;
    /// At most `n` bytes from byte `at`, as a slice gives them.
    fn read_part(&self, path: &str, at: i64, n: i64) -> Result<Vec<u8>>;
    fn size(&self, path: &str) -> Result<i64>;
    fn write(&mut self, path: &str, data: Vec<u8>, how: How) -> Result<()>;
    fn exists(&self, path: &str) -> bool;
    fn list(&self, path: &str) -> Result<Vec<String>>;
    fn remove(&mut self, path: &str) -> Result<()>;
    fn create_dir(&mut self, path: &str) -> Result<()>;
    fn stat(&self, path: &str) -> Result<[i64; 7]>;
    fn set_read_only(&mut self, path: &str, read_only: bool) -> Result<()>;
    fn set_permissions(&mut self, path: &str, mode: i64) -> Result<()>;
    fn set_owner(&mut self, path: &str, owner: i64, group: i64) -> Result<()>;
    /// `rename`, `copy`, `copy_all` or `remove_all` (`how`).
    fn move_tree(&mut self, how: &str, path: &str, to: &str) -> Result<()>;
    fn symlink(&mut self, target: &str, link: &str) -> Result<()>;
}
