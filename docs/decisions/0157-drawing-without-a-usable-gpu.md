# 0157. Drawing without a usable GPU: software fall back, present modes, low power

- **Status:** Accepted (chosen while a maintainer was away, 2026-12-01; for review); amended 2026-12-01
- **Date:** 2026-12-01
- **Changes:** spec [14.24.2](../spec/14-standard-library/24-gpu.md#14242-present-modes), [14.24.3](../spec/14-standard-library/24-gpu.md#14243-drawing-without-a-usable-gpu), [15.6](../spec/15-gpu/06-choosing-a-gpu.md#156-choosing-a-gpu), the settings reference (10.11), and, for part 1, [14.22.5](../spec/14-standard-library/22-window/05-pixels.md#14225-pixels-without-a-gpu); `std.gpu`, `std.window`, `runtime/window`, `runtime/gpu`, `runtime/core`'s GPU setting, the driver's check of `kavach.toml`, the interpreter and native code

## Context

A UI framework must show pixels where the GPU is missing, blocked or not worth starting: remote desktops, some virtual machines, CI machines, old drivers (to-do step 7, item 2, ask 13). It also wants a present mode that doesn't wait for the screen, and a way to use the GPU that saves power. Until now, `std.gpu` drew only on a hardware GPU: a software one (WARP, llvmpipe, lavapipe) ran work only when chosen by number or vendor, and drawing never fell back to it. Every screen waited for the refresh (`Fifo`). A maintainer was away and asked for the choices to be made and recorded for review.

The ask had three parts. Parts 2 and 3 are decided here. Part 1, a pixel buffer shown with no GPU at all, needs a new outside crate, which is a maintainer's call; its options are at the end, and the amendment after them records the choice.

## Decision

```kavach
use std.gpu
use std.window

fn main() ! Error uses Window {
    const win = try window.open("Editor", 800, 600)
    const screen = try gpu.screen(win, present: Present.Mailbox)
    const frame = try screen.frame()
    frame.clear(0.1, 0.1, 0.1)
    frame.show()
}
```

1. **Drawing falls back to a software GPU by itself.** When no hardware GPU opens, screens, canvases, textures and pipelines use the first software GPU in the table (15.6). With none, drawing is `Unavailable`, as before. A UI keeps working on a remote desktop or in a virtual machine with no code change.
2. **GPU `map`s don't fall back to it.** A software GPU runs a `gpu fn` slower than Kavach's own code on the CPU, so automatic `map`s still skip it (15.6). Drawing has no CPU path, so there the software GPU is better than nothing.
3. **`software` is a value of `KAVACH_GPU` and `[run] gpu`.** It makes the first software GPU the program's GPU, for drawing and for `map`s, as any device a setting names. Tests then draw the same pixels on any machine, and a developer sees how a program runs without a GPU. A vendor's name did this only on Windows (`microsoft`); llvmpipe has no PCI vendor. With no software GPU, the program stops at its start, as for any device a setting names that isn't there.
4. **`low-power` is a value of the same settings.** It makes the best integrated GPU the program's GPU. On a machine with none it leaves the system's choice: it is a wish, not a device, so a program that ships with it in `kavach.toml` still runs on a desktop with only a discrete GPU.
5. **Low power is a setting of the program, not an argument of `gpu.screen`.** A program's screens, canvases, textures and pipelines all live on one device (15.6). A screen on another GPU would need its own copy of each texture and pipeline, and a texture made for one screen couldn't be drawn on the other.
6. **`present:` on `gpu.screen`, with `Present = Vsync | Mailbox | Immediate`.** `Vsync` is the default and every GPU has it. A mode the GPU lacks falls back with no error: `Mailbox` to `Vsync`; `Immediate` to `Mailbox`, then `Vsync`. A program asking for `Mailbox` then runs everywhere. The names say what a person sees: `Vsync` is the word games use; `Mailbox` and `Immediate` are the modes' names in Vulkan and `wgpu`.
7. **Plumbing:** `gpu.screen_id(window, options)` takes the samples and the mode in one number (`samples + 8 * mode`), as `window.open_id` takes its flags, so no new runtime function is added.

## Consequences

- A program that draws runs on a machine with no hardware GPU wherever a software one is installed: always on Windows 10 and later, on Linux with Mesa. It is slower there.
- `KAVACH_GPU=software` lets CI compare a canvas's pixels across machines.
- A program can't yet read which present mode it got, or choose low power from code.
- A machine with neither a hardware nor a software GPU (macOS without a GPU, a Linux server without Mesa) can't draw with `std.gpu`. Part 1 (the amendment) is for that.

## Alternatives considered

- **Fall back only when asked** (`KAVACH_GPU=software`). A UI would fail on a remote desktop unless its user knew the setting.
- **`map`s fall back to the software GPU too.** It is slower than the CPU for Kavach's own code.
- **`power: Power.Low` on `gpu.screen`.** Two devices in one program, with copies of every texture and pipeline; see 5.
- **`integrated` as the setting's name.** It reads as a device kind, so a machine without one would stop the program; `low-power` says the wish and allows the fall back.
- **`vsync: Bool` on `gpu.screen`.** It can't tell `Mailbox` from `Immediate`, which differ in tearing.
- **An error when a present mode is missing.** Every program would need a second try with `Vsync`, and most can't do better.

## Part 1, for a maintainer's choice: a pixel buffer in a window with no GPU

`win.present(pixels, width, height)`: four bytes a pixel, row by row from the top, as `gpu.texture` and `std.image` take them. The options:

- **(a) The `softbuffer` crate, in `std.window`** (recommended). It comes from the rust-windowing group, as `winit` does. It copies the pixels into the window through the system: GDI on Windows, X11 (with shared memory) and Wayland's shared memory on Linux, CoreGraphics on macOS. It needs no GPU at all, so it covers remote desktops, virtual machines, CI with a display, and macOS or Linux machines with no GPU and no Mesa. It needs no `unsafe` code of ours. It is a new direct dependency (0.4.8), and needs this record amended. Its new crates, those not in `Cargo.lock` now: on Windows only `softbuffer` (it takes `windows-sys` 0.61, already there); on Linux `tiny-xlib` and `fastrand` too, and with its default `kms` feature `drm`, `drm-ffi`, `drm-sys` and `drm-fourcc`, which a window needs no more than X11 and Wayland do, so it would be added without them. macOS's `objc2` crates are all there already.
- **(b) A `wgpu` texture, in `std.gpu`.** The pixels are uploaded as a texture and drawn on the program's GPU, or on the software one (above). No new crate. It covers Windows (WARP is always there) and Linux with Mesa. It doesn't cover macOS without a GPU, or Linux without Mesa, and it starts a GPU device just to copy pixels.

## Amendment, 2026-12-01: part 1 is `softbuffer`

A maintainer chose option (a): the `softbuffer` crate, version 0.4, in `std.window`. Spec [14.22.5](../spec/14-standard-library/22-window/05-pixels.md#14225-pixels-without-a-gpu) gives `win.present(pixels, width, height)`.

- **Features.** `default-features = false`, with `wayland` and `wayland-dlopen` (amended 2026-12-02: `x11` and `x11-dlopen` are left out, as `x11` brings `tiny-xlib`, whose constructor loads `libX11` before `main` in every Linux program, about 5 KB and a library load at every start, against [decision 0024](0024-pay-only-for-what-you-use.md); a maintainer chose to drop X11 pixels, so `present` on X11 gives `Unavailable`). Windows (GDI) and macOS (CoreGraphics) need no feature. `kms`, which draws on Linux's console with no window system, is left out: a window needs X11 or Wayland anyway. The `-dlopen` features load `libX11`, `libxcb` and `libwayland-client` when a window opens, as `winit` does, so a program links no system library for them.
- **New crates** in `Cargo.lock`: `softbuffer` on every system (on Windows it uses `windows-sys` 0.61, already there; on macOS the `objc2` crates already there); no `tiny-xlib`, `ctor` or `dtor` since `x11` is left out. No `drm` crate.
- **No `unsafe` code of ours.** The surface is made from `winit`'s window, which gives its handles safely.
- **Where it runs.** Each window's `softbuffer` surface lives on the event loop's thread, beside the window, as some systems give a window's handles only there; `present` turns the pixels into `softbuffer`'s form on the program's thread and hands them over.
- **The pixel form.** `softbuffer` takes one `u32` a pixel, `0RGB`: red in bits 16 to 23, green in 8 to 15, blue in 0 to 7, the top byte 0. Opacity is dropped, not multiplied in: the colors are taken as premultiplied already, as a transparent window's are (14.22.3), so dropping it shows them over black.
- **The choices for review** are listed in 14.22's open questions: `[UInt8]`, not `Bytes`; one to one, not scaled; the last picture shown again by itself; drawing a window both ways is a panic; asking for a screen first is how a program chooses.
