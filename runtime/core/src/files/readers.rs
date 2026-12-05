// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Files open to read at any offset (`fs.open`, spec 14.3): open readers
//! by number, for the interpreter and native code. Each read names its
//! own offset, so nothing moves between reads and tasks can share one
//! file; a read is clamped to the file as a slice is (spec 2.19).

use std::collections::HashMap;
use std::fs::File;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

struct Reader {
    path: String,
    file: Arc<File>,
}

fn readers() -> MutexGuard<'static, HashMap<i64, Reader>> {
    static READERS: OnceLock<Mutex<HashMap<i64, Reader>>> = OnceLock::new();
    READERS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// The bytes `at..at + n` of a file of `size` bytes, clamped as a slice
/// is: past the end shorter or empty, a negative `n` empty.
pub fn span(size: u64, at: i64, n: i64) -> (u64, u64) {
    let size = i64::try_from(size).unwrap_or(i64::MAX);
    let start = at.clamp(0, size);
    let end = at.saturating_add(n).clamp(start, size);
    (start as u64, end as u64)
}

/// Opens the file at `path` to read: its reader's number. A folder fails
/// with `IsADirectory`.
pub fn open(path: &str) -> std::io::Result<i64> {
    let file = File::open(path)?;
    if file.metadata()?.is_dir() {
        return Err(std::io::ErrorKind::IsADirectory.into());
    }
    static NEXT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let reader = Reader {
        path: path.to_string(),
        file: Arc::new(file),
    };
    readers().insert(id, reader);
    Ok(id)
}

/// The path reader `id` reads, for its errors.
pub fn path(id: i64) -> String {
    readers()
        .get(&id)
        .map(|r| r.path.clone())
        .unwrap_or_default()
}

/// Reader `id`'s file, taken out of the table so a read doesn't hold it.
fn file(id: i64) -> std::io::Result<Arc<File>> {
    let all = readers();
    let r = all
        .get(&id)
        .ok_or_else(|| std::io::Error::other("closed"))?;
    Ok(Arc::clone(&r.file))
}

/// The size of reader `id`'s file now, in bytes.
pub fn size(id: i64) -> std::io::Result<i64> {
    let len = file(id)?.metadata()?.len();
    Ok(i64::try_from(len).unwrap_or(i64::MAX))
}

/// The bytes `at..at + n` of reader `id`'s file as it is now, clamped
/// to it; fewer if another program makes it shorter while it reads.
pub fn read(id: i64, at: i64, n: i64) -> std::io::Result<Vec<u8>> {
    let file = file(id)?;
    let (start, end) = span(file.metadata()?.len(), at, n);
    let mut data = vec![0u8; (end - start) as usize];
    let mut got = 0;
    while got < data.len() {
        match read_at(&file, &mut data[got..], start + got as u64) {
            Ok(0) => break,
            Ok(k) => got += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    data.truncate(got);
    Ok(data)
}

/// Lets reader `id` go: its file closes once a read in progress ends.
pub fn close(id: i64) {
    readers().remove(&id);
}

#[cfg(unix)]
fn read_at(file: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, buf, at)
}

#[cfg(windows)]
fn read_at(file: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    // Moves the file's own position too, which no read here uses.
    std::os::windows::fs::FileExt::seek_read(file, buf, at)
}

/// WASI (the playground) has no stable positioned read in Rust's
/// standard library, so this moves the file's position, then reads. The
/// playground has no threads, so no other read moves it in between.
#[cfg(not(any(unix, windows)))]
fn read_at(file: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = file;
    file.seek(SeekFrom::Start(at))?;
    file.read(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_are_clamped_as_slices_are() {
        let cases = [
            ((10, 2, 3), (2, 5)),
            ((10, 8, 5), (8, 10)),
            ((10, 12, 5), (10, 10)),
            ((10, -3, 5), (0, 2)),
            ((10, 4, -1), (4, 4)),
            ((10, 0, i64::MAX), (0, 10)),
            ((10, i64::MAX, i64::MAX), (10, 10)),
            ((0, 0, 4), (0, 0)),
        ];
        for ((size, at, n), want) in cases {
            assert_eq!(span(size, at, n), want, "{size} {at} {n}");
        }
    }

    #[test]
    fn reads_any_part_and_a_closed_reader_fails() {
        let dir = std::env::temp_dir().join(format!("kavach-readers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.bin");
        std::fs::write(&path, b"0123456789").unwrap();
        let id = open(path.to_str().unwrap()).unwrap();
        assert_eq!(size(id).unwrap(), 10);
        assert_eq!(read(id, 7, 2).unwrap(), b"78");
        assert_eq!(read(id, 1, 3).unwrap(), b"123");
        assert_eq!(read(id, 8, 100).unwrap(), b"89");
        assert!(read(id, 20, 4).unwrap().is_empty());
        close(id);
        assert_eq!(read(id, 0, 1).unwrap_err().to_string(), "closed");
        let folder = open(dir.to_str().unwrap()).unwrap_err().kind();
        assert!(matches!(
            folder,
            std::io::ErrorKind::IsADirectory | std::io::ErrorKind::PermissionDenied
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
