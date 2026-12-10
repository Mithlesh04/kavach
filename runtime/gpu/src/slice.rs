// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A slice of a list in GPU memory, made there (spec 15.4): one kernel
//! copies item `start + i * step` of the list into item `i` of the
//! slice, so nothing comes back to the CPU. A `map`, `filter`, `sum`,
//! `min` or `max` of the slice reads those items where they are instead,
//! with no copy first ([`in_place`]). The ends and the step are worked
//! out on the CPU first, as `kavach_runtime_core::slices` does.

use crate::{GpuError, Items, Kept, Resident, devices, map, out_width};
use std::sync::Arc;

/// The line of a `map`'s kernel saying which item result `i` comes from
/// (`ITEM_AT` of `compiler/backend/wgsl`).
pub const ITEM_AT: &str = "    let k = i;\n";

/// `map` with kernel `wgsl` of the slice of `items` from item `start`,
/// every `step`th, each item `width` words, read where the items are:
/// result `i` comes from item `start + i * step`, which the kernel reads
/// from the two words after `captures`. As `map` does otherwise. On a
/// device that doesn't hold the items, or with a kernel that doesn't say
/// which item it reads, the slice is made first.
#[allow(clippy::too_many_arguments)]
pub fn map_slice(
    wgsl: &str,
    items: &Resident,
    start: usize,
    step: i64,
    width: usize,
    captures: &[u32],
    out: &mut [u8],
    stay: bool,
) -> Result<Kept, GpuError> {
    let words = out.len() / 4;
    let n = words / out_width(wgsl);
    match devices::pick(wgsl, Some(items.device())) {
        Some(gpu) if items.is_on(gpu) && wgsl.contains(ITEM_AT) => {
            let wgsl = in_place(wgsl, captures.len()).unwrap_or_default();
            let mut info = captures.to_vec();
            info.extend(slice_words(start, step, n));
            let pipeline = gpu.pipeline(&wgsl, false);
            let results = gpu.run(
                &pipeline,
                &items.buffer,
                n,
                words,
                &info,
                (!stay).then_some(out),
                stay.then_some(&wgsl),
                None,
            )?;
            Ok(Kept {
                items: None,
                results: Some(Resident {
                    buffer: Arc::new(results),
                    words,
                    gpu,
                }),
            })
        }
        _ => {
            let made = slice(items, start, step, n, width)?;
            map(wgsl, Items::Resident(&made), captures, out, stay, false)
        }
    }
}

/// Kernel `wgsl`, of a `map`, `filter`, `sum`, `min` or `max` whose
/// lambda captured `captures` words, made to read a slice in place:
/// result `i` comes from item `info[c + 1] + i * info[c + 2]` of the
/// whole list, the two words [`slice_words`] gives, put right after the
/// captured ones. The words the kernel read after those (a `filter`'s)
/// move two along. `None` for a kernel that doesn't say which item it
/// reads.
pub fn in_place(wgsl: &str, captures: usize) -> Option<String> {
    let c = captures;
    let mut text = String::with_capacity(wgsl.len() + 64);
    let mut rest = wgsl.split_once(ITEM_AT).map(|(a, b)| {
        text.push_str(a);
        text.push_str(&format!(
            "    let k = info[{}u] + i * info[{}u];\n",
            c + 1,
            c + 2
        ));
        b
    })?;
    // The kernel before the item line reads no `info` past the captures.
    while let Some(at) = rest.find("info[") {
        let (before, after) = rest.split_at(at + 5);
        text.push_str(before);
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        match after[..digits].parse::<usize>() {
            Ok(j) if j > c && after[digits..].starts_with('u') => {
                text.push_str(&(j + 2).to_string())
            }
            _ => text.push_str(&after[..digits]),
        }
        rest = &after[digits..];
    }
    text.push_str(rest);
    Some(text)
}

/// The two words after the captured ones when a kernel reads a slice of
/// `n` items in place ([`in_place`]): its first item and its step. A
/// negative step wraps as a `u32`, as does `start + i * step` back into
/// the list; one item has no step.
pub fn slice_words(start: usize, step: i64, n: usize) -> [u32; 2] {
    [start as u32, if n > 1 { step as i32 as u32 } else { 0 }]
}

/// The kernel for items of `width` words. `info` holds the slice's
/// length, its first item and its step; a negative step wraps as a
/// `u32`, and `start + i * step` wraps back into the list.
fn kernel(width: usize) -> String {
    let mut text = String::from(
        "// work 1\n// loops end\n\
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;
@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 256u;
    if (i >= info[0]) { return; }
    let k = info[1] + i * info[2];
",
    );
    for j in 0..width {
        text.push_str(&format!(
            "    out[i * {width}u + {j}u] = items[k * {width}u + {j}u];\n"
        ));
    }
    text.push_str("}\n");
    text
}

/// The `n` items of `items` from `start`, every `step`th, each `width`
/// words, as a new list in the same GPU's memory. It doesn't wait for
/// the GPU: the copy can't stop.
pub fn slice(
    items: &Resident,
    start: usize,
    step: i64,
    n: usize,
    width: usize,
) -> Result<Resident, GpuError> {
    let gpu = items.gpu;
    let wgsl = kernel(width);
    let pipeline = gpu.pipeline(&wgsl, false);
    // With one item the step is never used; otherwise it is less than the
    // list's length, which fits a `u32`.
    let step = if n > 1 { step as i32 as u32 } else { 0 };
    let words = n * width;
    let captures = [start as u32, step];
    let buffer = gpu.run(
        &pipeline,
        &items.buffer,
        n,
        words,
        &captures,
        None,
        Some(&wgsl),
        None,
    )?;
    Ok(Resident {
        buffer: Arc::new(buffer),
        words,
        gpu,
    })
}

#[cfg(test)]
mod tests {
    use crate::{Items, available, map, read};

    /// Copies each item as it is, into the layout every kernel follows.
    const SAME: &str = "
@group(0) @binding(0) var<storage, read> items: array<u32>;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(0) @binding(2) var<storage, read> info: array<u32>;
@group(0) @binding(3) var<storage, read_write> stop: array<atomic<u32>, 5>;
@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = id.x + id.y * groups.x * 256u;
    if (i >= info[0]) { return; }
    out[i] = items[i];
}
";

    /// Slices of a list in GPU memory, forwards and backwards, of items
    /// of one word and of three, on a real GPU: skipped where there is
    /// none.
    #[test]
    fn a_slice_is_made_in_gpu_memory() {
        if !available() {
            eprintln!("no GPU: skipped");
            return;
        }
        let n = 3000u32;
        let items: Vec<u8> = (0..n).flat_map(u32::to_le_bytes).collect();
        let mut out = vec![0u8; items.len()];
        let kept = map(SAME, Items::Bytes(&items), &[], &mut out, true, false).unwrap();
        let list = kept.results.expect("one dispatch");
        let words = |r: &crate::Resident, count: usize| {
            let mut b = vec![0u8; count * 4];
            read(r, &mut b).unwrap();
            let w: Vec<u32> = b
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| u32::from_le_bytes(*c))
                .collect();
            w
        };
        // `xs[10:20:3]`: 10, 13, 16, 19.
        let s = super::slice(&list, 10, 3, 4, 1).unwrap();
        assert_eq!(words(&s, 4), [10, 13, 16, 19]);
        // `xs[::-1000]`: 2999, 1999, 999.
        let s = super::slice(&list, 2999, -1000, 3, 1).unwrap();
        assert_eq!(words(&s, 3), [2999, 1999, 999]);
        // Items of three words, 1000 of them: `ys[#2:]`, then `ys[::-1]`.
        let s = super::slice(&list, 998, 1, 2, 3).unwrap();
        assert_eq!(words(&s, 6), [2994, 2995, 2996, 2997, 2998, 2999]);
        let s = super::slice(&s, 1, -1, 2, 3).unwrap();
        assert_eq!(words(&s, 6), [2997, 2998, 2999, 2994, 2995, 2996]);
    }

    /// A `map` of a slice reads the list's items where they are: its
    /// first item, every `step`th, after the captured words, on a real
    /// GPU (skipped where there is none).
    #[test]
    fn a_map_of_a_slice_reads_it_in_place() {
        if !available() {
            eprintln!("no GPU: skipped");
            return;
        }
        let items: Vec<u8> = (0..3000u32).flat_map(u32::to_le_bytes).collect();
        let mut out = vec![0u8; items.len()];
        let kept = map(SAME, Items::Bytes(&items), &[], &mut out, true, false).unwrap();
        let list = kept.results.expect("one dispatch");
        // `items[k] + cap1`, as `compiler/backend/wgsl` writes a kernel.
        let add = SAME.replace(
            "    out[i] = items[i];\n",
            &format!("{}    out[i] = items[k] + info[1];\n", super::ITEM_AT),
        );
        let words = |b: &[u8]| -> Vec<u32> {
            let w = b.as_chunks::<4>().0.iter();
            w.map(|c| u32::from_le_bytes(*c)).collect()
        };
        // `xs[::-1000].map(x => x + 7)`: back on the CPU at once.
        let mut out = vec![0u8; 12];
        super::map_slice(&add, &list, 2999, -1000, 1, &[7], &mut out, false).unwrap();
        assert_eq!(words(&out), [3006, 2006, 1006]);
        // `xs[10:20:3].map(x => x + 1)`, left in GPU memory.
        let mut out = vec![0u8; 16];
        let kept = super::map_slice(&add, &list, 10, 3, 1, &[1], &mut out, true).unwrap();
        let mut back = vec![0u8; 16];
        read(&kept.results.unwrap(), &mut back).unwrap();
        assert_eq!(words(&back), [11, 14, 17, 20]);
    }

    /// The item line reads the slice's two words after the captured
    /// ones; a `filter`'s words after those move two along.
    #[test]
    fn a_kernel_is_made_to_read_in_place() {
        let filter = format!(
            "fn f(x: u32) -> u32 {{ return x + info[1u]; }}\n{}    if (info[2u] == 0u) {{ out[g] = info[2u + 1u + g]; }}\n    let y = info[12u];\n",
            super::ITEM_AT
        );
        let text = super::in_place(&filter, 1).unwrap();
        assert_eq!(
            text,
            "fn f(x: u32) -> u32 { return x + info[1u]; }\n    let k = info[2u] + i * info[3u];\n    if (info[4u] == 0u) { out[g] = info[4u + 1u + g]; }\n    let y = info[14u];\n"
        );
        assert_eq!(super::in_place("out[i] = items[i];", 0), None);
        assert_eq!(super::slice_words(7, -2, 3), [7, u32::MAX - 1]);
        assert_eq!(super::slice_words(7, -2, 1), [7, 0]);
    }

    #[test]
    fn the_kernel_copies_every_word_of_an_item() {
        let text = super::kernel(3);
        assert!(
            text.contains("out[i * 3u + 2u] = items[k * 3u + 2u];"),
            "{text}"
        );
        assert!(text.starts_with("// work 1\n// loops end\n"), "{text}");
    }
}
