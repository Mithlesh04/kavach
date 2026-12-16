// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the GPU worked out, read by the CPU: results, stop flags,
//! pictures and timers all come back through a [`ReadBack`], the only
//! kind of buffer mapped for reading.
//!
//! Each copy into one is followed by a barrier that shows its bytes to the
//! CPU. `wgpu` leaves that barrier out (github.com/gfx-rs/wgpu/issues/9306).
//! Without it, a wait for the work can end with the bytes still in the
//! GPU's cache, and the CPU reads what the memory held before: an Intel
//! UHD 770 gave up to 45 of 100 reductions wrong when more work was
//! queued behind them.

use crate::{Gpu, GpuError};

/// A buffer the GPU copies into and the CPU then reads.
pub(crate) struct ReadBack(wgpu::Buffer);

impl ReadBack {
    /// One of `size` bytes.
    pub(crate) fn new(device: &wgpu::Device, size: u64) -> ReadBack {
        ReadBack(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kavach read back"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }))
    }

    /// Copies the first `size` bytes of `from` here, from byte `at`.
    pub(crate) fn copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        from: &wgpu::Buffer,
        at: u64,
        size: u64,
    ) {
        encoder.copy_buffer_to_buffer(from, 0, &self.0, at, size);
        self.show(encoder);
    }

    /// Copies `texture`'s first level here, its rows `row` bytes apart.
    pub(crate) fn copy_texture(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        row: u32,
    ) {
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.0,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(texture.height()),
                },
            },
            wgpu::Extent3d {
                width: texture.width(),
                height: texture.height(),
                depth_or_array_layers: 1,
            },
        );
        self.show(encoder);
    }

    /// The barrier after a copy: its bytes are the CPU's to read once the
    /// work is done.
    fn show(&self, encoder: &mut wgpu::CommandEncoder) {
        let read = wgpu::wgt::BufferTransition {
            buffer: &self.0,
            state: wgpu::wgt::BufferUses::MAP_READ,
        };
        encoder.transition_resources([read].into_iter(), std::iter::empty());
    }

    /// Waits for submission `index`, or for all the GPU's work so far:
    /// then `read` gives the bytes.
    pub(crate) fn wait(
        &self,
        gpu: &Gpu,
        index: Option<wgpu::SubmissionIndex>,
    ) -> Result<(), GpuError> {
        gpu.wait_mapped(&self.0, wgpu::MapMode::Read, index)
    }

    /// Calls `then` once the work is done, with whether `read` can give
    /// the bytes, from a later poll of the device.
    pub(crate) fn when_done(&self, then: impl FnOnce(bool) + Send + 'static) {
        let all = self.0.slice(..);
        all.map_async(wgpu::MapMode::Read, move |r| then(r.is_ok()));
    }

    /// What `look` finds in the bytes, after the wait for them; another
    /// copy may then go here.
    pub(crate) fn read<T>(&self, look: impl FnOnce(&[u8]) -> T) -> Result<T, GpuError> {
        let view = self.0.slice(..).get_mapped_range();
        let view = view.map_err(|_| GpuError::Unavailable)?;
        let found = look(&view);
        drop(view);
        self.0.unmap();
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use crate::{GpuError, devices};
    use std::collections::VecDeque;

    /// Each item plus one.
    const NEXT: &str = "
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < info[0]) { out[id.x] = items[id.x] + 1u; }
    if (info[0] == 0u) { atomicStore(&stop[0], 1u); }
}
";

    /// As a stream's loop does, on one thread: each result is read while
    /// the next work is already queued, on each GPU there is. With no
    /// barrier after the copies, an Intel UHD 770 gives old bytes for a
    /// quarter of these reads or more.
    #[test]
    fn results_are_whole_with_more_work_queued_behind_them() {
        const WORDS: usize = 64;
        const ROUNDS: u32 = 500;
        for gpu in (0..devices::table().len()).filter_map(devices::device) {
            let pipeline = gpu.pipeline(NEXT, false);
            let mut queued = VecDeque::new();
            let mut wrong = 0;
            for round in 0..ROUNDS {
                let first = round * 1000;
                let numbers = |from: u32| -> Vec<u8> {
                    let all = from..from + WORDS as u32;
                    all.flat_map(u32::to_le_bytes).collect()
                };
                let input = gpu.load(&numbers(first));
                let run = gpu.submit(&pipeline, &input, WORDS, WORDS, &[], true, None);
                queued.push_back((numbers(first + 1), run));
                let keep = if round + 1 == ROUNDS { 0 } else { 1 };
                while queued.len() > keep {
                    let (want, run) = queued.pop_front().expect("one is queued");
                    let mut got = vec![0; 4 * WORDS];
                    match gpu.read_back(&run.staging, run.back, Some(&mut got), Some(run.index)) {
                        Err(GpuError::Unavailable) => return,
                        done => wrong += u32::from(done.is_err() || got != want),
                    }
                }
            }
            assert_eq!(wrong, 0, "of {ROUNDS} reads on GPU {}", gpu.index);
        }
    }

    /// A buffer mapped for reading anywhere else could miss the barrier.
    #[test]
    fn nothing_else_maps_a_buffer_for_reading() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for file in std::fs::read_dir(src).unwrap() {
            let path = file.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let reads = text.contains("MapMode::Read") || text.contains("BufferUsages::MAP_READ");
            assert_eq!(reads, path.ends_with("read_back.rs"), "{}", path.display());
        }
    }
}
