// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Streamed reads in native code (spec 14.3), as in the interpreter
//! (`compiler/interp/src/files.rs`): `fs.lines(path)` and `fs.chunks(path,
//! size)` read as a `for` loop goes. Reading is an effect, so a task
//! running ahead waits for its turn first (`rt_tasks::turn`). Copies of a
//! reader share the open file. Big pieces are read ahead on a helper
//! thread, so the disk and the loop's work overlap (decision 0067).

use crate::heap::{Data, alloc, release};
use crate::rt::{panic_with, type_of};
use crate::shapes::{shape, str_of};
use kavach_kir::{RtOp, Shape, Type};
use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Mutex};

/// Pieces of at least this size are read ahead: below it, a read is cheap
/// next to the thread.
const READ_AHEAD: usize = 1024 * 1024;

pub struct Reader {
    file: BufReader<Source>,
    path: String,
    chunk: Option<usize>,
    /// The pieces the helper thread reads, once it runs. Behind a trait,
    /// as every program can free a reader: only one that reads files
    /// links the channel (decision 0024).
    ahead: Option<Box<dyn Pieces>>,
}

/// The pieces read ahead, in order.
trait Pieces: Send {
    /// The next piece, or none when the helper thread has ended.
    fn next(&self) -> Option<std::io::Result<Words>>;
}

impl Pieces for Receiver<std::io::Result<Words>> {
    fn next(&self) -> Option<std::io::Result<Words>> {
        self.recv().ok()
    }
}

/// What a reader reads: a file, or one of the fake disk's in memory
/// (spec 11.2), which isn't read ahead.
enum Source {
    File(std::fs::File),
    Fake(std::io::Cursor<Vec<u8>>),
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Source::File(f) => f.read(buf),
            Source::Fake(c) => c.read(buf),
        }
    }
}

/// A big piece of a file: its bytes in whole words, so a list can take the
/// buffer as it is (`rt_bytes.rs`), and how many bytes.
struct Words(Vec<u64>, usize);

/// One piece of at most `size` bytes of `file`; empty at the end.
fn read_piece(mut file: impl Read, size: usize) -> std::io::Result<Vec<u8>> {
    let mut piece = Vec::with_capacity(size);
    file.by_ref().take(size as u64).read_to_end(&mut piece)?;
    Ok(piece)
}

/// One big piece of at most `size` bytes of `file`: read straight into the
/// memory it stays in. Its last word is filled up with zeros, as a list's
/// buffer must be. The memory isn't zeroed first, as that would touch every
/// page of a buffer the disk is about to fill (measured 2026-11-28: a 1 GB
/// file in 64 MB pieces read in about 0.4 s this way, 0.6 to 0.7 s with
/// the buffer zeroed by `memset`, 0.8 to 1.2 s with `vec![0; n]`). So the
/// bytes go in through the system's own read (`read_into`), never through
/// a Rust slice of memory not yet written.
#[allow(unsafe_code)]
fn read_words(file: &std::fs::File, size: usize) -> std::io::Result<Words> {
    let room = size.div_ceil(8);
    let mut words: Vec<u64> = Vec::with_capacity(room);
    let at = words.as_mut_ptr().cast::<u8>();
    let mut got = 0;
    while got < size {
        // SAFETY: the `size - got` bytes from `at + got` are inside the
        // capacity, which holds `room * 8 >= size` bytes.
        match unsafe { read_into(file, at.add(got), size - got) } {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let whole = got.div_ceil(8) * 8;
    // SAFETY: the system wrote the first `got` bytes; the zeros fill the
    // rest of the last word, inside the capacity, so the first `whole`
    // bytes, a whole number of words, are written.
    unsafe {
        std::ptr::write_bytes(at.add(got), 0, whole - got);
        words.set_len(whole / 8);
    }
    if whole / 8 < room {
        words.shrink_to_fit();
    }
    Ok(Words(words, got))
}

/// Reads at most `len` bytes of `file` into the memory at `at`, which may
/// not be written yet: the system only writes it. How many it read; 0 at
/// the end.
///
/// # Safety
/// The `len` bytes at `at` are writable, and nothing else uses them.
#[cfg(unix)]
#[allow(unsafe_code)]
unsafe fn read_into(file: &std::fs::File, at: *mut u8, len: usize) -> std::io::Result<usize> {
    use std::os::fd::AsRawFd;
    // SAFETY: the caller's promise; `read` writes at most `len` bytes.
    let n = unsafe { libc::read(file.as_raw_fd(), at.cast(), len.min(isize::MAX as usize)) };
    if n < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(n as usize)
}

/// As above, on Windows.
///
/// # Safety
/// The `len` bytes at `at` are writable, and nothing else uses them.
#[cfg(windows)]
#[allow(unsafe_code)]
unsafe fn read_into(file: &std::fs::File, at: *mut u8, len: usize) -> std::io::Result<usize> {
    use std::os::windows::io::AsRawHandle;
    let mut n = 0u32;
    // SAFETY: the caller's promise; `ReadFile` writes at most `len` bytes
    // (cut to what a `u32` holds) and sets `n`. The file was opened for
    // plain reads, so no `OVERLAPPED` is needed.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::ReadFile(
            file.as_raw_handle(),
            at,
            len.min(u32::MAX as usize) as u32,
            &mut n,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        let e = std::io::Error::last_os_error();
        // A pipe whose writer closed is at its end, as `File::read` says.
        const BROKEN_PIPE: i32 = 109;
        return if e.raw_os_error() == Some(BROKEN_PIPE) {
            Ok(0)
        } else {
            Err(e)
        };
    }
    Ok(n as usize)
}

impl Reader {
    /// Starts the helper thread on its own handle of the file, which reads
    /// one piece more than the loop has asked for and waits to hand it
    /// over. It ends at the file's end or when the reader is gone.
    fn start_ahead(&mut self, size: usize) -> std::io::Result<()> {
        let Source::File(file) = self.file.get_ref() else {
            return Err(std::io::ErrorKind::Unsupported.into());
        };
        let file = file.try_clone()?;
        let (give, take) = sync_channel(0);
        std::thread::spawn(move || {
            loop {
                let piece = read_words(&file, size);
                let last = !matches!(&piece, Ok(p) if p.1 > 0);
                if give.send(piece).is_err() || last {
                    return;
                }
            }
        });
        self.ahead = Some(Box::new(take));
        Ok(())
    }

    /// The next big piece of `size` bytes; empty at the end.
    fn next_big(&mut self, size: usize) -> std::io::Result<Words> {
        if self.ahead.is_none() {
            self.start_ahead(size)?;
        }
        match self.ahead.as_ref().and_then(|a| a.next()) {
            Some(piece) => piece,
            // The helper has ended, at the file's end or after an error.
            None => Ok(Words(Vec::new(), 0)),
        }
    }
}

pub type Shared = Arc<Mutex<Reader>>;

/// 0 with `Denied(path)` set: `path` is outside this task's folders
/// (spec 8.1), whatever is there.
pub fn denied(path: &str) -> i64 {
    let e = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    crate::rt_std::fs_error("Denied", path, &e)
}

/// `fs.lines(path)` (`size` 0) and `fs.chunks(path, size)`: a reader of
/// type `code`, or 0 with the `FsError` set.
pub fn open(path: i64, size: Option<i64>, code: i64) -> i64 {
    crate::rt_tasks::turn();
    let p = str_of(path);
    release(path);
    if !crate::rt_scopes::allowed(&p) {
        return denied(&p);
    }
    crate::reads::note(RtOp::FsLines, &p, "");
    // Under `kavach test`'s `Fs` fake, the file as it is now (spec 11.2).
    let opened = match crate::rt_fake_fs::read(&p) {
        Some(data) => data.map(|d| Source::Fake(std::io::Cursor::new(d))),
        None => std::fs::File::open(&p).map(Source::File),
    };
    match opened {
        Ok(f) => alloc(
            type_of(code),
            Data::Reader(Arc::new(Mutex::new(Reader {
                file: BufReader::new(f),
                path: p,
                chunk: size.map(|n| n.max(1) as usize),
                ahead: None,
            }))),
        ),
        Err(e) => crate::rt_std::fail("open", &p, e),
    }
}

/// The next line or piece of reader `r` (owned) as an optional of type
/// `code`: `none` at the end. A failed read is 0 with the `FsError` set
/// when the loop's header handles it (`fails`, spec 14.3), else a panic.
pub fn next(r: i64, code: i64, fails: bool, line: i32) -> i64 {
    // A list, a range or a receiver read as a stream (spec 2.22).
    if let Some(item) = crate::rt_streams::next(r, code, fails, line) {
        return item;
    }
    crate::rt_tasks::turn();
    let reader = match &*crate::heap::data(r).borrow() {
        Data::Reader(x) => Arc::clone(x),
        _ => return 0,
    };
    release(r);
    let mut rd = reader.lock().unwrap_or_else(|e| e.into_inner());
    let item = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => Type::Unit,
    };
    let failed = |path: &str, e: std::io::Error| -> i64 {
        if fails {
            return crate::rt_std::fail("read", path, e);
        }
        panic_with(&format!("can't read {path}: {e}"), line)
    };
    match rd.chunk {
        None => {
            let mut raw = Vec::new();
            let n = match rd.file.read_until(b'\n', &mut raw) {
                Ok(n) => n,
                Err(e) => return failed(&rd.path, e),
            };
            if n == 0 {
                return 0;
            }
            if raw.ends_with(b"\n") {
                raw.pop();
                if raw.ends_with(b"\r") {
                    raw.pop();
                }
            }
            match String::from_utf8(raw) {
                Ok(text) => crate::shapes::new_text(&text, item),
                Err(_) => {
                    let e = std::io::Error::new(std::io::ErrorKind::InvalidData, "not UTF-8");
                    failed(&rd.path, e)
                }
            }
        }
        Some(size) if size >= READ_AHEAD && matches!(rd.file.get_ref(), Source::File(_)) => {
            match rd.next_big(size) {
                Ok(Words(_, 0)) => 0,
                Ok(Words(words, len)) => crate::rt_bytes::new_words(words, len, item),
                Err(e) => failed(&rd.path, e),
            }
        }
        Some(size) => {
            let piece = match read_piece(&mut rd.file, size) {
                Ok(piece) => piece,
                Err(e) => return failed(&rd.path, e),
            };
            if piece.is_empty() {
                return 0;
            }
            crate::rt_bytes::new_bytes(piece, item)
        }
    }
}

/// The reader ops (operands owned).
pub fn reader_op(op: RtOp, a: i64, b: i64, code: i64, line: i32) -> i64 {
    match op {
        RtOp::FsLines => open(a, None, code),
        RtOp::FsChunks => open(a, Some(b), code),
        RtOp::ReaderOf => crate::rt_streams::reader_of(a, code),
        RtOp::ReaderFromFn => crate::rt_streams::from_fn(a, code),
        RtOp::ReaderSlice => crate::rt_streams::slice_of(a, b, code, line),
        RtOp::ReaderFlat => crate::rt_streams::flat_of(a, code),
        _ => next(a, code, op == RtOp::ReaderTryNext, line),
    }
}

#[cfg(test)]
mod tests {
    use super::read_words;

    /// A file read in big pieces gives its bytes, in order, each piece's
    /// last word filled up with zeros.
    #[test]
    fn big_pieces_hold_the_files_bytes_and_zeros_after() {
        let bytes: Vec<u8> = (0..300_005u32).map(|i| (i * 7 + i / 251) as u8).collect();
        let path = std::env::temp_dir().join(format!("kavach-read-words-{}", std::process::id()));
        std::fs::write(&path, &bytes).unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let mut read = Vec::new();
        loop {
            let piece = read_words(&file, 100_003).unwrap();
            if piece.1 == 0 {
                break;
            }
            assert_eq!(piece.0.len(), piece.1.div_ceil(8));
            let all: Vec<u8> = piece.0.iter().flat_map(|w| w.to_le_bytes()).collect();
            assert!(all[piece.1..].iter().all(|b| *b == 0), "zeros after");
            read.extend_from_slice(&all[..piece.1]);
        }
        drop(file);
        let _ = std::fs::remove_file(&path);
        assert_eq!(read, bytes);
    }
}
