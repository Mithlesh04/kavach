// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The program's GPUs (spec 15.6): one table, listed once at the first
//! GPU work, so a device's number never changes while the program runs.
//! A device is opened when work first goes to it; one that can't be
//! opened, or runs out of memory, is skipped from then on, and one that
//! is lost is opened again. Which device gets the work is worked out by
//! the plain functions of `choice.rs`.

use crate::choice::{self, Seen};
use crate::device::{self, Gpu};
use crate::listing::{self, Kind, Listed, Real};
use crate::split::{self, Mode};
use kavach_runtime_core::GpuPlace;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// One device of the table.
pub(crate) struct Device {
    pub(crate) listed: Listed,
    /// How to open it: the machine's GPU it is, if there is one (a fake
    /// entry of `KAVACH_FAKE_GPUS` opens the real GPU of its name).
    source: OnceLock<Option<(wgpu::Instance, wgpu::Adapter)>>,
    opened: OnceLock<Option<&'static Gpu>>,
    /// The device as opened again after its last loss, if it was lost.
    again: Mutex<Option<&'static Gpu>>,
    /// Can't be opened, or out of memory: skipped.
    failed: AtomicBool,
    /// Why it was first skipped, for `no_gpu`.
    skipped: OnceLock<String>,
    /// Being opened in the background, for when its betters are busy.
    opening: AtomicBool,
    /// Its measured speed on parts of split maps, work per nanosecond
    /// (an `f64`'s bits; 0 before its first part).
    speed: AtomicU64,
}

static TABLE: OnceLock<Vec<Device>> = OnceLock::new();

/// Whether the table is listed yet.
pub(crate) fn listed_yet() -> bool {
    TABLE.get().is_some()
}

/// Every GPU the program could use, best first (spec 14.25, 15.6).
pub(crate) fn table() -> &'static [Device] {
    TABLE.get_or_init(|| {
        let _one = crate::first::one_at_a_time();
        let fake = std::env::var("KAVACH_FAKE_GPUS").ok();
        let listed: Vec<(Listed, Option<(wgpu::Instance, wgpu::Adapter)>)> = match fake {
            Some(text) => (listing::fake(&text).into_iter())
                .map(|l| (l, None))
                .collect(),
            None => (listing::real().into_iter())
                .map(|(l, i, a): Real| (l, Some((i, a))))
                .collect(),
        };
        let ranked = listing::ranked(listed, |(l, _)| l);
        // Drawing may have opened device 0 already (`first.rs`).
        let first = crate::first::opened(ranked.first().map(|(l, _)| l));
        (ranked.into_iter().enumerate())
            .map(|(i, (listed, source))| {
                // A fake finds its GPU only when it is opened.
                let found = OnceLock::new();
                if source.is_some() {
                    let _ = found.set(source);
                }
                let opened = OnceLock::new();
                if let Some(g) = first.filter(|_| i == 0) {
                    let _ = opened.set(Some(g));
                }
                Device {
                    listed,
                    source: found,
                    opened,
                    again: Mutex::new(None),
                    failed: AtomicBool::new(false),
                    skipped: OnceLock::new(),
                    opening: AtomicBool::new(false),
                    speed: AtomicU64::new(0),
                }
            })
            .collect()
    })
}

/// The machine's GPU named `name`, for a fake entry.
fn real_named(name: &str) -> Option<(wgpu::Instance, wgpu::Adapter)> {
    static REAL: OnceLock<Vec<Real>> = OnceLock::new();
    let real = REAL.get_or_init(listing::real);
    (real.iter())
        .find(|(l, ..)| l.name == name)
        .map(|(_, i, a)| (i.clone(), a.clone()))
}

/// What `choice.rs` sees of each device now.
fn seen() -> Vec<Seen> {
    (table().iter())
        .map(|d| {
            let open = now(d);
            // A device only lost is opened again when work goes to it.
            let full = open.is_some_and(|g| g.full.load(Ordering::Relaxed));
            Seen {
                vendor: listing::vendor(d.listed.vendor),
                software: d.listed.kind == Kind::Software,
                integrated: d.listed.kind == Kind::Integrated,
                failed: d.failed.load(Ordering::Relaxed) || full,
                open: open.is_some(),
                busy: open.map_or(0, |g| g.busy.load(Ordering::Relaxed)),
            }
        })
        .collect()
}

/// Device `d` as it is open now: as opened again after its last loss,
/// or as first opened.
fn now(d: &'static Device) -> Option<&'static Gpu> {
    let again = *d.again.lock().unwrap_or_else(|e| e.into_inner());
    again.or_else(|| d.opened.get().copied().flatten())
}

/// Device `i`, opened now if it isn't yet, or again if it was lost (spec
/// 15.6); `None` when it can't be.
pub(crate) fn device(i: usize) -> Option<&'static Gpu> {
    let d = table().get(i)?;
    if d.failed.load(Ordering::Relaxed) {
        return None;
    }
    let gpu = *d.opened.get_or_init(|| {
        let source = d.source.get_or_init(|| real_named(&d.listed.name)).clone();
        let opened = match source {
            Some((instance, adapter)) => device::open(i, instance, adapter),
            None => Err("this machine has no GPU of that name".into()),
        };
        note(i, opened.as_ref().err().map(String::as_str));
        opened.ok().map(|g| &*Box::leak(Box::new(g)))
    });
    let open = gpu.and(now(d));
    match open {
        Some(g) if !g.is_lost() => Some(g),
        Some(g) if !g.full.load(Ordering::Relaxed) => open_again(i, g).or_else(|| {
            if !d.failed.swap(true, Ordering::Relaxed) {
                note(i, Some("it was lost, and couldn't be opened again"));
            }
            None
        }),
        _ => {
            if !d.failed.swap(true, Ordering::Relaxed) && gpu.is_some() {
                note(i, Some("it ran out of memory"));
            }
            None
        }
    }
}

/// Device `i`, lost as `lost`, opened again, as after a driver reset:
/// a new device on the same GPU, with none of the old one's memory. The
/// old one stays for what still holds it, lost.
fn open_again(i: usize, lost: &'static Gpu) -> Option<&'static Gpu> {
    let d = &table()[i];
    let mut again = d.again.lock().unwrap_or_else(|e| e.into_inner());
    // Another thread may have opened it again meanwhile.
    if let Some(g) = *again
        && !g.is(lost)
        && !g.is_lost()
    {
        return Some(g);
    }
    let (instance, adapter) = d.source.get()?.clone()?;
    let g: &'static Gpu = Box::leak(Box::new(device::open(i, instance, adapter).ok()?));
    crate::spare::clear(lost);
    *again = Some(g);
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!(
            "kavach: GPU {i} ({}) was lost, and opened again",
            d.listed.name
        );
    }
    Some(g)
}

/// With `KAVACH_PAR_LOG`, notes each piece of work sent to device `i`, of
/// `n` items, so a test can tell the GPU's work from the CPU's (spec 15.5).
pub(crate) fn note_work(i: usize, n: u64) {
    static ON: OnceLock<bool> = OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("KAVACH_PAR_LOG").is_some()) {
        let items = if n == 1 { "item" } else { "items" };
        eprintln!("kavach: GPU {i} runs {n} {items}");
    }
}

/// Keeps why device `i` was skipped, for `no_gpu`, and with
/// `KAVACH_PAR_LOG` notes it opened, or skipped and why.
fn note(i: usize, why_not: Option<&str>) {
    if let Some(why) = why_not {
        let _ = table()[i].skipped.set(why.to_string());
    }
    if std::env::var_os("KAVACH_PAR_LOG").is_none() {
        return;
    }
    let l = &table()[i].listed;
    match why_not {
        None => eprintln!("kavach: GPU {i} ({}, {}) opened", l.name, l.backend),
        Some(why) => eprintln!("kavach: GPU {i} ({}) skipped: {why}", l.name),
    }
}

/// The device `KAVACH_GPU` or `[run] gpu` names, if one: what the
/// system's choice gives way to. Read once; one that isn't there was
/// reported at the start (`start`). `on` and `check` name the software
/// GPU on a machine with no other (spec 15.2).
fn setting() -> Option<usize> {
    static SETTING: OnceLock<Option<usize>> = OnceLock::new();
    *SETTING.get_or_init(|| {
        let env = std::env::var("KAVACH_GPU").ok();
        match choice::setting_text(env.as_deref(), kavach_runtime_core::file_gpu()) {
            Some(text) => choice::number_of(&text.1, &seen()).ok().flatten(),
            None => choice::software_when_asked(env.as_deref(), &seen()),
        }
    })
}

/// The device the code's choice, or else the setting, asks for:
/// `gpu.on`, `on gpu(n)` or `on:` around the work, then the kernel's
/// `gpu(n) fn` (its `// gpu n` line), then `KAVACH_GPU` or `[run] gpu`.
fn asked(kernel: &str) -> Option<usize> {
    match kavach_runtime_core::gpu_place() {
        GpuPlace::Device(n) => Some(n),
        _ => choice::kernel_device(kernel).or_else(setting),
    }
}

/// The first of `order` that opens.
fn first_open(order: Vec<usize>) -> Option<&'static Gpu> {
    order.into_iter().find_map(device)
}

/// The device for GPU work of `kernel` now (spec 15.6), or `None` for the
/// CPU. `holder` is the device the items are already on, if any. With
/// `KAVACH_GPU=on` or `check`, the CPU's first such work says so on
/// standard error (spec 15.2).
pub(crate) fn pick(kernel: &str, holder: Option<usize>) -> Option<&'static Gpu> {
    let picked = pick_now(kernel, holder);
    static NOTED: AtomicBool = AtomicBool::new(false);
    let mode = kavach_runtime_core::gpu_mode();
    if picked.is_none()
        && matches!(mode.as_str(), "on" | "check")
        && !NOTED.swap(true, Ordering::Relaxed)
    {
        eprintln!(
            "kavach: KAVACH_GPU={mode}, and no GPU could take the GPU work: it runs on the CPU"
        );
    }
    picked
}

fn pick_now(kernel: &str, holder: Option<usize>) -> Option<&'static Gpu> {
    let seen = seen();
    if let Some(n) = asked(kernel) {
        return first_open(choice::from(n, &seen));
    }
    if let Some(h) = holder.filter(|h| !seen[*h].failed)
        && let Some(g) = device(h)
    {
        return Some(g);
    }
    let (best, later) = choice::least_busy(&seen);
    if let Some(i) = later {
        open_later(i);
    }
    first_open(best)
}

/// Opens device `i` on a thread of its own, once: work goes to it when
/// it is ready, and doesn't wait for it. The program's end does
/// (`driver_threads.rs` in `runtime/core`).
fn open_later(i: usize) {
    if !table()[i].opening.swap(true, Ordering::Relaxed) {
        crate::in_background(move || {
            device(i);
        });
    }
}

/// How a `map` of kernel `kernel` over `n` items in main memory, of
/// `words` 32-bit words of item and result each, splits across the GPUs
/// (spec 15.6): each device's number and its run of items, in order.
/// `None` when it doesn't split: a device is chosen, fewer than two
/// devices are open, or its size doesn't pay. A device not open yet
/// opens in the background for later work, or now with
/// `KAVACH_GPU_SPLIT=on`.
pub(crate) fn split(kernel: &str, n: usize, words: usize) -> Option<Vec<(usize, Range<usize>)>> {
    static MODE: OnceLock<Mode> = OnceLock::new();
    let mode = *MODE.get_or_init(|| Mode::of(std::env::var("KAVACH_GPU_SPLIT").ok().as_deref()));
    let work = split::work_per_item(kernel);
    if !split::pays(mode, n, work, words) || asked(kernel).is_some() {
        return None;
    }
    let seen = seen();
    let mut taking = Vec::new();
    for i in choice::usable(&seen) {
        match (seen[i].open, mode) {
            (true, _) => taking.push(i),
            (false, Mode::Always) => {
                if device(i).is_some() {
                    taking.push(i);
                }
            }
            (false, _) => open_later(i),
        }
    }
    let each: Vec<(f64, f64)> = (taking.iter())
        .map(|&i| {
            let d = &table()[i];
            let measured = f64::from_bits(d.speed.load(Ordering::Relaxed));
            (measured, split::guess(d.listed.kind))
        })
        .collect();
    let speeds = split::speeds(&each);
    let parts = split::parts(n, &speeds)?;
    // Once every device has a measured speed, a split must beat the
    // fastest alone.
    let measured = each.iter().all(|(m, _)| *m > 0.0);
    if mode == Mode::Auto && measured && !split::beats_one(n, work, &speeds, &parts) {
        return None;
    }
    let parts: Vec<(usize, Range<usize>)> = (taking.into_iter().zip(parts))
        .filter_map(|(i, run)| run.map(|r| (i, r)))
        .collect();
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        let each: Vec<String> = (parts.iter())
            .map(|(i, r)| format!("{i} ({})", r.len()))
            .collect();
        eprintln!(
            "kavach: a map of {n} items split across GPUs: {}",
            each.join(", ")
        );
    }
    Some(parts)
}

/// Device `i` did `work` units in `ns` nanoseconds of a split map.
pub(crate) fn measured(i: usize, work: u64, ns: u128) {
    if ns == 0 {
        return;
    }
    let speed = &table()[i].speed;
    let last = f64::from_bits(speed.load(Ordering::Relaxed));
    let now = split::averaged(last, work as f64 / ns as f64);
    speed.store(now.to_bits(), Ordering::Relaxed);
}

/// The program's GPU, for compiling kernels ahead: the device
/// `KAVACH_GPU` or `[run] gpu` names, or else the best that isn't
/// software.
pub(crate) fn compute_gpu() -> Option<&'static Gpu> {
    let seen = seen();
    match setting() {
        Some(n) => first_open(choice::from(n, &seen)),
        None => first_open(choice::least_busy(&seen).0),
    }
}

/// The program's GPU for drawing (spec 14.24.3): device 0 opened before
/// the whole table is listed when it can be (`first.rs`), else as
/// `compute_gpu`, or else a software GPU, which drawing needs more than
/// the CPU does.
pub(crate) fn gpu() -> Option<&'static Gpu> {
    let head_start = crate::first::device();
    head_start.or_else(compute_gpu).or_else(|| {
        let seen = seen();
        let software = (0..seen.len()).filter(|&i| seen[i].software && !seen[i].failed);
        let g = first_open(software.collect())?;
        static NOTED: AtomicBool = AtomicBool::new(false);
        if std::env::var_os("KAVACH_PAR_LOG").is_some() && !NOTED.swap(true, Ordering::Relaxed) {
            let name = &table()[g.index].listed.name;
            eprintln!(
                "kavach: drawing on GPU {} ({name}), a software GPU: no other GPU opened",
                g.index
            );
        }
        Some(g)
    })
}

/// Why the program has no GPU to draw with (spec 14.24.3), telling a
/// machine with none from one whose GPUs are busy or failing now.
pub(crate) fn no_gpu() -> String {
    let each: Vec<(String, Option<String>)> = (table().iter())
        .map(|d| (d.listed.name.clone(), d.skipped.get().cloned()))
        .collect();
    why_none(listing::timed_out(), &each)
}

/// `no_gpu`'s text: `devices` are the listed GPUs, each with why it was
/// skipped, if known.
pub(crate) fn why_none(timed_out: bool, devices: &[(String, Option<String>)]) -> String {
    if devices.is_empty() {
        return match timed_out {
            true => "no GPU answered within 10 s: its driver may be busy or hung".into(),
            false => "this machine has no GPU, not even a software one".into(),
        };
    }
    let each: Vec<String> = (devices.iter())
        .map(|(name, why)| {
            format!(
                "{name}: {}",
                why.as_deref().unwrap_or("it couldn't be opened")
            )
        })
        .collect();
    format!("no GPU could be opened now ({})", each.join("; "))
}

/// Whether this machine has a GPU `map` can use.
pub fn available() -> bool {
    compute_gpu().is_some()
}

/// Whether the program's GPU is open and ready now, without waiting.
pub fn ready() -> bool {
    let Some(table) = TABLE.get() else {
        return false;
    };
    let main = setting().or_else(|| choice::from_best(&seen()));
    main.and_then(|i| table.get(i))
        .is_some_and(|d| matches!(d.opened.get(), Some(Some(_))))
}

/// At the program's start (spec 15.6): whether every device it asks for
/// is there, `highest` the highest number written in the code (`where`
/// saying where), and `file` the text of `[run] gpu`. `Err` says why
/// not, naming the devices the machine has.
pub fn start(highest: Option<usize>, place: &str, file: Option<&str>) -> Result<(), String> {
    if let Some(text) = file {
        kavach_runtime_core::set_file_gpu(text);
    }
    let names: Vec<String> = (table().iter())
        .map(|d| {
            let [name, vendor, kind, _] = d.listed.info();
            format!("{name} ({vendor}, {})", kind.to_lowercase())
        })
        .collect();
    let env = std::env::var("KAVACH_GPU").ok();
    choice::check_start(highest, place, env.as_deref(), file, &seen(), &names)
}

/// The panic of choosing device `n` while running, when the machine has
/// no such device (spec 15.6).
pub fn missing(n: i64) -> Option<String> {
    let k = table().len();
    let gone = usize::try_from(n).map_or(true, |n| n >= k);
    gone.then(|| format!("there is no GPU {n}: this machine has {k}, numbered from 0 (spec 15.6)"))
}

/// At the start of a program with GPU work: `KAVACH_GPU` naming a device
/// that isn't there, or that can't be read, is `Err` with why. The list
/// is read only when it names a device.
pub fn check_launch() -> Result<(), String> {
    match std::env::var("KAVACH_GPU") {
        Ok(text) if choice::setting_text(Some(&text), None).is_some() => start(None, "", None),
        Ok(text) if kavach_runtime_core::gpu_setting::read(&text).is_none() => {
            start(None, "", None)
        }
        _ => Ok(()),
    }
}
