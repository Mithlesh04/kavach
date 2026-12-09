// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Items copied to the GPU through buffers of our own, used in turn.
//!
//! `queue.write_buffer` copies into a staging buffer of `wgpu`'s, and makes a
//! new one when its earlier ones are still in use: making a 64 MB one took
//! 100–280 ms, every few chunks of a stream (benchmarks/gpu). These buffers
//! are made once and written again once the GPU has copied out of them.
//! A frame's draws put their words one after another in a buffer of its
//! own, which later frames use again (`Words`).

use super::Gpu;
use std::sync::Mutex;

/// A buffer the CPU writes items into, and the copy that last read it,
/// on the device at `gpu` (a device opened again keeps its number).
struct Upload {
    buffer: wgpu::Buffer,
    used: wgpu::SubmissionIndex,
    gpu: usize,
}

/// The upload buffers, the most recently used last.
static RING: Mutex<Vec<Upload>> = Mutex::new(Vec::new());

/// Buffers of one size used in turn: while the GPU copies out of one, the
/// next chunk's items are written into the other.
const TURNS: usize = 2;

/// The most upload buffers kept, of any sizes: past it, the oldest is let go.
const MOST: usize = 4;

/// Writes smaller than this go through `queue.write_buffer`, whose staging
/// buffers of that size are quick to make.
const LEAST: usize = 1 << 20;

impl Gpu {
    /// Copies `items` into `buffer` from byte `at`, before the next work.
    pub(crate) fn upload(&self, buffer: &wgpu::Buffer, at: u64, items: &[u8]) {
        let size = items.len() as u64;
        if items.len() < LEAST || !size.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT) {
            self.queue.write_buffer(buffer, at, items);
            return;
        }
        // The ring is locked only to take a buffer out and put it back,
        // so a task loading items never holds up a frame's words while it
        // waits for the GPU (spec 14.24).
        let me = std::ptr::from_ref(self) as usize;
        let fits = |u: &Upload| u.buffer.size() == size && u.gpu == me;
        let old = {
            let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
            let same = ring.iter().filter(|u| fits(u)).count();
            match ring.iter().position(fits) {
                Some(i) if same >= TURNS => Some(ring.remove(i)),
                _ => None,
            }
        };
        let staging = match old {
            Some(old) => {
                let written =
                    self.wait_mapped_for(&old.buffer, wgpu::MapMode::Write, Some(old.used));
                if written.is_err() {
                    self.queue.write_buffer(buffer, at, items);
                    return;
                }
                old.buffer
            }
            None => self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("kavach upload"),
                size,
                usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: true,
            }),
        };
        match staging.slice(..).get_mapped_range_mut() {
            Ok(mut view) => view.copy_from_slice(items),
            Err(_) => {
                self.queue.write_buffer(buffer, at, items);
                return;
            }
        }
        staging.unmap();
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&staging, 0, buffer, at, size);
        let used = self.queue.submit([encoder.finish()]);
        let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
        ring.push(Upload {
            buffer: staging,
            used,
            gpu: me,
        });
        if ring.len() > MOST {
            ring.remove(0);
        }
    }
}

/// The words of a frame's draws (spec 15.3), one draw's after another in
/// one buffer, so a frame of many draws makes no buffer for each. They
/// are kept on the CPU and sent in one write before the frame is. The
/// buffer goes back to its device when the frame is let go, for a later
/// frame: the queue writes there only after the work sent before.
#[derive(Default)]
pub(crate) struct Words {
    /// The buffer, and the device it goes back to.
    buffer: Option<(&'static Gpu, wgpu::Buffer)>,
    /// What the buffer holds from its start, not yet sent.
    bytes: Vec<u8>,
}

/// Each draw's words start at a multiple of this: the most any GPU asks
/// of a shared value's place (`min_storage_buffer_offset_alignment`), and
/// a multiple of what vertices and indices ask.
const ALIGN: u64 = 256;

/// The smallest buffer made for draws' words.
const FIRST: u64 = 1 << 16;

/// Where words of `size` bytes go after `used` bytes, in a buffer of
/// `room`: `None` when they don't fit.
fn place(used: u64, size: u64, room: u64) -> Option<u64> {
    let at = used.next_multiple_of(ALIGN);
    (at + size <= room).then_some(at)
}

/// The size of the next buffer, after one of `old` bytes was too small
/// for `size` more: twice as big, or more, and at most `most` unless
/// `size` alone is more.
fn grown(old: u64, size: u64, most: u64) -> u64 {
    let want = (2 * old).max(size).max(FIRST).next_power_of_two();
    want.min(most).max(size)
}

impl Words {
    /// Puts `words` after this frame's earlier ones, or one zero word
    /// when there are none: the buffer, and the bytes of it they take.
    pub(crate) fn put(
        &mut self,
        g: &'static Gpu,
        words: &[u32],
    ) -> (wgpu::Buffer, std::ops::Range<u64>) {
        let words = if words.is_empty() { &[0][..] } else { words };
        let size = 4 * words.len() as u64;
        let room = self.buffer.as_ref().map_or(0, |(_, b)| b.size());
        let at = match place(self.bytes.len() as u64, size, room) {
            Some(at) => at,
            None => {
                self.send();
                // A full buffer stays with the draws recorded from it,
                // which `wgpu` keeps until they are done; the next one is
                // bigger. A frame's first takes one a frame let go.
                let (spare, old) = match self.buffer.take() {
                    Some((_, full)) => (None, full.size()),
                    None => {
                        let spare = g.draws.lock().unwrap_or_else(|e| e.into_inner()).pop();
                        let old = spare.as_ref().map_or(0, |b| b.size());
                        (spare, old)
                    }
                };
                let most = g.device.limits().max_buffer_size;
                let buffer = spare.filter(|b| b.size() >= size).unwrap_or_else(|| {
                    g.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("kavach draws"),
                        size: grown(old, size, most),
                        usage: wgpu::BufferUsages::VERTEX
                            | wgpu::BufferUsages::INDEX
                            | wgpu::BufferUsages::INDIRECT
                            | wgpu::BufferUsages::STORAGE
                            | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    })
                });
                self.buffer = Some((g, buffer));
                0
            }
        };
        self.bytes.resize(at as usize, 0);
        self.bytes
            .extend(words.iter().flat_map(|w| w.to_le_bytes()));
        let (_, buffer) = self.buffer.as_ref().expect("a buffer was just set");
        (buffer.clone(), at..at + size)
    }

    /// Writes the words put so far into the buffer, before the work that
    /// draws from them is sent.
    pub(crate) fn send(&mut self) {
        if let Some((g, buffer)) = &self.buffer
            && !self.bytes.is_empty()
        {
            g.upload(buffer, 0, &self.bytes);
        }
        self.bytes.clear();
    }
}

/// A frame let go gives its buffer back, for a later frame.
impl Drop for Words {
    fn drop(&mut self) {
        if let Some((g, buffer)) = self.buffer.take() {
            let mut spare = g.draws.lock().unwrap_or_else(|e| e.into_inner());
            if spare.len() < MOST {
                spare.push(buffer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ALIGN, FIRST, grown, place};

    #[test]
    fn draws_words_go_one_after_another_at_aligned_places() {
        assert_eq!(place(0, 12, 1024), Some(0));
        assert_eq!(place(12, 12, 1024), Some(ALIGN), "after the first");
        assert_eq!(place(ALIGN, 4, 1024), Some(ALIGN), "already aligned");
        assert_eq!(place(1000, 4, 1024), None, "past the end");
        assert_eq!(place(0, 1024, 1024), Some(0), "just fits");
        assert_eq!(place(0, 4, 0), None, "no buffer yet");
    }

    #[test]
    fn a_full_buffer_is_followed_by_a_bigger_one() {
        let most = 1 << 30;
        assert_eq!(grown(0, 12, most), FIRST, "the first");
        assert_eq!(grown(FIRST, 12, most), 2 * FIRST, "twice as big");
        assert_eq!(grown(FIRST, 5 * FIRST, most), 8 * FIRST, "big words");
        assert_eq!(grown(1 << 29, 12, most), most, "at most the most");
        assert_eq!(grown(0, most + 4, most), most + 4, "too big for any");
    }
}
