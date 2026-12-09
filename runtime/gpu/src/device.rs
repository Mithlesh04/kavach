// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Opening one GPU device (spec 15.2, 15.6): its queue, the layout every
//! kernel's buffers follow, and a watch for its loss. Which device runs
//! the work is chosen in `devices.rs`; a lost one is opened again there
//! (spec 15.6).

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// A GPU device: its queue, the layout every kernel's buffers follow,
/// and the kernels compiled so far.
pub(crate) struct Gpu {
    /// Its number, as `system.gpus()` lists the devices (spec 15.6).
    pub(crate) index: usize,
    /// The instance and adapter the device came from: a window's surface
    /// is made from the same ones (spec 14.24).
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) layout: wgpu::BindGroupLayout,
    /// The same with the items writable: a `map` that writes its results
    /// over them.
    pub(crate) in_place: wgpu::BindGroupLayout,
    pub(crate) pipelines: Mutex<HashMap<String, Arc<wgpu::ComputePipeline>>>,
    /// The most items one dispatch's buffers hold.
    pub(crate) max_items: usize,
    /// The work sent to it and not finished: Kavach's own count, which
    /// sends new work to the least busy device.
    pub(crate) busy: AtomicUsize,
    /// Set when the device is lost or runs out of memory.
    pub(crate) lost: Arc<AtomicBool>,
    /// Set when it ran out of memory: it is skipped from then on, while a
    /// device only lost is opened again (spec 15.6).
    pub(crate) full: Arc<AtomicBool>,
    /// Its six texture samplers, blending and nearest for each kind of
    /// edges (`sampler.rs`).
    pub(crate) samplers: std::sync::OnceLock<Vec<wgpu::Sampler>>,
    /// Its sampler that compares with a canvas's depths (`sampler.rs`).
    pub(crate) comparing: std::sync::OnceLock<wgpu::Sampler>,
    /// Buffers for draws' words that no frame holds now (`upload::Words`).
    pub(crate) draws: Mutex<Vec<wgpu::Buffer>>,
}

/// Work sent to a device and not finished: the device's `busy` counts it
/// until this is let go.
pub(crate) struct Pending(&'static Gpu);

impl Pending {
    pub(crate) fn new(gpu: &'static Gpu) -> Pending {
        gpu.busy.fetch_add(1, Ordering::Relaxed);
        Pending(gpu)
    }

    /// The device the work runs on.
    pub(crate) fn gpu(&self) -> &'static Gpu {
        self.0
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.0.busy.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Gpu {
    /// Whether the device was lost or ran out of memory.
    pub(crate) fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Whether `other` is this device as it is open now: one opened again
    /// after a loss has the same number, and none of the old one's memory.
    pub(crate) fn is(&self, other: &Gpu) -> bool {
        std::ptr::eq(self, other)
    }
}

/// Runs `f` to the end. `wgpu`'s native futures finish when polled, so
/// no executor is needed.
pub(crate) fn block_on<F: Future>(f: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = std::pin::pin!(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

/// Opens `adapter` as device number `index`, or `None` with why not.
pub(crate) fn open(
    index: usize,
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
) -> Result<Gpu, String> {
    let limits = adapter.limits();
    let descriptor = wgpu::DeviceDescriptor {
        label: Some("kavach"),
        required_limits: limits.clone(),
        // Timestamps, when a trace is written (spec 14.12), the block
        // formats of compressed textures the GPU reads, textures of
        // 16-bit parts (spec 14.24), drawing into `Float11` canvases
        // (spec 14.24.1), lists of textures a fragment fn picks from
        // (spec 15.3), commands starting at any instance (spec 15.7),
        // and what `gpu.features()` lists (spec 15.8).
        required_features: crate::timers::features(&adapter)
            | (adapter.features()
                & (wgpu::Features::TEXTURE_COMPRESSION_BC
                    | wgpu::Features::TEXTURE_COMPRESSION_ASTC
                    | wgpu::Features::RG11B10UFLOAT_RENDERABLE
                    | wgpu::Features::TEXTURE_FORMAT_16BIT_NORM
                    | wgpu::Features::INDIRECT_FIRST_INSTANCE
                    | crate::features::OPTIONAL
                    | crate::features::texture_lists())),
        ..Default::default()
    };
    let (device, queue) =
        block_on(adapter.request_device(&descriptor)).map_err(|e| e.to_string())?;
    // A lost device is opened again, one out of memory skipped from then
    // on (spec 15.6); any other error is a mistake in Kavach, and stops
    // it, unless the device is lost: then its work is let go.
    let (lost, full) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let on_lost = lost.clone();
    device.set_device_lost_callback(move |_, _| on_lost.store(true, Ordering::Relaxed));
    let (on_error, on_full) = (lost.clone(), full.clone());
    device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| match e {
        wgpu::Error::OutOfMemory { .. } => {
            on_full.store(true, Ordering::Relaxed);
            on_error.store(true, Ordering::Relaxed);
        }
        _ if on_error.load(Ordering::Relaxed) => {}
        e => panic!("the GPU reported an error: {e}"),
    }));
    let storage = |binding, read_only| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let layout = |items_read_only| {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kavach map"),
            entries: &[
                storage(0, items_read_only),
                storage(1, false),
                storage(2, true),
                storage(3, false),
            ],
        })
    };
    let (layout, in_place) = (layout(true), layout(false));
    // For tests, `KAVACH_GPU_WORDS` holds one pass to fewer words, so
    // work too big for one pass is tested with small lists (spec 15.2).
    let cap = (std::env::var("KAVACH_GPU_WORDS").ok())
        .and_then(|w| w.trim().parse::<u64>().ok())
        .filter(|w| *w > 0)
        .unwrap_or(u64::MAX);
    let words = (limits.max_storage_buffer_binding_size)
        .min(limits.max_buffer_size)
        .div_euclid(4)
        .min(cap);
    Ok(Gpu {
        index,
        instance,
        adapter,
        device,
        queue,
        layout,
        in_place,
        pipelines: Mutex::new(HashMap::new()),
        max_items: words as usize,
        busy: AtomicUsize::new(0),
        lost,
        full,
        samplers: std::sync::OnceLock::new(),
        comparing: std::sync::OnceLock::new(),
        draws: Mutex::new(Vec::new()),
    })
}
