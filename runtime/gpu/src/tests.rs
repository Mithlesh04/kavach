// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The GPU runtime on a real GPU: skipped where there is none. How a
//! read waits for its mapping needs no GPU.

use super::*;

/// The buffer layout every kernel follows, doubling each item, and
/// stopping (code 7) at item 5 when asked to.
const DOUBLE: &str = "
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
let i = id.x + id.y * groups.x * 256u;
if (i >= info[0]) { return; }
if (info[1] == 1u && i == 5u && atomicExchange(&stop[0], 1u) == 0u) {
    atomicStore(&stop[1], 7u);
    atomicStore(&stop[2], i);
}
out[i] = items[i] * 2u;
}
";

/// Twice each number of a range, from its start in `info[1]`.
const TWICE_FROM: &str = "
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
let i = id.x + id.y * groups.x * 256u;
if (i >= info[0]) { return; }
out[i] = (info[1] + i) * 2u;
}
";

#[test]
fn a_range_maps_with_no_items_sent() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    let mut out = vec![0u8; 4 * 100_000];
    let kept = map_range(TWICE_FROM, 7, &[], &mut out, false).unwrap();
    let word = |b: &[u8], i: usize| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    assert!((0..100_000).all(|i| word(&out, i) == 2 * (i as u32 + 7)));
    assert!(kept.items.is_none());
}

/// A kernel's bindings and first lines, as `compiler/backend/wgsl`
/// writes them, up to which item result `i` comes from.
const HEAD: &str = "
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;
@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 256u;
    if (i >= info[0]) { return; }
";

/// Results two words wide of a list in GPU memory, in passes of 300
/// items (spec 15.2): each pass reads its own items where they are, on
/// a real GPU (skipped where there is none).
#[test]
fn wide_results_of_a_list_in_gpu_memory_come_in_passes() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    let n = 1000usize;
    let items: Vec<u8> = (0..n as u32).flat_map(u32::to_le_bytes).collect();
    let mut out = vec![0u8; items.len()];
    let same = format!("{HEAD}    out[i] = items[i];\n}}\n");
    let kept = map(&same, Items::Bytes(&items), &[], &mut out, true, false).unwrap();
    let list = kept.results.expect("one dispatch");
    // `xs.map(x => (x, x + 7))`, as the compiler writes it.
    let pair = format!(
        "// out 2\n{HEAD}{}    out[i * 2u] = items[k];\n    out[i * 2u + 1u] = items[k] + info[1];\n}}\n",
        slice::ITEM_AT
    );
    let mut out = vec![0u8; 8 * n];
    // On the GPU that holds the list: with more than one, the next piece
    // of work may go to another.
    map::resident_passes(list.gpu, &pair, &list, &[7], &mut out, 300).unwrap();
    let word = |j: usize| u32::from_le_bytes(out[4 * j..4 * j + 4].try_into().unwrap());
    let wrong = (0..n).find(|&i| word(2 * i) != i as u32 || word(2 * i + 1) != i as u32 + 7);
    assert_eq!(wrong, None);
}

#[test]
fn a_kernel_runs_and_stops_like_the_cpu() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    let items: Vec<u8> = (0..100_000u32).flat_map(u32::to_le_bytes).collect();
    let mut doubled = vec![0u8; items.len()];
    let kept = map(
        DOUBLE,
        Items::Bytes(&items),
        &[0],
        &mut doubled,
        false,
        false,
    )
    .unwrap();
    let word = |b: &[u8], i: usize| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    assert!((0..100_000).all(|i| word(&doubled, i) == 2 * i as u32));
    // The results, left on the GPU, doubled again without copying.
    let mut quadrupled = vec![0u8; items.len()];
    let results = kept.results.expect("one dispatch");
    map(
        DOUBLE,
        Items::Resident(&results),
        &[0],
        &mut quadrupled,
        false,
        false,
    )
    .unwrap();
    assert!((0..100_000).all(|i| word(&quadrupled, i) == 4 * i as u32));
    // Results that stay: nothing comes back until `read`.
    let mut later = vec![0u8; items.len()];
    let kept = map(
        DOUBLE,
        Items::Resident(&results),
        &[0],
        &mut later,
        true,
        false,
    )
    .unwrap();
    assert!(later.iter().all(|b| *b == 0));
    read(&kept.results.expect("one dispatch"), &mut later).unwrap();
    assert!((0..100_000).all(|i| word(&later, i) == 4 * i as u32));
    // Its buffer, let go of after the read, is the next one's: written
    // over in full.
    let kept = map(DOUBLE, Items::Bytes(&items), &[0], &mut later, true, false).unwrap();
    read(&kept.results.expect("one dispatch"), &mut later).unwrap();
    assert!((0..100_000).all(|i| word(&later, i) == 2 * i as u32));
    // Written over its own items, when nothing else holds them.
    let kept = map(
        DOUBLE,
        Items::Resident(&results),
        &[0],
        &mut later,
        true,
        true,
    )
    .unwrap();
    let over = kept.results.expect("one dispatch");
    assert!(Arc::ptr_eq(&over.buffer, &results.buffer));
    read(&over, &mut later).unwrap();
    assert!((0..100_000).all(|i| word(&later, i) == 4 * i as u32));
    let stopped = map(
        DOUBLE,
        Items::Bytes(&items),
        &[1],
        &mut doubled,
        false,
        false,
    )
    .map(|_| ());
    assert_eq!(
        stopped,
        Err(GpuError::Stopped {
            code: 7,
            a: 5,
            b: 0,
            line: 0
        })
    );
    // One that stays doesn't wait: its stop is read at `finish`
    // (decision 0061).
    let late = map(
        DOUBLE,
        Items::Bytes(&items),
        &[1],
        &mut doubled,
        true,
        false,
    );
    assert!(late.is_ok());
    assert_eq!(finish(), Some((7, 5, 0, 0, DOUBLE.to_string())));
    assert_eq!(finish(), None);
}

#[test]
fn big_items_go_through_upload_buffers_used_in_turn() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    // 4 MB each, so they go through `upload.rs`; the third and fourth
    // reuse the first two buffers, while the maps before them don't wait.
    let n = 1 << 20;
    let word = |b: &[u8], i: usize| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    let kept: Vec<_> = (0..4u32)
        .map(|round| {
            let items: Vec<u8> = (0..n as u32)
                .flat_map(|i| (i ^ round).to_le_bytes())
                .collect();
            let mut out = vec![0u8; items.len()];
            let kept = map(DOUBLE, Items::Bytes(&items), &[0], &mut out, true, false).unwrap();
            kept.results.expect("one dispatch")
        })
        .collect();
    for (round, results) in kept.iter().enumerate() {
        let mut out = vec![0u8; 4 * n];
        read(results, &mut out).unwrap();
        let wrong = (0..n).find(|&i| word(&out, i) != 2 * (i as u32 ^ round as u32));
        assert_eq!(wrong, None, "round {round}");
    }
}

/// A read waits for its mapping's callback, which another thread's poll
/// may make late (`mapped`): only a failed mapping, a lost device or a
/// callback that never comes is `Unavailable`. Needs no GPU; a fake
/// clock moves on a second each poll.
#[test]
fn a_read_waits_for_a_late_callback_but_not_for_a_lost_device() {
    use GpuError::Unavailable;
    use std::time::Duration;
    let (limit, never) = (NO_CALLBACK.as_secs(), u64::MAX);
    // After which poll the callback says what (0: before the wait; `None`:
    // wgpu dropped it); the poll that finds the device lost; the result;
    // the polls made.
    let cases = [
        ("in time", Some((0, true)), None, Ok(()), 0),
        ("late", Some((3, true)), None, Ok(()), 3),
        (
            "just in time",
            Some((limit - 1, true)),
            None,
            Ok(()),
            limit - 1,
        ),
        ("failed", Some((0, false)), None, Err(Unavailable), 0),
        ("failed late", Some((2, false)), None, Err(Unavailable), 2),
        (
            "lost while waiting",
            Some((never, true)),
            Some(2),
            Err(Unavailable),
            2,
        ),
        ("dropped", None, None, Err(Unavailable), 0),
        (
            "never called back",
            Some((never, true)),
            None,
            Err(Unavailable),
            limit,
        ),
    ];
    for (name, callback, lost, want, want_polls) in cases {
        let (tell, told) = std::sync::mpsc::channel();
        let mut tell = callback.map(|_| tell);
        if let Some((0, ok)) = callback {
            tell.take().unwrap().send(ok).unwrap();
        }
        let polls = std::cell::Cell::new(0);
        let waited = || Duration::from_secs(polls.get());
        let got = mapped(&told, Duration::ZERO, waited, || {
            polls.set(polls.get() + 1);
            if lost == Some(polls.get()) {
                return Err(Unavailable);
            }
            if let Some((at, ok)) = callback
                && at == polls.get()
            {
                tell.take().unwrap().send(ok).unwrap();
            }
            Ok(())
        });
        assert_eq!((got, polls.get()), (want, want_polls), "{name}");
    }
}

/// What starting the GPUs costs (spec 15.6): listing every interface's
/// GPUs at once, as the program's first GPU work does (`listing::real`),
/// then each interface's again, one after another, then opening the
/// best. The first listing is the one a program pays for; the others
/// find the drivers loaded. Timings only, run by hand:
/// `cargo test -p kavach-runtime-gpu --release start_up -- --ignored --nocapture`.
#[test]
#[ignore]
fn start_up_cost() {
    let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
    let t = std::time::Instant::now();
    let n = listing::real().len();
    eprintln!(
        "every interface at once: {n} GPUs listed in {:.1} ms",
        ms(t)
    );
    let all = std::time::Instant::now();
    let mut found = Vec::new();
    for (name, backends) in [
        ("vulkan", wgpu::Backends::VULKAN),
        ("metal", wgpu::Backends::METAL),
        ("dx12", wgpu::Backends::DX12),
        ("gl", wgpu::Backends::GL),
    ] {
        let t = std::time::Instant::now();
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = backends;
        let instance = wgpu::Instance::new(desc);
        let adapters = device::block_on(instance.enumerate_adapters(backends));
        eprintln!("{name}: {} GPUs listed in {:.1} ms", adapters.len(), ms(t));
        found.extend(adapters.into_iter().map(|a| (instance.clone(), a)));
    }
    eprintln!(
        "every interface again, one after another: {:.1} ms",
        ms(all)
    );
    let best = (found.into_iter()).min_by_key(|(_, a)| listing::Kind::of(a.get_info().device_type));
    let Some((instance, adapter)) = best else {
        eprintln!("no GPU: nothing to open");
        return;
    };
    let name = adapter.get_info().name;
    let t = std::time::Instant::now();
    let opened = device::open(0, instance, adapter);
    eprintln!("opening {name}: {:.1} ms ({})", ms(t), opened.is_ok());
}

/// A `gpu.run`'s kernel: `xs[i] += ys[i] * k`, its lists bound as its
/// header says, `stop` bound though it never stops.
const ADD: &str = "// work 2
// kernel w1 r1
@group(0) @binding(0) var<storage, read_write> b0: array<u32>;
@group(0) @binding(1) var<storage, read> b1: array<u32>;
@group(0) @binding(2) var<uniform> info: array<vec4<u32>, 1>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 256u;
    if (i >= info[0].x) { return; }
    b0[i] = b0[i] + b1[i] * info[0].w;
}
";

#[test]
fn a_run_sets_its_list_where_it_is() {
    assert_eq!(run_lists(ADD), Some(vec![(true, 1), (false, 1)]));
    assert_eq!(run_lists("// work 1\n"), None);
    assert_eq!(wgsl_errors(ADD), None);
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    let words = |n: u32, f: fn(u32) -> u32| -> Vec<u8> {
        (0..n).flat_map(|i| f(i).to_le_bytes()).collect()
    };
    let (xs, ys) = (words(1000, |i| i), words(1000, |_| 1));
    let lists = run(
        ADD,
        1000,
        &[Items::Bytes(&xs), Items::Bytes(&ys)],
        &[3],
        false,
    )
    .unwrap();
    // Again on the lists where they are now: `xs` is set in its buffer.
    let again = [Items::Resident(&lists[0]), Items::Resident(&lists[1])];
    let after = run(ADD, 1000, &again, &[2], true).unwrap();
    assert!(Arc::ptr_eq(&after[0].buffer, &lists[0].buffer));
    assert_eq!(finish(), None);
    let mut back = vec![0u8; xs.len()];
    read(&after[0], &mut back).unwrap();
    assert_eq!(back, words(1000, |i| i + 5));
}

/// Why there is no GPU (spec 14.24.3): a machine with none is told apart
/// from one whose driver didn't answer in time, or whose GPUs failed.
#[test]
fn no_gpu_says_why() {
    use crate::devices::why_none;
    let rtx = |why: Option<&str>| vec![("RTX 4070".to_string(), why.map(String::from))];
    let cases = [
        (
            false,
            vec![],
            "this machine has no GPU, not even a software one",
        ),
        (
            true,
            vec![],
            "no GPU answered within 10 s: its driver may be busy or hung",
        ),
        (
            false,
            rtx(Some("it ran out of memory")),
            "no GPU could be opened now (RTX 4070: it ran out of memory)",
        ),
        (
            false,
            rtx(None),
            "no GPU could be opened now (RTX 4070: it couldn't be opened)",
        ),
    ];
    for (timed_out, devices, want) in cases {
        assert_eq!(why_none(timed_out, &devices), want);
    }
}
