# 0206. OpenEXR through the `exr` crate, and Radiance files read in safe Rust

- **Status:** Proposed (built 2026-12-09 with `exr` 1.74.3; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes:** spec [14.29](../spec/14-standard-library/29-image.md#pictures-of-floats) (`image.decode_float`, `FloatImage`); extends [0192](0192-gif-and-webp-images.md), the image record, whose choice of pure-Rust crates with size limits it follows

## Context

A game lights its scenes with HDR skies and light maps: pictures whose colours go far past white. They are stored as floats, in two formats. Radiance (`.hdr`) files are small and common for skies. OpenEXR (`.exr`) files are what renderers, Blender and film tools write, often with several layers, mip levels and one of about ten compressions. The game engine's list asks for both, read into floats for textures of floats (to-do step 7 item 3, "float and HDR image decoding").

Like every decoder in `std.image`, these read files from strangers, so a file's size is checked from its header before its pixels are made (decisions 0117 and 0192).

## Decision

1. **`image.decode_float(bytes, most:)` gives a `FloatImage`**: width, height and `[Float32]` pixels, four parts a pixel, linear. `Image` stays as every caller reads it. `most` counts sixteen bytes a pixel.
2. **Radiance files are read by code of our own, in safe Rust, with no crate** (`runtime/image/src/hdr.rs`). The format is small: a text header, then rows of RGBE pixels, flat or run-length coded. The `image` crate in the lock file reads it too, but 0117 and 0192 rejected that crate, and its reader would bring no more than these 200 lines.
3. **OpenEXR files through the `exr` crate, 1.74.3, without its default features** (no `rayon` threads). It is pure Rust with no `unsafe` code of its own. It reads every compression but HTJ2K, multi-part files and mip levels; deep data and subsampled channels it doesn't read. It is BSD-3-Clause, and the `image` crate uses it for its own OpenEXR support.
4. **What `exr` brings, new to the build:**

   | Crate | Version | Licence | Why |
   |---|---|---|---|
   | `exr` | 1.74.3 | BSD-3-Clause | The reader |
   | `lebe` | 0.5.3 | BSD-3-Clause | Little-endian reads |
   | `bit_field` | 0.10.4 | MIT OR Apache-2.0 | Reading bits inside a value |
   | `zune-inflate` | 0.2.54 | MIT OR Apache-2.0 OR Zlib | ZIP blocks |
   | `multiversion` | 0.8.1 | MIT OR Apache-2.0 | SIMD code chosen at run time for the CPU |
   | `multiversion-macros` | 0.8.1 | MIT OR Apache-2.0 | Its proc-macro |
   | `target-features` | 0.1.6 | MIT OR Apache-2.0 | The CPU features it knows |

   `half`, `miniz_oxide`, `smallvec` and `simd-adler32` are already in the build. BSD-3-Clause asks a shipped program to keep the crates' copyright notices, as MIT does; a program under Kavach's Apache-2.0 OR MIT may use them. The calls `multiversion` makes into functions built for a CPU feature are `unsafe` inside that crate, after it checks the CPU has the feature; Kavach adds no `unsafe` of its own.
5. **Sizes are checked from the headers first.** Every layer's size is read from the file's headers, and all layers together must fit `most`, as the reader may make room for any of them, before any pixel is read. The first layer with red, green and blue channels is the picture, at its largest size.
6. Small points settled while building, for a maintainer's review: a Radiance part is its number times 2<sup>exponent − 136</sup>, without the 0.5 Radiance's own reader adds; the `EXPOSURE` line is ignored; only the usual row order (`-Y … +X …`) is read; XYZ colours are refused; `decode_float` doesn't read PNG, JPEG, GIF or WebP files.

## Consequences

- An HDR sky or light map is one call; its floats are ready for textures of floats when `std.gpu` has them (float canvases, to-do step 7 item 3).
- Seven more crates to follow for security fixes. `exr` parses untrusted files, so its later fixes matter more than the size of the crates it brings; it was chosen at its newest version for that reason.
- A 4096 × 2048 sky takes 134 MB as floats, past the default `most`: a program reading one says so.
- `FloatImage` and `Image` are two types. A 16-bit `Image` (to-do T-G-13) is a separate choice.

## Alternatives considered

- **`exr` 1.74.0**, which brings neither `multiversion` crate: three crates fewer, but without the fixes made since 2025-11, in a crate that reads strangers' files.
- **An OpenEXR reader of our own** for scanline files with no compression, RLE or ZIP, over `half` and `miniz_oxide`: no new crates, but PIZ, which many tools write, and DWA, a lossy choice in Blender, would be refused, and a second reader of a complex format would need its own care.
- **The `image` crate** for both formats: rejected as in 0117 and 0192; its `exr` feature brings the same `exr` crate.
- **`Image` with a kind of pixel** in place of a second type: every caller of `Image.pixels` would have to ask which kind it holds.
