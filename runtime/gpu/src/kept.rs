// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists kept in GPU memory while the program holds them (spec 15.7,
//! decision 0172): room made when that memory is full, some items of a
//! list written over, and a draw's list sent once. Which lists are kept
//! is the runtime's (`runtime/native/features/src/rt_gpu/kept.rs`).

use crate::{Gpu, Resident, devices, spare};
use std::sync::{Arc, OnceLock};

/// Lets the kept list used longest ago on a device leave its memory:
/// given the device's number, whether one left.
static ROOM: OnceLock<fn(usize) -> bool> = OnceLock::new();

/// Says what makes room when GPU memory is full (once, at the start).
pub fn on_full(make_room: fn(usize) -> bool) {
    let _ = ROOM.set(make_room);
}

impl Gpu {
    /// A new buffer of `size` bytes for a list's items or results. When
    /// GPU memory is full, kept lists leave it, the one used longest ago
    /// first, until the buffer fits. With none left, it is made as
    /// before: the device's error then marks it lost (spec 15.6), and the
    /// CPU does the work.
    pub(crate) fn items_buffer(&self, size: u64) -> wgpu::Buffer {
        let desc = wgpu::BufferDescriptor {
            label: None,
            size,
            usage: spare::RESULTS,
            mapped_at_creation: false,
        };
        loop {
            let scope = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            let buffer = self.device.create_buffer(&desc);
            if crate::device::block_on(scope.pop()).is_none() {
                return buffer;
            }
            drop(buffer);
            spare::clear(self);
            if !ROOM.get().is_some_and(|make_room| make_room(self.index)) {
                return self.device.create_buffer(&desc);
            }
        }
    }
}

/// Writes `bytes`, whole words, over `items` from word `at`, before the
/// GPU's next work (spec 15.7: only the items set go over).
pub fn write(items: &Resident, at: usize, bytes: &[u8]) {
    items.gpu.upload(&items.buffer, 4 * at as u64, bytes);
}

/// `bytes`, a list's words, sent to the GPU that draws, to stay there
/// (spec 15.7); `None` with no GPU or no words.
pub fn send(bytes: &[u8]) -> Option<Resident> {
    let gpu = devices::gpu()?;
    if bytes.is_empty() || gpu.is_lost() {
        return None;
    }
    Some(Resident {
        buffer: Arc::new(gpu.load(bytes)),
        words: bytes.len() / 4,
        gpu,
    })
}
