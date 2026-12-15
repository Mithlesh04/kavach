// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! GPU compute for `gpu fn` (spec 15, decision 0044), through `wgpu`.
//!
//! A kernel is WGSL from `compiler/backend/wgsl`, with four buffers of
//! 32-bit words: the items, the results, `info` (the item count, then the
//! captured values) and `stop` (set by the first item that panics: a
//! flag, what happened, and its two operands).

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;

mod background;
pub use background::{in_background, in_driver, settle};
mod canvas;
mod choice;
mod compile;
mod device;
mod devices;
pub mod draw;
pub mod features;
mod first;
mod layout;
pub mod lost;
mod picture;
mod pipelines;
pub mod present;
pub mod render;
mod sampler;
mod store;
pub mod texture;
use device::{Gpu, Pending};
pub use devices::{available, check_launch, missing, ready, start};
mod listing;
pub use listing::adapters;

/// Items per workgroup: the size every kernel declares.
pub const WORKGROUP: u32 = 256;

/// Why the GPU gave no list.
#[derive(Debug, PartialEq)]
pub enum GpuError {
    /// No usable GPU, or it failed: the CPU does the work instead.
    Unavailable,
    /// An item stopped as the CPU would panic: what happened (the codes
    /// of `compiler/backend/wgsl`) and its two operands.
    Stopped {
        code: u32,
        a: u32,
        b: u32,
        line: u32,
    },
}

/// A list's items in GPU memory, which a later `map` reads without
/// copying them over again.
#[derive(Clone)]
pub struct Resident {
    buffer: Arc<wgpu::Buffer>,
    /// Its 32-bit words: an item may take several.
    words: usize,
    /// The device whose memory holds it (spec 15.6).
    gpu: &'static Gpu,
}

/// The last holder of a result buffer leaves it for a later `map`.
impl Drop for Resident {
    fn drop(&mut self) {
        if Arc::strong_count(&self.buffer) == 1 {
            spare::give(self.gpu, &self.buffer);
        }
    }
}

impl Resident {
    /// The bytes it takes in GPU memory.
    pub fn bytes(&self) -> usize {
        4 * self.words
    }

    /// Its buffer and words, for a draw (`render.rs`).
    pub(crate) fn parts(&self) -> (&wgpu::Buffer, usize) {
        (&self.buffer, self.words)
    }

    /// The number of the device holding it.
    pub fn device(&self) -> usize {
        self.gpu.index
    }

    /// Whether the device holding it was lost, and its items with it
    /// (spec 15.6).
    pub fn is_lost(&self) -> bool {
        self.gpu.is_lost()
    }

    /// Whether it is in `gpu`'s memory, as that device is open now.
    pub(crate) fn is_on(&self, gpu: &Gpu) -> bool {
        self.gpu.is(gpu)
    }

    /// Whether `other` is in the same GPU memory, as a slice read in
    /// place is in its list's (spec 15.4).
    pub fn shares(&self, other: &Resident) -> bool {
        Arc::ptr_eq(&self.buffer, &other.buffer)
    }
}

/// The items a `map` reads: 32-bit words (little-endian) to copy over, or
/// ones already in GPU memory.
#[derive(Clone, Copy)]
pub enum Items<'a> {
    Bytes(&'a [u8]),
    Resident(&'a Resident),
}

/// What a `map` leaves in GPU memory, for later ones: the items it copied
/// over, and its results. Each is `None` when the work took more than one
/// dispatch, or the items were resident already.
pub struct Kept {
    pub items: Option<Resident>,
    pub results: Option<Resident>,
}

/// Buffer `buffer` bound at `binding`.
fn entry(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}

/// How every kernel declares its items (`compiler/backend/wgsl`), and
/// how one that writes its results over them does.
const ITEMS: &str = "var<storage, read> items:";
const ITEMS_WRITTEN: &str = "var<storage, read_write> items:";

impl Gpu {
    /// A buffer holding `contents`.
    fn init(&self, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
    }

    /// A buffer holding a list's items, to read or write over. A new buffer
    /// made with its contents has them written twice, first as zeros
    /// (`wgpu`, mapped at creation), so it is made empty and written once,
    /// when no spare one is there.
    fn load(&self, items: &[u8]) -> wgpu::Buffer {
        let size = items.len().max(4) as u64;
        let buffer = spare::take(self, size).unwrap_or_else(|| self.items_buffer(size));
        self.upload(&buffer, 0, items);
        buffer
    }

    /// Maps `staging` to read, waiting for submission `index`, or for all
    /// the GPU's work so far.
    fn wait_mapped(
        &self,
        staging: &wgpu::Buffer,
        index: Option<wgpu::SubmissionIndex>,
    ) -> Result<(), GpuError> {
        self.wait_mapped_for(staging, wgpu::MapMode::Read, index)
    }

    /// Maps `staging` to read or write (`mode`), as `wait_mapped`.
    pub(crate) fn wait_mapped_for(
        &self,
        staging: &wgpu::Buffer,
        mode: wgpu::MapMode,
        index: Option<wgpu::SubmissionIndex>,
    ) -> Result<(), GpuError> {
        let (tell, told) = mpsc::channel();
        staging.slice(..).map_async(mode, move |r| {
            let _ = tell.send(r.is_ok());
        });
        let wait = wgpu::PollType::Wait {
            submission_index: index,
            timeout: None,
        };
        self.device.poll(wait).map_err(|_| GpuError::Unavailable)?;
        // The work is done, so its timer's results are in.
        timers::sent(&self.device, &self.queue, None);
        let start = Instant::now();
        mapped(
            &told,
            Duration::from_millis(1),
            || start.elapsed(),
            || {
                if self.is_lost() {
                    return Err(GpuError::Unavailable);
                }
                let again = self.device.poll(wgpu::PollType::Poll);
                again.map(drop).map_err(|_| GpuError::Unavailable)
            },
        )
    }

    /// One dispatch over the `n` items in buffer `input`, which fit the
    /// buffers, writing as many words of results into `out`, or leaving
    /// them on the GPU when there is no `out`. Gives the buffer the
    /// results are in, on the GPU. It waits for the work, so a panic is
    /// reported before the program goes on; but with no `out` and a
    /// `late` kernel, it goes on at once, and `late::finish` reads the
    /// stop flag later (decision 0061). With `into`, the results go
    /// there: the items' own buffer, for a `map` that writes over them.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &'static self,
        pipeline: &wgpu::ComputePipeline,
        input: &wgpu::Buffer,
        n: usize,
        out_words: usize,
        captures: &[u32],
        out: Option<&mut [u8]>,
        late: Option<&str>,
        into: Option<&wgpu::Buffer>,
    ) -> Result<wgpu::Buffer, GpuError> {
        let run = self.submit(pipeline, input, n, out_words, captures, out.is_some(), into);
        if let (None, Some(kernel)) = (&out, late) {
            late::keep(run.staging, kernel, run.index, run.pending);
            return Ok(run.output);
        }
        self.read_back(&run.staging, run.back, out, None)?;
        Ok(run.output)
    }

    /// Queues one dispatch, and the copies of its stop flag, and of its
    /// `out_words` words of results when `back`, for reading later.
    #[allow(clippy::too_many_arguments)]
    fn submit(
        &'static self,
        pipeline: &wgpu::ComputePipeline,
        input: &wgpu::Buffer,
        n: usize,
        out_words: usize,
        captures: &[u32],
        back: bool,
        into: Option<&wgpu::Buffer>,
    ) -> Submitted {
        let bytes =
            |words: &[u32]| -> Vec<u8> { words.iter().flat_map(|w| w.to_le_bytes()).collect() };
        let init = |contents: &[u8], usage| self.init(contents, usage);
        let mut info = vec![n as u32];
        info.extend_from_slice(captures);
        let info = init(&bytes(&info), wgpu::BufferUsages::STORAGE);
        let out_size = (out_words.max(1) * 4) as u64;
        let output = into.cloned().or_else(|| spare::take(self, out_size));
        let output = output.unwrap_or_else(|| self.items_buffer(out_size));
        let stop = init(
            &[0u8; 20],
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        // Only the stop words come back when the results stay.
        let back = if back { out_size } else { 0 };
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: back + 20,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: if into.is_some() {
                &self.in_place
            } else {
                &self.layout
            },
            entries: &[
                entry(0, input),
                entry(1, &output),
                entry(2, &info),
                entry(3, &stop),
            ],
        });
        let (x, y) = dispatch(n);
        devices::note_work(self.index, n as u64);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let timer = timers::start(&self.device, &mut encoder, "gpu map");
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(x, y, 1);
        }
        if back > 0 {
            encoder.copy_buffer_to_buffer(&output, 0, &staging, 0, out_size);
        }
        encoder.copy_buffer_to_buffer(&stop, 0, &staging, back, 20);
        if let Some(t) = &timer {
            timers::stop(&mut encoder, t);
        }
        let index = self.queue.submit([encoder.finish()]);
        timers::sent(&self.device, &self.queue, timer);
        Submitted {
            output,
            staging,
            back,
            index,
            pending: Pending::new(self),
        }
    }

    /// Waits for a dispatch's work (`index`, or all so far), and reads what
    /// it left in `staging`: `back` bytes of results into `out`, then its
    /// stop flag.
    fn read_back(
        &self,
        staging: &wgpu::Buffer,
        back: u64,
        out: Option<&mut [u8]>,
        index: Option<wgpu::SubmissionIndex>,
    ) -> Result<(), GpuError> {
        self.wait_mapped(staging, index)?;
        let view = staging
            .slice(..)
            .get_mapped_range()
            .map_err(|_| GpuError::Unavailable)?;
        let at = back as usize;
        let stopped: Vec<u32> = view[at..at + 20]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        if let Some(out) = out {
            let len = out.len().min(back as usize);
            out[..len].copy_from_slice(&view[..len]);
        }
        drop(view);
        staging.unmap();
        if stopped[0] != 0 {
            return Err(GpuError::Stopped {
                code: stopped[1],
                a: stopped[2],
                b: stopped[3],
                line: stopped[4],
            });
        }
        Ok(())
    }
}

/// A dispatch in the GPU's queue.
struct Submitted {
    output: wgpu::Buffer,
    staging: wgpu::Buffer,
    /// The bytes of results copied to `staging`, ahead of the stop flag.
    back: u64,
    index: wgpu::SubmissionIndex,
    /// Counts it in the device's work until it is read.
    pending: Pending,
}

/// Waits for a buffer's mapping, which `told` reports. `wgpu` calls back
/// on the thread whose poll or submit found the mapping done, once that
/// call lets go of the device: with several threads on one device, the
/// callback may still be on its way when this thread's own wait ends.
/// So it is waited for, polling again each `step` (`poll_again`), and
/// only a failed mapping or a lost device is `Unavailable`, never a slow
/// callback. A callback that hasn't come `NO_CALLBACK` after the work
/// finished (`waited`) never will: that is `Unavailable` too, so a
/// program can't hang on it.
fn mapped(
    told: &mpsc::Receiver<bool>,
    step: Duration,
    mut waited: impl FnMut() -> Duration,
    mut poll_again: impl FnMut() -> Result<(), GpuError>,
) -> Result<(), GpuError> {
    loop {
        match told.recv_timeout(step) {
            Ok(true) => return Ok(()),
            Ok(false) | Err(RecvTimeoutError::Disconnected) => return Err(GpuError::Unavailable),
            Err(RecvTimeoutError::Timeout) if waited() >= NO_CALLBACK => {
                return Err(GpuError::Unavailable);
            }
            Err(RecvTimeoutError::Timeout) => poll_again()?,
        }
    }
}

/// How long `mapped` waits for a callback after the GPU's work is done.
const NO_CALLBACK: Duration = Duration::from_secs(60);

/// The workgroups for `n` items, as a grid: at most 65,535 across.
fn dispatch(n: usize) -> (u32, u32) {
    let groups = (n as u32).div_ceil(WORKGROUP).max(1);
    let x = groups.min(65_535);
    (x, groups.div_ceil(x))
}

mod filter;
pub use filter::{filter, gives_places};
mod grouped;
pub use grouped::{float_keys, slot_words, slots_for, sums_per_key};
mod map;
pub use map::{map, map_range, out_width, prepare, read};
mod indirect;
mod kept;
pub mod ktx2;
mod late;
mod mips;
pub use kept::{on_full, send, write};
mod later;
mod pipeline;
mod run;
pub use pipeline::wgsl_errors;
pub use run::{run, run_lists, run_textures, run_varies};
mod slice;
pub use slice::{ITEM_AT, in_place, map_slice, slice, slice_words};
mod spare;
mod split;
pub mod tensor;
pub use split::{cpu_ns, work_per_item};
mod timers;
mod upload;
pub use late::{Stop, finish, finish_before, flags_so_far};
pub use later::{Later, reduce, reduce_later};

#[cfg(test)]
mod tests;
