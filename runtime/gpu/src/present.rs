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

/// A screen's samples a pixel, present mode, latency (the most frames
/// waiting to be shown, 1 to 3) and whether it asks for HDR, from the
/// one number `gpu.screen_id` takes:
/// `samples + 8 * mode + 32 * latency + 128 * hdr`.
pub fn screen_options(options: i64) -> (u32, Present, u32, bool) {
    let samples = u32::try_from(options.rem_euclid(8)).unwrap_or(1);
    let present = match options.div_euclid(8).rem_euclid(4) {
        1 => Present::Mailbox,
        2 => Present::Immediate,
        _ => Present::Vsync,
    };
    let latency = u32::try_from(options.div_euclid(32).rem_euclid(4).max(1)).unwrap_or(2);
    let hdr = options.div_euclid(128).rem_euclid(2) == 1;
    (samples, present, latency, hdr)
}

/// A screen's colour format and colour space (spec 14.24.2): scRGB, 16-bit
/// floats, when it asks for `hdr`, the system says its monitor shows HDR
/// now (`hdr_now`; `None` where it doesn't say) and the GPU offers scRGB
/// for the window; else the first sRGB format, as the colours programs
/// give are linear and screens show sRGB. None when the GPU offers none.
pub(crate) fn screen_format(
    caps: &wgpu::SurfaceCapabilities,
    hdr: bool,
    hdr_now: Option<bool>,
) -> Option<(wgpu::TextureFormat, wgpu::SurfaceColorSpace)> {
    use wgpu::{SurfaceColorSpace as S, SurfaceColorSpaces, TextureFormat as T};
    let scrgb = caps.color_spaces(T::Rgba16Float);
    if hdr && hdr_now == Some(true) && scrgb.contains(SurfaceColorSpaces::EXTENDED_SRGB_LINEAR) {
        return Some((T::Rgba16Float, S::ExtendedSrgbLinear));
    }
    (caps.formats.iter().copied())
        .find(wgpu::TextureFormat::is_srgb)
        .or_else(|| caps.formats.first().copied())
        .map(|f| (f, S::Auto))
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
            (1 + 32 * 2, (1, Present::Vsync, 2, false)),
            (4 + 32, (4, Present::Vsync, 1, false)),
            (9 + 32 * 3, (1, Present::Mailbox, 3, false)),
            (20 + 32 * 2, (4, Present::Immediate, 2, false)),
            (3 + 32, (3, Present::Vsync, 1, false)),
            (8 * 3 + 1 + 32, (1, Present::Vsync, 1, false)),
            (1 + 32 * 2 + 128, (1, Present::Vsync, 2, true)),
            (12 + 32 * 3 + 128, (4, Present::Mailbox, 3, true)),
            // A latency of 0 is 1; the contract keeps it from 1 to 3.
            (1, (1, Present::Vsync, 1, false)),
            (1 + 128, (1, Present::Vsync, 1, true)),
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
    /// What a screen asking for `hdr` gets from a GPU offering `formats`,
    /// with scRGB or not, on a monitor showing HDR now or not.
    #[test]
    fn a_screen_gets_hdr_only_where_the_monitor_shows_it() {
        use wgpu::{SurfaceColorSpace as S, SurfaceColorSpaces as C, TextureFormat as T};
        let caps = |scrgb: bool| {
            let spaces = |f: T| match f {
                T::Rgba16Float if scrgb => C::SRGB | C::EXTENDED_SRGB_LINEAR,
                _ => C::SRGB,
            };
            let formats = vec![T::Bgra8Unorm, T::Bgra8UnormSrgb, T::Rgba16Float];
            wgpu::SurfaceCapabilities {
                format_capabilities: (formats.iter())
                    .map(|&format| wgpu::SurfaceFormatCapabilities {
                        format,
                        color_spaces: spaces(format),
                    })
                    .collect(),
                formats,
                ..wgpu::SurfaceCapabilities::default()
            }
        };
        let hdr = Some((T::Rgba16Float, S::ExtendedSrgbLinear));
        let sdr = Some((T::Bgra8UnormSrgb, S::Auto));
        let table = [
            (true, Some(true), true, hdr),
            (true, Some(false), true, sdr),
            (true, None, true, sdr),
            (true, Some(true), false, sdr),
            (false, Some(true), true, sdr),
        ];
        for (asked, now, scrgb, want) in table {
            let got = screen_format(&caps(scrgb), asked, now);
            assert_eq!(got, want, "{asked} {now:?} {scrgb}");
        }
        let none = wgpu::SurfaceCapabilities::default();
        assert_eq!(screen_format(&none, true, Some(true)), None);
    }
}
