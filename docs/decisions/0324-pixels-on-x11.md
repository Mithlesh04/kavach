# 0324. Pixels on X11

- **Status:** Accepted (a maintainer, 2026-12-24)
- **Date:** 2026-12-24
- **Changes:** [0157](0157-drawing-without-a-usable-gpu.md), spec [14.22.5](../spec/14-standard-library/22-window/05-pixels.md)

## Context

`win.present` shows a program's own pixels with no GPU (spec 14.22.5). It goes through `softbuffer`, without its `x11` feature: that feature brings `tiny-xlib`, whose constructor loads `libX11` before `main` in every Linux program, so a maintainer left X11 out (decision 0157, 2026-12-02). So on X11 with no GPU at all, not even a software one, a window could show nothing. Roop, a UI framework built on `std.window`, asked for pixels there: without them, `roop.open` fails on such a machine.

## Decision

1. On X11, `present` doesn't use `softbuffer`. The runtime opens a connection of its own to the X server, through `x11rb` with its `image` feature, and sends the picture to the window with `PutImage`. `x11rb` talks to the server in safe Rust and loads no library. It is in the build already, through `winit`, and `runtime/window` names it already (decision 0315).
2. The connection, a graphics context and the window's depth are made at the window's first `present` and kept beside the window, as `softbuffer`'s surface is on the other systems. A window's X11 id is the same on every connection, so a second connection draws in `winit`'s window.
3. The picture is sent at the window's size, black where it doesn't reach, as on the other systems. `x11rb` splits it to fit the server's largest request.
4. Only windows whose colours are 8 bits each of red, green and blue, at depth 24 or 32, are drawn. Others (16-bit colour, colour maps) give `Unavailable`. At depth 32 each pixel is made opaque.
5. Wayland, Windows and macOS stay on `softbuffer`.

## Consequences

- `present` works on every X11 session, with no GPU and no system library beyond the X server.
- Each picture goes through the X server's socket, not shared memory: about 8 MB for a 1920 × 1080 window. Shared memory (the MIT-SHM extension) is left for later, if speed asks for it.
- No new crate. `x11rb`'s `image` feature is code in the crate already downloaded.
- It is tested on a virtual X server (Xvfb): the picture is read back with `GetImage` and compared.

## Alternatives considered

- **`softbuffer`'s `x11` and `x11-dlopen` features:** the least code, but `tiny-xlib` loads `libX11` before `main` in every Linux program, the reason X11 was left out.
- **MIT-SHM now:** faster, but needs shared memory set up by hand, which `x11rb` can do only with `unsafe` code or a file descriptor passed to the server. Not needed for a window that has no GPU.
