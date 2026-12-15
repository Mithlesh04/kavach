// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.run` on the GPU (spec 15.7): a kernel run once for each number
//! from 0 to `n - 1`, on the lists where they are. Its lists are its
//! storage buffers, those it sets read and written in place; `info`, a
//! uniform buffer, holds `n`, the lists' lengths and its values; `stop`
//! is every kernel's (`compiler/backend/wgsl/src/kernel.rs`). Its header
//! says what each list is: `// kernel w4 r1`, and `// textures 0 2`
//! where its values hold the textures it stores into, each bound after
//! `stop` as a storage view of its first layer. Like every GPU call, a run
//! goes into the device's queue in the program's order, after the maps,
//! writes of items and runs before it.

use crate::device::Pending;
use crate::{Gpu, GpuError, Items, Resident, devices, entry, late};
use std::sync::Arc;

/// What a kernel does with each of its lists, from its header: whether
/// it sets their items (by atomics too), and each item's words. `None`
/// for a kernel that isn't a `gpu.run`'s.
pub fn run_lists(wgsl: &str) -> Option<Vec<(bool, usize)>> {
    let line = (wgsl.lines().take_while(|l| l.starts_with("//")))
        .find_map(|l| l.strip_prefix("// kernel"))?;
    line.split_whitespace()
        .map(|k| {
            let written = k.starts_with(['w', 'a']);
            Some((written, k.get(1..)?.parse().ok()?))
        })
        .collect()
}

/// Where kernel `wgsl`'s values hold the numbers of the textures it
/// stores into (spec 15.7), from its header: `// textures 0 2`.
pub fn run_textures(wgsl: &str) -> Vec<usize> {
    (wgsl.lines().take_while(|l| l.starts_with("//")))
        .find_map(|l| l.strip_prefix("// textures"))
        .map(|l| {
            l.split_whitespace()
                .filter_map(|k| k.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether kernel `wgsl`'s results depend on how its numbers run: it
/// changes a list by atomics (`a` in its header), whose order they
/// decide, or uses subgroups, which the GPU makes (spec 15.8).
pub fn run_varies(wgsl: &str) -> bool {
    let atomics = (wgsl.lines().take_while(|l| l.starts_with("//")))
        .find_map(|l| l.strip_prefix("// kernel"))
        .is_some_and(|kinds| kinds.split_whitespace().any(|k| k.starts_with('a')));
    atomics || !crate::features::needs(wgsl).is_empty()
}

/// Runs kernel `wgsl` for each number from 0 to `n - 1` on the device
/// that holds its lists (or the one chosen for it, spec 15.6), with
/// `info`'s values after `n` and the lists' lengths. Gives each list's
/// items in that device's memory: those it set are changed there only.
/// With `late`, it doesn't wait for the GPU, and a stop is found by
/// `finish` (decision 0061).
pub fn run(
    wgsl: &str,
    n: usize,
    lists: &[Items],
    info: &[u32],
    late: bool,
) -> Result<Vec<Resident>, GpuError> {
    // It runs where its textures are, or else its lists.
    let textures: Vec<i64> = (run_textures(wgsl).iter())
        .filter_map(|&k| info.get(k).map(|w| i64::from(*w)))
        .collect();
    let holder = (textures.first().and_then(|&n| crate::store::device_of(n))).or_else(|| {
        lists.iter().find_map(|l| match l {
            Items::Resident(r) => Some(r.device()),
            Items::Bytes(_) => None,
        })
    });
    loop {
        let gpu = devices::pick(wgsl, holder).ok_or(GpuError::Unavailable)?;
        // A device without what the kernel needs leaves it to the CPU.
        if !crate::features::may_run(gpu, wgsl) {
            return Err(GpuError::Unavailable);
        }
        match run_on(gpu, wgsl, n, (lists, &textures), info, late) {
            Err(GpuError::Unavailable) if gpu.is_lost() => continue,
            done => return done,
        }
    }
}

/// `run` on device `gpu`, the lists first moved to its memory; the
/// textures must be there, or the CPU runs it.
fn run_on(
    gpu: &'static Gpu,
    wgsl: &str,
    n: usize,
    (lists, textures): (&[Items], &[i64]),
    info: &[u32],
    late: bool,
) -> Result<Vec<Resident>, GpuError> {
    let stores = crate::store::for_run(gpu, textures).ok_or(GpuError::Unavailable)?;
    let mut held = Vec::new();
    for items in lists {
        let resident = match *items {
            Items::Resident(r) if r.device() == gpu.index => r.clone(),
            Items::Resident(r) => {
                let mut bytes = vec![0u8; r.bytes()];
                crate::read(r, &mut bytes)?;
                load(gpu, &bytes)?
            }
            Items::Bytes(b) => load(gpu, b)?,
        };
        held.push(resident);
    }
    let (sized, (x, y)) = groups(wgsl, n, info);
    let pipeline = gpu.pipeline(&sized, false);
    // `info` is `vec4`s in WGSL: whole ones.
    let mut words = vec![n as u32];
    words.extend(held.iter().map(|r| r.words as u32));
    words.extend_from_slice(info);
    words.resize(words.len().div_ceil(4).max(1) * 4, 0);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let info = gpu.init(&bytes, wgpu::BufferUsages::UNIFORM);
    let stop = gpu.init(
        &[0u8; 20],
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 20,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut entries: Vec<wgpu::BindGroupEntry> = (held.iter().enumerate())
        .map(|(k, r)| entry(k as u32, &r.buffer))
        .collect();
    entries.push(entry(held.len() as u32, &info));
    entries.push(entry(held.len() as u32 + 1, &stop));
    for (k, view) in stores.iter().enumerate() {
        entries.push(wgpu::BindGroupEntry {
            binding: held.len() as u32 + 2 + k as u32,
            resource: wgpu::BindingResource::TextureView(view),
        });
    }
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    crate::devices::note_work(gpu.index, n as u64);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let timer = crate::timers::start(&gpu.device, &mut encoder, "gpu run");
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(x, y, 1);
    }
    encoder.copy_buffer_to_buffer(&stop, 0, &staging, 0, 20);
    if let Some(t) = &timer {
        crate::timers::stop(&mut encoder, t);
    }
    let index = gpu.queue.submit([encoder.finish()]);
    crate::timers::sent(&gpu.device, &gpu.queue, timer);
    match late {
        true => late::keep(staging, wgsl, index, Pending::new(gpu)),
        false => gpu.read_back(&staging, 0, None, Some(index))?,
    }
    Ok(held)
}

/// The kernel to build and the groups to run for `n` numbers: a kernel
/// run in groups (`// group`, spec 15.9) with its size, the first of its
/// values in `info`, written into it, one group for each `size` numbers;
/// any other as it is, in groups of 256.
fn groups(wgsl: &str, n: usize, info: &[u32]) -> (String, (u32, u32)) {
    let grouped = (wgsl.lines().take_while(|l| l.starts_with("//"))).any(|l| l == "// group");
    let size = info.first().copied().filter(|_| grouped).unwrap_or(0);
    if size == 0 {
        return (wgsl.to_string(), crate::dispatch(n));
    }
    let line = format!("const group_size: u32 = {size}u;");
    let sized = wgsl.replacen("const group_size: u32 = 256u;", &line, 1);
    let count = (n as u32 / size).max(1);
    let x = count.min(65_535);
    (sized, (x, count.div_ceil(x)))
}

/// `bytes`, a list's words, in `gpu`'s memory; `Unavailable` when they
/// don't fit one binding, so the CPU runs the kernel (spec 15.7).
fn load(gpu: &'static Gpu, bytes: &[u8]) -> Result<Resident, GpuError> {
    if bytes.len() / 4 > gpu.max_items {
        return Err(GpuError::Unavailable);
    }
    Ok(Resident {
        buffer: Arc::new(gpu.load(bytes)),
        words: bytes.len() / 4,
        gpu,
    })
}

impl Gpu {
    /// The layout of a `gpu.run`'s kernel's buffers, from its header
    /// (`run_lists`): each list, read only or written, then `info` and
    /// `stop`, then the `textures` it stores into.
    pub(crate) fn run_layout(
        &self,
        lists: &[(bool, usize)],
        textures: usize,
    ) -> wgpu::BindGroupLayout {
        let buffer = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let storage = |read_only| wgpu::BufferBindingType::Storage { read_only };
        let mut entries: Vec<wgpu::BindGroupLayoutEntry> = (lists.iter().enumerate())
            .map(|(k, (written, _))| buffer(k as u32, storage(!written)))
            .collect();
        let n = lists.len() as u32;
        entries.push(buffer(n, wgpu::BufferBindingType::Uniform));
        entries.push(buffer(n + 1, storage(false)));
        for k in 0..textures as u32 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: n + 2 + k,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: crate::store::WRITTEN,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
                count: None,
            });
        }
        self.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("kavach run"),
                entries: &entries,
            })
    }
}
