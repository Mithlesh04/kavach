# 0215. Canvases of floats, and several pictures at once

- **Status:** Proposed (built 2026-12-09; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes:** spec [14.24.1](../spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces) (`format:`, `also:`, `canvas.floats()`) and [15.3](../spec/15-gpu/03-drawing.md#several-colours-at-once) (a fragment fn giving several colours); extends [0106](0106-drawing-on-the-gpu.md)

## Context

A 3D game lights its scene in floats: a lit pixel is often brighter than white, and only the last pass makes it fit the screen (tone mapping, bloom). Deferred shading draws the scene once into several pictures at once, a colour, a normal and a depth for each pixel, then lights it from them. The game engine's list asks for both (to-do step 7 item 3, part (5): "float/HDR formats (RGBA16F, RG11B10F), several targets at once").

Until now a canvas held 8-bit sRGB bytes, and a frame drew into one picture.

## Decision

1. **`gpu.canvas(width, height, format:)`** takes a `PixelFormat`, a new type of `std.gpu` (`Format` is `std.compress`'s): `Srgb8` (the default, as before), `Float16` (RGBA16F) or `Float11` (RG11B10F). Screens keep their format: a window shows what its system gives.
2. **A canvas of floats is read back with `canvas.floats() -> [Float32]`**, four a pixel, linear. `canvas.pixels()` stays the bytes of an `Srgb8` canvas; each on the other kind is a panic (a contract). The runtime gives the floats as bytes, which `as_list<Float32>()` reads (2.13), so no new runtime call is needed.
3. **Several pictures are a canvas's frame with `also:`**: `canvas.frame(also: [b, c])`. No new frame or target type. At most 3 more, so 4 in all: every GPU draws into 4 pictures of 8 bytes a pixel or less.
4. **A fragment fn giving a record of 2 to 4 colours** draws into such a frame, its fields in order. A pipeline's colours must match the frame's pictures; another number is a panic.
5. **`Float11` only where the GPU can draw into it** (WebGPU's `rg11b10ufloat-renderable`); elsewhere `gpu.canvas` fails with `Unavailable`. `Float16` is on every GPU.

## Consequences

- HDR lighting, bloom and deferred shading can be written in Kavach, with every pass read back in tests.
- A pipeline drawing several colours is compiled at its first draw, as the formats it draws into are known only then; `KAVACH_PAR_LOG` notes it.
- 32-bit float canvases are not given: they can't be blended on every GPU, and 16 bits suit colours and normals.

## Alternatives considered

- **`frame.draw` into `gpu.targets([a, b])`, a new type**: one more type and frame kind for what a list of canvases says.
- **A fragment fn's record naming the canvases it draws into**: ties a shader to the program's values, which a `gpu fn` can't hold.
- **`format:` on screens too**: the window system chooses a screen's format, and HDR screens need more than a format; left as an open question of 14.24.
