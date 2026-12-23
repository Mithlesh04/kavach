# 0331. Video through VA-API on Linux, loaded on first use

- **Status:** Proposed (the way, VA-API with `libva` loaded on use, a maintainer's choice, 2026-12-24; the code waits for a test on a machine with a driver)
- **Date:** 2026-12-24
- **Changes:** `std.video` on Linux (spec [14.38](../spec/14-standard-library/38-video.md#where-it-works)); `runtime/video`; a new `unsafe` exception in `AGENTS.md` section 8; carries out the Linux part of [decision 0214](0214-video-through-the-systems-frameworks.md)

## Context

Decision 0214 put `std.video` through each system's own encoders and decoders, Media Foundation on Windows first, and left Linux for later: VA-API or Vulkan Video. On 2026-12-24 a maintainer chose VA-API, with `libva` loaded on use.

VA-API is how Linux programs reach the GPU's video hardware: Intel's drivers (`iHD`, `i965`) and Mesa's (AMD, and others) serve it. Unlike Media Foundation, it doesn't read the stream: a program hands it each picture's parameters, read from the H.264 headers by the program, and for encoding writes the headers itself or lets the driver write them.

`kavach` must start on a machine without `libva` and without a GPU, as with ALSA ([decision 0151](0151-alsa-loaded-on-first-use.md)).

## Decision

- **`runtime/video` opens `libva.so.2` and `libva-drm.so.2` the first time a program makes an encoder or decoder,** through `libloading`, which the build has already (decision 0151). Nothing links them. Each encoder or decoder opens the first GPU render node (`/dev/dri/renderD128` up to `renderD135`) whose driver starts, and silences `libva`'s messages, so a program's output stays its own.
- **The bindings are written by hand**, like ALSA's: the few functions used, and the C structures of `va.h` and `va_enc_h264.h` they take. No bindings crate (`cros-libva` was the other way in 0214): it would be a new dependency, and it links `libva` at build time.
- **H.264 first, both ways.** Kavach asks the driver for its profiles and entry points: High, Main or Constrained Baseline for decoding (`VAEntrypointVLD`), and for encoding High, else Main (`VAEntrypointEncSlice`, else the low-power `EncSliceLP`). Kavach reads the stream's parameter sets and slice headers to decode, and keeps the reference pictures and their order, as the standard's chapter 8 says. To encode, it writes the parameter sets itself where the driver takes them (packed headers), with BT.709 colours and no reordering in their VUI; the driver writes the slices. I and P pictures only, as spec 14.38 says, at the bit rate it gives (constant, else variable, else a fixed quality where the driver has no rate control).
- **`Unavailable`, never a crash,** where `libva` is missing, the machine has no render node, no driver starts, or the driver lacks the profile. AV1 on Linux, and AAC encoding, which VA-API doesn't have, are `Unavailable` for now (spec 14.38's open questions).
- **The `unsafe` code is in two files, `runtime/video/src/va.rs` and its part `runtime/video/src/va/images.rs`:** loading the two libraries and taking their functions; each call into `libva`; zero-filling the C structures; sending a display between threads, which the store's lock lets one thread use at a time (`va.rs`); and reading the coded buffer's segments and the pictures' memory while `libva` maps them (`images.rs`). Each has a `SAFETY:` comment. Every other new file (the bitstream, the H.264 headers, the reference pictures, the encoder and the decoder) is safe Rust.

## Consequences

- A Linux machine with an Intel or AMD GPU encodes and decodes H.264 in its hardware, and Kavach still ships no codec.
- About 2,000 lines of our own code: a reader and writer of H.264 headers, and the reference picture rules, which a framework does for a program on Windows. They have unit tests of their own, which need no GPU.
- Testing needs a GPU with a driver: the build server has none, so there it checks that every call is `Unavailable`; a maintainer checks the round trip on a machine with one.
- Some distributions build Mesa without H.264 (decision 0214): `Unavailable` there, as on Windows N.
- Interlaced streams (pairs of fields) and streams with slice groups are `BadVideo` on Linux, as Kavach doesn't read those headers.

## Alternatives considered

- **Vulkan Video through `ash`,** already in the build: one API on Linux and Windows, but the program builds even more of each picture's state, the drivers' encoders came later, and wgpu holds the Vulkan device, so the decoder needs its own.
- **`cros-libva`:** bindings kept by ChromeOS, but a new dependency that links `libva` when built, so `kavach` would need it to start.
- **GStreamer or FFmpeg's `libavcodec`:** they read the streams for us, but they are large, not on every machine, and 0214 rejected bundling a codec for its licences.
