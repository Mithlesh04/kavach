# 0176. Pictures on the clipboard through `arboard`'s `image-data`

- **Status:** Accepted (a maintainer chose 2026-12-05)
- **Date:** 2026-12-05
- **Changes:** spec [14.17](../spec/14-standard-library/17-clipboard.md); `runtime/core` turns on a feature of `arboard`, which brings the `image` crate; amends [decision 0066](0066-clipboard-through-arboard.md)

## Context

[Decision 0066](0066-clipboard-through-arboard.md) built `std.clipboard` on `arboard` without its image support (`default-features = false`) on purpose: it kept image crates out of the build, and images waited for a typed image value. That value exists now: `std.image`'s `Image` (spec 14.29, [decision 0117](0117-images-png-and-jpeg.md)), four `UInt8`s a pixel, row by row from the top. Copying and pasting pictures is asked for by desktop programs (the UI framework's ask 16 in the to-do).

## Decision

- **`arboard`'s `image-data` feature is turned on** in `runtime/core`; its other defaults stay off. `arboard` gives and takes a picture as `ImageData`: a width, a height and RGBA pixels, 8 bits a part, row by row from the top. That is `std.image`'s `Image` exactly, so the runtime only copies the bytes, with no conversion of its own.
- **Two functions** in `std.clipboard`, behind `Clipboard`: `read_image() -> Image? ! ClipboardError` (`none` when the clipboard holds no picture) and `write_image(img) ! ClipboardError`. They are written in Kavach over two runtime calls; a picture read is kept by `std.image`'s runtime and read from there, as a decoded one is.
- **Crates it brings.** `image` 0.25, built by `arboard` without its defaults and with only the formats each system's clipboard uses: PNG on Linux, PNG and BMP on Windows, TIFF on macOS. New in `Cargo.lock` (0.25.10): `image`, `byteorder-lite`, `moxcms` and `pxfm` (colour profiles) on every system; on macOS also `tiff`, `fax`, `weezl`, `quick-error`, `zune-jpeg` and `zune-core`. `image` reuses crates already in the build: `png` 0.18 (the one `std.image` uses), `bytemuck`, `num-traits`, and for `tiff` `flate2` and `half`. On Windows `arboard` also turns on `windows-sys`'s GDI part; on macOS it uses `objc2-core-graphics` and `objc2-core-foundation`, already in the lock for the window and GPU crates.
- **What stays out:** every other image format and `image`'s own decoding for `std.image` (which keeps `png` and `jpeg-decoder`, decision 0117); HTML and files on the clipboard (spec 14's open questions); the web playground, built without the clipboard (decision 0078), carries none of it.
- Under `kavach test` the fake clipboard holds text or a picture, one at a time, as a real one does (spec 11.5).

## Consequences

- A program that uses the clipboard is larger in native code: the `image` crate and its PNG (and BMP or TIFF) code are linked into the clipboard's runtime entry. Programs without the clipboard are unchanged (decision 0024).
- The system's own picture format (PNG on Linux, a DIB or PNG on Windows, TIFF on macOS) is converted by `arboard`; a program sees only RGBA pixels.

## Alternatives considered

- **Each system's clipboard picture formats read in the runtime** with the `png` crate Kavach already has: no new crates, but three systems' formats (BMP and DIB headers on Windows, TIFF on macOS) to write and keep, for what `arboard` does already.
- **Pictures as PNG bytes** (`read_png() -> Bytes?`): leaves decoding to the program, and still needs every system's format turned into PNG.
