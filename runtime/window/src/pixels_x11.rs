// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's own pixels on X11 (spec 14.22.5, decision 0324): sent to
//! the X server with `PutImage`, through a connection of the runtime's
//! own, in safe Rust and with no library loaded. `softbuffer` shows them
//! on the other systems.

use std::borrow::Cow;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::image::{BitsPerPixel, Image, ImageOrder, ScanlinePad};
use x11rb::protocol::xproto::{ConnectionExt, CreateGCAux, Window as XWindow};
use x11rb::rust_connection::RustConnection;

/// A connection to the X server and what drawing in one window needs.
pub(crate) struct X11Pixels {
    conn: RustConnection,
    window: XWindow,
    gc: u32,
    depth: u8,
}

/// `w`'s X11 id, or `None` when it isn't an X11 window.
fn x11_id(w: &Window) -> Option<XWindow> {
    match w.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => u32::try_from(h.window).ok(),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

/// Whether a visual's colours are 8 bits each of red, green and blue,
/// in the places `0RGB` has them.
pub(crate) fn plain_colours(depth: u8, masks: (u32, u32, u32)) -> bool {
    matches!(depth, 24 | 32) && masks == (0x00ff_0000, 0x0000_ff00, 0x0000_00ff)
}

/// What drawing in `w` needs, or `None` when `w` isn't an X11 window.
pub(crate) fn of(w: &Window) -> Option<Result<X11Pixels, String>> {
    let window = x11_id(w)?;
    Some(connect(window))
}

fn connect(window: XWindow) -> Result<X11Pixels, String> {
    let text = |e: &dyn std::fmt::Display| format!("X11: {e}");
    let (conn, _) = x11rb::connect(None).map_err(|e| text(&e))?;
    let depth = (conn.get_geometry(window).map_err(|e| text(&e))?)
        .reply()
        .map_err(|e| text(&e))?
        .depth;
    let visual = (conn.get_window_attributes(window).map_err(|e| text(&e))?)
        .reply()
        .map_err(|e| text(&e))?
        .visual;
    let masks = (conn.setup().roots.iter())
        .flat_map(|s| &s.allowed_depths)
        .flat_map(|d| &d.visuals)
        .find(|v| v.visual_id == visual)
        .map(|v| (v.red_mask, v.green_mask, v.blue_mask));
    if !masks.is_some_and(|m| plain_colours(depth, m)) {
        return Err(format!(
            "X11: a window of depth {depth} whose colours aren't 8 bits each of red, green and blue"
        ));
    }
    let gc = conn.generate_id().map_err(|e| text(&e))?;
    (conn.create_gc(gc, window, &CreateGCAux::new())).map_err(|e| text(&e))?;
    Ok(X11Pixels {
        conn,
        window,
        gc,
        depth,
    })
}

/// `pixels`, `0RGB` one `u32` each, as the bytes of an X11 picture of 32
/// bits a pixel, lowest byte first; opaque where the depth has opacity.
pub(crate) fn bytes_of(pixels: &[u32]) -> Vec<u8> {
    pixels
        .iter()
        .flat_map(|p| (p | 0xff00_0000).to_le_bytes())
        .collect()
}

impl X11Pixels {
    /// Shows `pixels`, the whole window at `to` pixels, from its top left.
    pub(crate) fn show(&self, pixels: &[u32], to: (usize, usize)) -> Result<(), String> {
        let side =
            |v: usize| u16::try_from(v).map_err(|_| format!("X11: a window {v} pixels wide"));
        let (width, height) = (side(to.0)?, side(to.1)?);
        let text = |e: &dyn std::fmt::Display| format!("X11: {e}");
        let image = Image::new(
            width,
            height,
            ScanlinePad::Pad32,
            self.depth,
            BitsPerPixel::B32,
            ImageOrder::LsbFirst,
            Cow::Owned(bytes_of(pixels)),
        )
        .map_err(|e| text(&e))?;
        (image.put(&self.conn, self.window, self.gc, 0, 0)).map_err(|e| text(&e))?;
        self.conn.flush().map_err(|e| text(&e))
    }

    /// The window's pixels as the server has them now, `0RGB`: for tests.
    #[cfg(test)]
    pub(crate) fn read(&self, width: u16, height: u16) -> Vec<u32> {
        let Ok((image, _)) = Image::get(&self.conn, self.window, 0, 0, width, height) else {
            return Vec::new();
        };
        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| image.get_pixel(x, y) & 0x00ff_ffff)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_eight_bits_of_each_colour_are_drawn() {
        let plain = (0x00ff_0000, 0x0000_ff00, 0x0000_00ff);
        assert!(plain_colours(24, plain));
        assert!(plain_colours(32, plain));
        assert!(!plain_colours(16, (0xf800, 0x07e0, 0x001f)));
        assert!(
            !plain_colours(24, (0xff, 0xff00, 0x00ff_0000)),
            "blue first"
        );
        assert!(!plain_colours(8, plain));
    }

    #[test]
    fn a_picture_sent_is_what_the_server_shows() {
        // A window of its own on the X server, as `winit`'s would be;
        // no X server (no `DISPLAY`) or a 16-bit one: nothing to check.
        use x11rb::protocol::xproto::{CreateWindowAux, WindowClass};
        let Ok((conn, screen)) = x11rb::connect(None) else {
            return;
        };
        let root = &conn.setup().roots[screen];
        let id = conn.generate_id().unwrap();
        let (w, h) = (40u16, 30u16);
        (conn.create_window(
            0,
            id,
            root.root,
            0,
            0,
            w,
            h,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new(),
        ))
        .unwrap();
        conn.map_window(id).unwrap();
        conn.get_input_focus().unwrap().reply().unwrap();
        let Ok(x) = connect(id) else {
            return;
        };
        let picture: Vec<u32> = (0..u32::from(w) * u32::from(h))
            .map(|i| (i * 0x0001_0203) & 0x00ff_ffff)
            .collect();
        x.show(&picture, (usize::from(w), usize::from(h))).unwrap();
        assert_eq!(x.read(w, h), picture);
        conn.destroy_window(id).unwrap();
        conn.flush().unwrap();
    }

    #[test]
    fn pixels_become_opaque_bytes_lowest_first() {
        assert_eq!(bytes_of(&[0x0012_3456]), vec![0x56, 0x34, 0x12, 0xff]);
    }
}
