// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A reduction per key on the GPU (spec 15.5, decisions 0240 and 0241):
//! the kernel from `compiler/backend/wgsl/src/grouped.rs`, run once over
//! the items into a table of zeros, which comes back whole for the CPU
//! to read.

use crate::{Gpu, GpuError, Items};

/// The most slots after slot 0: past it, the CPU does the call.
const MOST_SLOTS: usize = 1 << 14;

/// How many slots follow slot 0 for `n` items: a power of two, twice
/// the items or more, so a probe ends soon, up to `MOST_SLOTS`.
pub fn slots_for(n: usize) -> usize {
    n.saturating_mul(2)
        .next_power_of_two()
        .clamp(16, MOST_SLOTS)
}

/// The words of each slot of kernel `wgsl`, from its second line,
/// `// slots <words>`.
pub fn slot_words(wgsl: &str) -> Option<usize> {
    (wgsl.lines().take_while(|l| l.starts_with("//")))
        .find_map(|l| l.strip_prefix("// slots "))
        .and_then(|w| w.trim().parse().ok())
}

/// Whether kernel `wgsl` keeps `Float32` keys, with the place of the
/// first `-0.0` last in each slot: its line `// float keys`.
pub fn float_keys(wgsl: &str) -> bool {
    (wgsl.lines().take_while(|l| l.starts_with("//"))).any(|l| l == "// float keys")
}

/// Runs kernel `wgsl` over `items` (`n` items of `width` words), with
/// `captures` for its lambdas: the table's words, slot 0 first, then
/// `slots_for(n)` more.
pub fn sums_per_key(
    wgsl: &str,
    items: Items,
    (n, width): (usize, usize),
    captures: &[u32],
) -> Result<Vec<u32>, GpuError> {
    crate::map::on_device(wgsl, items, |gpu, items| {
        sums_on(gpu, wgsl, items, (n, width), captures)
    })
}

/// `sums_per_key` on device `gpu`.
fn sums_on(
    gpu: &'static Gpu,
    wgsl: &str,
    items: Items,
    (n, width): (usize, usize),
    captures: &[u32],
) -> Result<Vec<u32>, GpuError> {
    let stride = slot_words(wgsl).ok_or(GpuError::Unavailable)?;
    let slots = slots_for(n);
    let words = (1 + slots) * stride;
    if n == 0 || n * width > gpu.max_items || words > gpu.max_items {
        return Err(GpuError::Unavailable);
    }
    let loaded;
    let input = match items {
        Items::Resident(r) => &*r.buffer,
        Items::Bytes(b) => {
            loaded = gpu.load(b);
            &loaded
        }
    };
    // The table starts as zeros: every slot empty. The kernel writes it
    // in place of its results, so its pipeline binds it so.
    let table = gpu.load(&vec![0u8; words * 4]);
    let pipeline = gpu.pipeline(wgsl, true);
    let mut info = captures.to_vec();
    info.push(slots as u32);
    let mut out = vec![0u8; words * 4];
    gpu.run(
        &pipeline,
        input,
        n,
        words,
        &info,
        Some(&mut out),
        None,
        Some(&table),
    )?;
    Ok(out
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{float_keys, slot_words, slots_for};

    #[test]
    fn tables_are_powers_of_two_with_room() {
        assert_eq!(slots_for(1), 16);
        assert_eq!(slots_for(100), 256);
        assert_eq!(slots_for(10_000_000), 1 << 14);
        assert_eq!(slot_words("// work 3\n// slots 75\nfn main() {}"), Some(75));
        assert_eq!(slot_words("// work 3\nfn main() {}"), None);
        assert!(float_keys(
            "// work 3\n// slots 3\n// float keys\nfn main() {}"
        ));
        assert!(!float_keys("// work 3\n// slots 2\nfn main() {}"));
    }
}
