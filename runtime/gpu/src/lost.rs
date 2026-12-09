// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A lost GPU (spec 14.24.6, 15.6): a driver reset, a GPU unplugged, or
//! the system moving the program to another GPU. What drew on it is
//! gone: its screens and canvases give `GpuError.Lost`, and a list whose
//! items were only in its memory can't be read. The device is opened
//! again (`devices.rs`), and the program makes what it drew with again.
//! For tests, `KAVACH_FAKE_GPU_LOSS` loses it on purpose.

use crate::Gpu;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// Why a screen or canvas gives `GpuError.Lost`.
pub const LOST: &str = "the GPU was lost (its driver was reset, it was unplugged, or the system moved the program to another GPU): make the screen or canvas again";

/// The panic of reading a list whose items were only on a lost GPU.
pub const LIST_LOST: &str = "the GPU holding this list's items was lost, and they were only there: make the list again from the data it was made from (spec 15.6)";

/// Why `items` couldn't be read back: `LIST_LOST` when their device was
/// lost.
pub fn stopped(items: &crate::Resident) -> &'static str {
    if items.is_lost() {
        LIST_LOST
    } else {
        "the GPU stopped working while it held a list's items"
    }
}

/// The panic of drawing with a texture made on a lost GPU.
pub const TEXTURE_LOST: &str = "a texture of this draw was made on a GPU that was lost: make it again after `GpuError.Lost` (spec 14.24.6)";

/// The `GpuError` variant of a screen's or canvas's error `why`: `Lost`
/// when the GPU was lost, else `Unavailable`.
pub fn variant(why: &str) -> &'static str {
    if why == LOST { "Lost" } else { "Unavailable" }
}

/// Asking for a frame of a place on `gpu`: with `KAVACH_FAKE_GPU_LOSS=n`,
/// the program's `n`th frame loses its GPU first, as a driver reset
/// does, so tests see a loss on any machine.
pub(crate) fn at_frame(gpu: &Gpu) {
    static AT: OnceLock<Option<u64>> = OnceLock::new();
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    let at = AT.get_or_init(|| {
        let text = std::env::var("KAVACH_FAKE_GPU_LOSS").ok()?;
        text.trim().parse().ok()
    });
    if let Some(at) = *at
        && FRAMES.fetch_add(1, Ordering::Relaxed) + 1 == at
    {
        lose(gpu);
    }
}

/// Loses `gpu` as a driver reset does: `wgpu` lets go of its memory and
/// refuses its work from now on.
fn lose(gpu: &Gpu) {
    gpu.device.destroy();
    gpu.lost.store(true, Ordering::Relaxed);
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("kavach: GPU {} was lost (KAVACH_FAKE_GPU_LOSS)", gpu.index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_loss_is_lost() {
        assert_eq!(variant(LOST), "Lost");
        assert_eq!(variant("the window is minimized"), "Unavailable");
        assert_eq!(variant(""), "Unavailable");
    }
}
