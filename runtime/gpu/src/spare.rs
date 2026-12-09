// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Buffers of items and results no list holds any more, kept for the next
//! `map` of the same size. A new buffer is filled with zeros before its first use;
//! one used before isn't, so a frame loop writes into the buffers of the
//! frames before it (300 frames of 1 million particles in CUDA: 75 ms
//! with a new buffer each frame, 44 ms with two in turn).

use crate::Gpu;
use std::sync::Mutex;

/// The usage of every buffer of items or results: also as vertices,
/// instances, indices or commands, so a draw reads a kept list where it
/// is (15.7).
pub(crate) const RESULTS: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::COPY_SRC)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::VERTEX)
    .union(wgpu::BufferUsages::INDEX)
    .union(wgpu::BufferUsages::INDIRECT);

/// The spare buffers, each with its device (`key`), the newest last.
static SPARE: Mutex<Vec<(usize, wgpu::Buffer)>> = Mutex::new(Vec::new());

/// Which device a buffer is of: a device opened again after a loss keeps
/// its number, so it is told apart by where it is.
fn key(gpu: &Gpu) -> usize {
    std::ptr::from_ref(gpu) as usize
}

/// The most spare buffers kept: past it, the oldest is let go of.
const MOST: usize = 4;

/// Keeps `buffer`, of device `gpu`, for later, when it is one of those
/// and the device isn't lost.
pub(crate) fn give(gpu: &Gpu, buffer: &wgpu::Buffer) {
    if buffer.usage() != RESULTS || gpu.is_lost() {
        return;
    }
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    spare.push((key(gpu), buffer.clone()));
    if spare.len() > MOST {
        spare.remove(0);
    }
}

/// A spare result buffer of device `gpu`, of `size` bytes, if one is
/// kept.
pub(crate) fn take(gpu: &Gpu, size: u64) -> Option<wgpu::Buffer> {
    let device = key(gpu);
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    let at = (spare.iter()).rposition(|(d, b)| *d == device && b.size() == size)?;
    Some(spare.remove(at).1)
}

/// Lets go of device `gpu`'s spare buffers: its memory is full, or it
/// was lost.
pub(crate) fn clear(gpu: &Gpu) {
    let device = key(gpu);
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    spare.retain(|(d, _)| *d != device);
}
