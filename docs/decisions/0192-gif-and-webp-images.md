# 0192. GIF and WebP images, and animated frames, through `gif` and `image-webp`

- **Status:** Accepted (a maintainer chose pure-Rust crates with size limits, 2026-12-08)
- **Date:** 2026-12-08
- **Changes:** spec [14.29](../spec/14-standard-library/29-image.md) (GIF and WebP, `image.decode_frames`, sides checked from the header); amends [0117](0117-images-png-and-jpeg.md), which left GIF and WebP for later
- **Note (2026-12-09):** built further under the same choice: JPEG photos turned upright by their EXIF orientation, and `image.decode(…, max_side:)` decoding a large JPEG at 1/2, 1/4 or 1/8 (spec 14.29 "Photos: turned upright and decoded smaller"); the EXIF reader is written in safe Rust, with no new crate.

## Context

`std.image` reads PNG and JPEG (decision 0117). Apps also show GIF and WebP files: stickers, spinners, pictures from the web, and animations, which only these two formats hold. The UI framework's ask 38 needs them, with each animated frame and how long it shows. A maintainer chose pure-Rust crates, with the size limits 0117 sets (2026-12-08).

A decoder is the part of a program that reads files from strangers. A few hundred bytes can claim a picture of gigabytes, or thousands of frames.

## Decision

1. **GIF through `gif` 0.14.2, WebP through `image-webp` 0.2.5.** Both are from the `image-rs` project, pure Rust, and `MIT OR Apache-2.0`. `gif` is used without its default features (only `std`): its `color_quant` encodes, and Kavach only decodes. What they bring is already in the lock file through other crates: `weezl` (`MIT OR Apache-2.0`) for `gif`; `byteorder-lite` (`Unlicense OR MIT`) and `quick-error` (`MIT OR Apache-2.0`) for `image-webp`.
2. **`image.decode` tells the four formats apart by their first bytes**, and gives an animated file's first frame.
3. **`image.decode_frames(bytes, most:)` gives every frame as the whole picture**, as an `ImageFrame` of `image` and `duration_ms`: the frames are drawn over each other as the file says (GIF disposal, WebP blending), so a program never does. A still file of any format is one frame of 0 ms.
4. **The size limits of 0117 cover every frame.** `most` counts the pixels of all frames together. A width or height outside 1 to 65,535, which an `Image` can't hold, is refused from the header, in all four formats. A WebP file's frame count is in its header, so too many frames are refused before any is decoded; a GIF's is not, so it is refused at the frame that passes `most`. Each picture inside a WebP file claims its own size, which `image-webp` makes room for before it compares it with the file's: one larger than the file's is refused first. `gif` gets `most` as its limit for one frame.
5. The decoders stay in `runtime/image`, so a program without images links none of them (decision 0024).

## Consequences

- Animated stickers and spinners work with one call, each frame ready for `gpu.texture`.
- All the frames are in memory at once. A long animation needs a larger `most`, or a package that decodes frame by frame.
- Two more crates to follow for security fixes. `image-webp` 0.2.5 is new (released 2026-12-02).
- The loop count is not given: a program chooses how often to repeat.

## Alternatives considered

- **The `image` crate** for all formats: rejected again, as in 0117. It is large, and it would bring formats nobody asked for.
- **`libwebp` from C source** (decision 0182): the reference decoder, but C code that reads strangers' files. The pure-Rust crate does the same in safe code.
- **Frames as they are stored** (a part of the picture, a position and a way to draw it): smaller, but every program would have to draw them over each other, and get GIF's disposal rules right.
- **Formats only in packages:** every program showing a GIF would need one first, and the UI framework and games need them.
- **2026-12-09:** float pictures (Radiance by hand, OpenEXR through `exr`) are [decision 0206](0206-openexr-through-exr.md).
