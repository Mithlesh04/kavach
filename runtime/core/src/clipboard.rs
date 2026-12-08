// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system clipboard for `std.clipboard` (spec 14.17, decisions 0066
//! and 0176), through `arboard`, for the interpreter and native code
//! alike: text, pictures as RGBA pixels, HTML with its text, and lists
//! of files.

/// Why the clipboard couldn't be read or written: `ClipboardError` in
/// `std.clipboard`.
#[derive(Debug, PartialEq)]
pub enum ClipError {
    Empty,
    Unavailable(String),
}

/// A picture on the clipboard: its width, height and pixels, four bytes
/// each (red, green, blue, opacity), row by row from the top.
pub type Picture = (usize, usize, Vec<u8>);

/// The program's one clipboard, opened when first used. On Linux the text
/// a program writes lives in the program itself (X11 and Wayland ask the
/// owner for it), so the clipboard is kept open while the program runs;
/// opened per call, the text was gone as soon as `write_text` returned.
#[cfg(all(feature = "devices", not(target_os = "macos")))]
fn with<T>(
    f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, ClipError>,
) -> Result<T, ClipError> {
    use std::sync::Mutex;
    static ONE: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    let mut one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if one.is_none() {
        *one = Some(arboard::Clipboard::new().map_err(|e| ClipError::Unavailable(e.to_string()))?);
    }
    match one.as_mut() {
        Some(c) => f(c),
        None => Err(ClipError::Unavailable("no clipboard".to_string())),
    }
}

/// On macOS the system keeps the text, and the pasteboard's handle can't
/// be kept in a `static`: opened per call.
#[cfg(all(feature = "devices", target_os = "macos"))]
fn with<T>(
    f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, ClipError>,
) -> Result<T, ClipError> {
    let mut c = arboard::Clipboard::new().map_err(|e| ClipError::Unavailable(e.to_string()))?;
    f(&mut c)
}

/// This program last put empty text on the clipboard, which some
/// systems keep as no text at all: it reads back as `""` (spec 14.17).
#[cfg(feature = "devices")]
static WROTE_EMPTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The clipboard's text.
#[cfg(feature = "devices")]
pub fn read_text() -> Result<String, ClipError> {
    let wrote_empty = WROTE_EMPTY.load(std::sync::atomic::Ordering::Relaxed);
    with(|c| match c.get_text() {
        Ok(text) => Ok(text),
        Err(arboard::Error::ContentNotAvailable) if wrote_empty => Ok(String::new()),
        Err(arboard::Error::ContentNotAvailable) => Err(ClipError::Empty),
        Err(e) => Err(ClipError::Unavailable(e.to_string())),
    })
}

/// Puts `text` on the clipboard.
#[cfg(feature = "devices")]
pub fn write_text(text: &str) -> Result<(), ClipError> {
    let empty = text.is_empty();
    WROTE_EMPTY.store(empty, std::sync::atomic::Ordering::Relaxed);
    with(|c| {
        c.set_text(text)
            .map_err(|e| ClipError::Unavailable(e.to_string()))
    })
}

/// The clipboard's picture; `None` when it holds no picture.
#[cfg(feature = "devices")]
pub fn read_image() -> Result<Option<Picture>, ClipError> {
    with(|c| match c.get_image() {
        Ok(img) => Ok(Some((img.width, img.height, img.bytes.into_owned()))),
        Err(arboard::Error::ContentNotAvailable) => Ok(None),
        Err(e) => Err(ClipError::Unavailable(e.to_string())),
    })
}

/// Puts a picture of `width` × `height` pixels, `rgba` as `read_image`
/// gives them, on the clipboard.
#[cfg(feature = "devices")]
pub fn write_image(width: usize, height: usize, rgba: &[u8]) -> Result<(), ClipError> {
    WROTE_EMPTY.store(false, std::sync::atomic::Ordering::Relaxed);
    if Some(rgba.len()) != width.checked_mul(height).and_then(|n| n.checked_mul(4)) {
        let why = format!(
            "{width} × {height} pixels take 4 bytes each, not {} in all",
            rgba.len()
        );
        return Err(ClipError::Unavailable(why));
    }
    let img = arboard::ImageData {
        width,
        height,
        bytes: std::borrow::Cow::Borrowed(rgba),
    };
    with(|c| {
        c.set_image(img)
            .map_err(|e| ClipError::Unavailable(e.to_string()))
    })
}

/// The clipboard's HTML; `None` when it holds none, or only empty HTML.
#[cfg(feature = "devices")]
pub fn read_html() -> Result<Option<String>, ClipError> {
    with(|c| match c.get().html() {
        Ok(html) if html.is_empty() => Ok(None),
        Ok(html) => Ok(Some(html)),
        Err(arboard::Error::ContentNotAvailable) => Ok(None),
        // Windows' clipboard reports a missing "HTML Format" only as an
        // unknown error (`clipboard-win` can't fetch the data).
        #[cfg(windows)]
        Err(arboard::Error::Unknown { .. }) => Ok(None),
        Err(e) => Err(ClipError::Unavailable(e.to_string())),
    })
}

/// Puts `html` on the clipboard, with `text` for programs that take only
/// text.
#[cfg(feature = "devices")]
pub fn write_html(html: &str, text: &str) -> Result<(), ClipError> {
    with(|c| {
        c.set_html(html, Some(text))
            .map_err(|e| ClipError::Unavailable(e.to_string()))
    })
}

/// The paths of the files on the clipboard; `None` when it holds none.
#[cfg(feature = "devices")]
pub fn read_files() -> Result<Option<Vec<String>>, ClipError> {
    with(|c| match c.get().file_list() {
        Ok(paths) if paths.is_empty() => Ok(None),
        Ok(paths) => Ok(Some(
            paths
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
        )),
        Err(arboard::Error::ContentNotAvailable) => Ok(None),
        Err(e) => Err(ClipError::Unavailable(e.to_string())),
    })
}

/// The clipboard's text.
#[cfg(not(feature = "devices"))]
pub fn read_text() -> Result<String, ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// Puts `text` on the clipboard.
#[cfg(not(feature = "devices"))]
pub fn write_text(_text: &str) -> Result<(), ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// The clipboard's picture.
#[cfg(not(feature = "devices"))]
pub fn read_image() -> Result<Option<Picture>, ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// Puts a picture on the clipboard.
#[cfg(not(feature = "devices"))]
pub fn write_image(_width: usize, _height: usize, _rgba: &[u8]) -> Result<(), ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// The clipboard's HTML.
#[cfg(not(feature = "devices"))]
pub fn read_html() -> Result<Option<String>, ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// Puts HTML on the clipboard.
#[cfg(not(feature = "devices"))]
pub fn write_html(_html: &str, _text: &str) -> Result<(), ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}

/// The files on the clipboard.
#[cfg(not(feature = "devices"))]
pub fn read_files() -> Result<Option<Vec<String>>, ClipError> {
    Err(ClipError::Unavailable(
        "built without clipboard support".to_string(),
    ))
}
