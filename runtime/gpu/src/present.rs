// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How a screen shows its frames (spec 14.24.2): the present mode a
//! program asks for, and the one it gets from what the GPU offers.

/// How a screen shows its frames (spec 14.24.2), numbered as `Present`'s
/// variants are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Present {
    Vsync,
    Mailbox,
    Immediate,
}

/// A screen's samples a pixel, present mode and latency (the most frames
/// waiting to be shown, 1 to 3), from the one number `gpu.screen_id`
/// takes: `samples + 8 * mode + 32 * latency`.
pub fn screen_options(options: i64) -> (u32, Present, u32) {
    let samples = u32::try_from(options.rem_euclid(8)).unwrap_or(1);
    let present = match options.div_euclid(8).rem_euclid(4) {
        1 => Present::Mailbox,
        2 => Present::Immediate,
        _ => Present::Vsync,
    };
    let latency = u32::try_from(options.div_euclid(32).clamp(1, 3)).unwrap_or(2);
    (samples, present, latency)
}

/// The name `Present` gives the mode `mode` (spec 14.24.2): `Fifo`, which
/// a screen gets when it asks for `Vsync` or falls back, is `Vsync`.
pub(crate) fn name(mode: wgpu::PresentMode) -> &'static str {
    match mode {
        wgpu::PresentMode::Mailbox => "Mailbox",
        wgpu::PresentMode::Immediate => "Immediate",
        _ => "Vsync",
    }
}

/// The mode a screen gets when it asks for `wanted` and the GPU offers
/// `offered`: the first offered of `wanted`'s fall backs (spec 14.24.2).
/// `Fifo`, which every GPU has, is last.
pub(crate) fn present_mode(wanted: Present, offered: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    use wgpu::PresentMode as M;
    let order: &[M] = match wanted {
        Present::Vsync => &[],
        Present::Mailbox => &[M::Mailbox],
        Present::Immediate => &[M::Immediate, M::Mailbox],
    };
    (order.iter().find(|m| offered.contains(m)).copied()).unwrap_or(M::Fifo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::PresentMode as M;

    #[test]
    fn one_number_holds_the_samples_and_the_present_mode() {
        let table = [
            (1 + 32 * 2, (1, Present::Vsync, 2)),
            (4 + 32, (4, Present::Vsync, 1)),
            (9 + 32 * 3, (1, Present::Mailbox, 3)),
            (20 + 32 * 2, (4, Present::Immediate, 2)),
            (3 + 32, (3, Present::Vsync, 1)),
            (8 * 3 + 1 + 32, (1, Present::Vsync, 1)),
            // A latency past 1 to 3 is held to it; the contract keeps it so.
            (1, (1, Present::Vsync, 1)),
            (1 + 32 * 9, (1, Present::Vsync, 3)),
        ];
        for (options, want) in table {
            assert_eq!(screen_options(options), want, "{options}");
        }
    }

    #[test]
    fn a_screen_names_the_mode_it_got_as_present_does() {
        let table = [
            (M::Fifo, "Vsync"),
            (M::FifoRelaxed, "Vsync"),
            (M::Mailbox, "Mailbox"),
            (M::Immediate, "Immediate"),
        ];
        for (mode, want) in table {
            assert_eq!(name(mode), want, "{mode:?}");
        }
    }

    #[test]
    fn a_present_mode_the_gpu_lacks_falls_back() {
        let all = [M::Fifo, M::FifoRelaxed, M::Mailbox, M::Immediate];
        let table: [(Present, &[M], M); 8] = [
            (Present::Vsync, &all, M::Fifo),
            (Present::Mailbox, &all, M::Mailbox),
            (Present::Immediate, &all, M::Immediate),
            (Present::Mailbox, &[M::Fifo], M::Fifo),
            (Present::Immediate, &[M::Fifo, M::Mailbox], M::Mailbox),
            (Present::Immediate, &[M::Fifo], M::Fifo),
            (Present::Mailbox, &[M::Fifo, M::Immediate], M::Fifo),
            (Present::Vsync, &[], M::Fifo),
        ];
        for (wanted, offered, want) in table {
            assert_eq!(
                present_mode(wanted, offered),
                want,
                "{wanted:?} {offered:?}"
            );
        }
    }
}
