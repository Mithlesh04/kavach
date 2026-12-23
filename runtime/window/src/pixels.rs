// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's own pixels, shown with no GPU (spec 14.22.5, decision
//! 0157), through `softbuffer`: GDI on Windows, Wayland shared
//! memory on Linux, CoreGraphics on macOS. On X11, through `x11rb`
//! (decision 0324, `pixels_x11.rs`).
//!
//! The pixels are turned into `softbuffer`'s form on the program's
//! thread. Each window's surface lives on the event loop's thread, beside
//! the window, with the last picture, which it shows again when the
//! system asks for the window's picture.

use crate::inbox::hub;
use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::{Arc, mpsc};
use winit::window::Window;

/// How a window is drawn: not yet, by `std.gpu`'s screens, or by
/// `present`. A window is drawn one way for as long as it is open.
pub(crate) const BY_GPU: u8 = 1;
pub(crate) const BY_PIXELS: u8 = 2;

/// Why `present` showed nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum PresentError {
    /// A broken contract (spec 14.22.5): a panic.
    Misuse(String),
    /// The system can't show pixels in this window: `Unavailable`.
    Unavailable(String),
}

/// What the event loop is given to show: the picture in `softbuffer`'s
/// form, its width and height, and where to answer.
pub(crate) type Shown = (Vec<u32>, (usize, usize), mpsc::Sender<Result<(), String>>);

/// `rgba`, four numbers a pixel row by row, as `softbuffer` takes them:
/// one `u32` a pixel, `0RGB`. Opacity is dropped: the colors are taken
/// as premultiplied, so they show as over black. An error when the size
/// doesn't fit (spec 14.22.5's contract).
pub fn to_0rgb(rgba: &[u8], width: i64, height: i64) -> Result<Vec<u32>, String> {
    if width < 1 || height < 1 {
        return Err(format!("a picture of {width} × {height} pixels has none"));
    }
    let want = (i128::from(width) * i128::from(height)).saturating_mul(4);
    if i128::try_from(rgba.len()).ok() != Some(want) {
        let got = rgba.len();
        return Err(format!(
            "{width} × {height} pixels take {want} numbers, not {got}"
        ));
    }
    let pixel = |p: &[u8; 4]| u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2]);
    Ok(rgba.as_chunks::<4>().0.iter().map(pixel).collect())
}

/// Puts `picture`, `size` pixels, into `target`, `to` pixels, one to
/// one from the top-left corner: black where it doesn't reach, cut off
/// where it is larger.
pub(crate) fn place(picture: &[u32], size: (usize, usize), target: &mut [u32], to: (usize, usize)) {
    let ((pw, ph), (tw, th)) = (size, to);
    let wide = pw.min(tw);
    for (y, row) in target.chunks_exact_mut(tw.max(1)).take(th).enumerate() {
        let from = picture.get(y * pw..y * pw + wide).filter(|_| y < ph);
        let rest = match from {
            Some(p) => {
                row[..wide].copy_from_slice(p);
                wide
            }
            None => 0,
        };
        row[rest..].fill(0);
    }
}

/// Shows `rgba`, `width` × `height` pixels, in window `n` (spec 14.22.5).
/// Nothing happens on a closed window.
pub fn present(n: i64, rgba: &[u8], width: i64, height: i64) -> Result<(), PresentError> {
    let picture = to_0rgb(rgba, width, height).map_err(PresentError::Misuse)?;
    match hub().lock().get(&n).map(|i| i.drawn) {
        None => return Ok(()),
        Some(BY_GPU) => return Err(PresentError::Misuse(PRESENT_AFTER_SCREEN.into())),
        Some(_) => {}
    }
    let fit = |v: i64| usize::try_from(v).unwrap_or(0);
    let size = (fit(width), fit(height));
    let (reply, answer) = mpsc::channel();
    let p = crate::proxy().map_err(PresentError::Unavailable)?;
    let gone = || PresentError::Unavailable("the window event loop has stopped".into());
    (p.send_event(crate::Command::Present(n, (picture, size, reply)))).map_err(|_| gone())?;
    answer
        .recv()
        .map_err(|_| gone())?
        .map_err(PresentError::Unavailable)?;
    hub().change(n, |i| {
        i.drawn = BY_PIXELS;
        false
    });
    Ok(())
}

/// Why `present` on a window with a GPU screen is a panic.
pub const PRESENT_AFTER_SCREEN: &str =
    "the window is drawn by a GPU screen, so it can't be given pixels (spec 14.22.5)";

/// Why `gpu.screen` on a window given pixels is a panic.
pub const SCREEN_AFTER_PIXELS: &str =
    "the window was given pixels by `present`, so it can't get a GPU screen (spec 14.22.5)";

/// Whether window `n` may get a GPU screen: not when it was given
/// pixels (spec 14.22.5). A closed window may: `std.gpu` says why not.
pub fn may_draw_with_gpu(n: i64) -> bool {
    hub().lock().get(&n).is_none_or(|i| i.drawn != BY_PIXELS)
}

/// Window `n` has a GPU screen now: from now on, `present` is refused.
pub fn drawn_with_gpu(n: i64) {
    hub().change(n, |i| {
        i.drawn = BY_GPU;
        false
    });
}

/// A window's surface and the last picture it was given, kept on the
/// event loop's thread.
pub(crate) struct Surface {
    surface: Way,
    picture: Vec<u32>,
    size: (usize, usize),
}

/// How the pixels reach the window: `softbuffer`, or on X11 the
/// runtime's own connection (decision 0324).
enum Way {
    Soft(softbuffer::Surface<Arc<Window>, Arc<Window>>),
    #[cfg(all(unix, not(target_os = "macos")))]
    X11(Box<crate::pixels_x11::X11Pixels>),
}

/// The surfaces of the windows given pixels, by number.
pub(crate) type Surfaces = HashMap<i64, Surface>;

/// Takes `shown` as window `n`'s picture and shows it, making the
/// window's surface the first time.
pub(crate) fn take(all: &mut Surfaces, n: i64, window: Option<&Arc<Window>>, shown: Shown) {
    let (picture, size, reply) = shown;
    let Some(w) = window else {
        let _ = reply.send(Ok(()));
        return;
    };
    let made = match all.remove(&n) {
        Some(s) => Ok(s),
        None => surface_of(w),
    };
    let done = made.and_then(|mut s| {
        (s.picture, s.size) = (picture, size);
        let done = show(&mut s, w);
        all.insert(n, s);
        done
    });
    let _ = reply.send(done);
}

/// Shows window `n`'s last picture again, at the window's size now, if
/// it was given one: the system asked for its picture.
pub(crate) fn again(all: &mut Surfaces, n: i64, window: Option<&Arc<Window>>) {
    if let (Some(s), Some(w)) = (all.get_mut(&n), window) {
        let _ = show(s, w);
    }
}

fn surface_of(w: &Arc<Window>) -> Result<Surface, String> {
    Ok(Surface {
        surface: way_of(w)?,
        picture: Vec::new(),
        size: (0, 0),
    })
}

/// Shows `s`'s picture in `w`, one to one; nothing while the window has
/// no area, as when it is minimized.
fn show(s: &mut Surface, w: &Window) -> Result<(), String> {
    let inside = w.inner_size();
    let (Some(width), Some(height)) = (
        NonZeroU32::new(inside.width),
        NonZeroU32::new(inside.height),
    ) else {
        return Ok(());
    };
    let to = (inside.width as usize, inside.height as usize);
    match &mut s.surface {
        Way::Soft(surface) => {
            surface.resize(width, height).map_err(|e| e.to_string())?;
            let mut buffer = surface.buffer_mut().map_err(|e| e.to_string())?;
            place(&s.picture, s.size, &mut buffer, to);
            buffer.present().map_err(|e| e.to_string())
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        Way::X11(x) => {
            let mut buffer = vec![0; to.0 * to.1];
            place(&s.picture, s.size, &mut buffer, to);
            x.show(&buffer, to)
        }
    }
}

/// The way to `w`: the runtime's own on X11, `softbuffer` elsewhere.
fn way_of(w: &Arc<Window>) -> Result<Way, String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(x) = crate::pixels_x11::of(w) {
        return x.map(|x| Way::X11(Box::new(x)));
    }
    let context = softbuffer::Context::new(Arc::clone(w)).map_err(|e| e.to_string())?;
    let surface = softbuffer::Surface::new(&context, Arc::clone(w)).map_err(|e| e.to_string())?;
    Ok(Way::Soft(surface))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbox::Inbox;

    #[test]
    fn rgba_becomes_0rgb_with_opacity_dropped() {
        let rgba = [0x12, 0x34, 0x56, 0xff, 0xff, 0x00, 0x80, 0x00];
        assert_eq!(to_0rgb(&rgba, 2, 1), Ok(vec![0x0012_3456, 0x00ff_0080]));
    }

    #[test]
    fn sizes_that_dont_fit_are_refused() {
        // (numbers given, width, height): each breaks the contract.
        for (len, w, h) in [(0, 0, 0), (4, 1, 0), (4, -1, -4), (8, 1, 1), (4, 2, 1)] {
            assert!(to_0rgb(&vec![0; len], w, h).is_err(), "{len} for {w} × {h}");
        }
        assert!(to_0rgb(&[0; 4], i64::MAX, i64::MAX).is_err(), "too large");
    }

    #[test]
    fn a_picture_is_placed_one_to_one_black_around() {
        let picture = [1, 2, 3, 4, 5, 6]; // 3 × 2
        // (window size, what it shows)
        let cases: [((usize, usize), Vec<u32>); 3] = [
            ((3, 2), vec![1, 2, 3, 4, 5, 6]),
            ((4, 3), vec![1, 2, 3, 0, 4, 5, 6, 0, 0, 0, 0, 0]),
            ((2, 1), vec![1, 2]),
        ];
        for (to, want) in cases {
            let mut target = vec![9; to.0 * to.1];
            place(&picture, (3, 2), &mut target, to);
            assert_eq!(target, want, "in {to:?}");
        }
    }

    #[test]
    fn a_window_is_drawn_one_way() {
        hub().add(-50, Inbox::default());
        assert!(may_draw_with_gpu(-50));
        drawn_with_gpu(-50);
        let refused = present(-50, &[0; 4], 1, 1);
        assert!(matches!(refused, Err(PresentError::Misuse(_))));
        hub().change(-50, |i| {
            i.drawn = BY_PIXELS;
            false
        });
        assert!(!may_draw_with_gpu(-50));
        hub().remove(-50);
        // A closed window takes pixels and shows nothing.
        assert_eq!(present(-50, &[0; 4], 1, 1), Ok(()));
    }

    #[test]
    fn pixels_are_shown_in_a_window_or_it_says_why_not() {
        // A machine with no screen has no windows; one with a screen
        // shows the pixels, or says why it can't. Nothing is read back.
        let Ok(n) = crate::open("kavach pixels", &[64, 48, crate::settings::DECORATED]) else {
            return;
        };
        let rgba: Vec<u8> = (0..32 * 24)
            .flat_map(|i| [i as u8, 0x80, 0x40, 0xff])
            .collect();
        match present(n, &rgba, 32, 24) {
            Ok(()) => assert!(!may_draw_with_gpu(n), "now drawn by pixels"),
            Err(why) => assert!(matches!(why, PresentError::Unavailable(_)), "{why:?}"),
        }
        crate::close(n);
    }
}
