// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The readers and writers of the fake disk (`fs.open`,
//! `fs.create_writer`, spec 14.3), kept by number, below 0, apart from
//! real ones.

use super::{Disk, How, clean};
use crate::files::readers::span;
use std::io::{Error, Result};

/// A writer's file, the bytes it gathered, and whether it is finished.
#[derive(Debug)]
pub(super) struct Writer {
    path: String,
    data: Vec<u8>,
    finished: bool,
}

impl Disk {
    /// Replaces the file's contents, as a writer does: through a link.
    fn write_in_place(&mut self, path: &str, data: Vec<u8>) -> Result<()> {
        match &mut self.layer {
            Some(l) => l.write(path, data, How::InPlace),
            None => self.write(path, data, false),
        }
    }

    fn number(&mut self) -> i64 {
        self.last -= 1;
        self.last
    }

    /// Opens the file at `path` to read: its reader's number.
    pub fn reader_open(&mut self, path: &str) -> Result<i64> {
        match &self.layer {
            Some(l) => l.size(path).map(|_| ())?,
            None => self.read(path).map(|_| ())?,
        }
        let n = self.number();
        self.readers.insert(n, path.to_string());
        Ok(n)
    }

    /// The path reader `id` reads.
    pub fn reader_path(&self, id: i64) -> String {
        self.readers.get(&id).cloned().unwrap_or_default()
    }

    /// The bytes `at..at + n` of the file reader `id` reads, as it is now.
    pub fn reader_read(&mut self, id: i64, at: i64, n: i64) -> Result<Vec<u8>> {
        let path = self.reader_path(id);
        if let Some(l) = &self.layer {
            return l.read_part(&path, at, n);
        }
        let data = self.read(&path)?;
        let (start, end) = span(data.len() as u64, at, n);
        Ok(data[start as usize..end as usize].to_vec())
    }

    /// The size of the file reader `id` reads, now.
    pub fn reader_size(&mut self, id: i64) -> Result<i64> {
        let path = self.reader_path(id);
        if let Some(l) = &self.layer {
            return l.size(&path);
        }
        Ok(self.read(&path)?.len() as i64)
    }

    pub fn reader_close(&mut self, id: i64) {
        self.readers.remove(&id);
    }

    /// Makes the file at `path` empty, as a real writer does, and gives
    /// its writer's number.
    pub fn writer_open(&mut self, path: &str) -> Result<i64> {
        self.write_in_place(path, Vec::new())?;
        let n = self.number();
        let path = path.to_string();
        let w = Writer {
            path,
            data: Vec::new(),
            finished: false,
        };
        self.writers.insert(n, w);
        Ok(n)
    }

    /// The path writer `id` writes.
    pub fn writer_path(&self, id: i64) -> String {
        self.writers
            .get(&id)
            .map(|w| w.path.clone())
            .unwrap_or_default()
    }

    /// Gathers `data`: it reaches the file at `finish`.
    pub fn writer_write(&mut self, id: i64, data: &[u8]) -> Result<()> {
        match self.writers.get_mut(&id) {
            Some(w) if !w.finished => {
                w.data.extend_from_slice(data);
                Ok(())
            }
            _ => Err(Error::other("finished")),
        }
    }

    /// Writes what writer `id` gathered, the first time, and gives how
    /// many bytes the file holds. One that failed is not finished.
    pub fn writer_finish(&mut self, id: i64) -> Result<i64> {
        let Some(w) = self.writers.get(&id) else {
            return Err(Error::other("finished"));
        };
        let n = w.data.len() as i64;
        if !w.finished {
            let (path, data) = (w.path.clone(), w.data.clone());
            self.write_in_place(&path, data)?;
            if let Some(w) = self.writers.get_mut(&id) {
                w.finished = true;
            }
        }
        Ok(n)
    }

    /// Closes writer `id`: a file never finished is removed, the one a
    /// link leads to and not the link.
    pub fn writer_close(&mut self, id: i64) {
        if let Some(w) = self.writers.remove(&id)
            && !w.finished
        {
            let file = match &self.layer {
                Some(l) => l.leads_to(&w.path),
                None => self.followed(&clean(&w.path)),
            };
            let _ = self.remove(&file);
        }
    }
}
