# 14.22.5 Pixels without a GPU

`win.present(pixels, width, height)` shows a picture the program made itself, pixel by pixel, in the window. It needs no GPU at all: the system copies the pixels into the window (GDI on Windows, Wayland's shared memory on Linux, CoreGraphics on macOS), through the `softbuffer` crate ([decision 0157](../../../decisions/0157-drawing-without-a-usable-gpu.md)). On X11 the runtime sends them to the X server itself, with `PutImage` through `x11rb`, which loads no library ([decision 0324](../../../decisions/0324-pixels-on-x11.md)). So it works on remote desktops, in virtual machines, on CI machines with a display, and on machines with no GPU and no software one.

| Method | Gives |
|---|---|
| `win.present(pixels: [UInt8], width: Int, height: Int) ! WindowError` | Shows `pixels` in the window, from its top-left corner, until the next `present` |

```kavach
use std.window

fn main() ! WindowError uses Window {
    const win = try window.open("Pixels", 320, 200)
    let pixels: [UInt8] = []
    for y in 0..200 {
        for x in 0..320 {
            pixels.push(UInt8(x * 255 / 319))         // red grows to the right
            pixels.push(UInt8(y * 255 / 199))         // green grows downwards
            pixels.push(UInt8(64))                    // blue
            pixels.push(UInt8(255))                   // opacity
        }
    }
    try win.present(pixels, 320, 200)
}
```

- **The pixels** are four numbers each: red, green, blue and opacity, from 0 to 255, in sRGB, row by row from the top. That is how `std.image` (14.29) gives a picture and `gpu.texture` (14.24) takes one, so `win.present(img.pixels, img.width, img.height)` shows an image.
- **The size is a contract:** `width` and `height` are at least 1, and `pixels.len()` is `width * height * 4`. Anything else is a panic.
- **One pixel is one pixel of the screen.** The picture is not scaled. Where the window is larger than the picture, the rest of it is black; where it is smaller, the picture's right and bottom are cut off. A program that wants to fill the window draws at `win.size()`, and again after a `Resized` event. Sizes are in pixels, as `size()` gives them, not points.
- **Opacity is dropped.** The colors are taken as already multiplied by their opacity, as a transparent window's are (14.22.3), so dropping it shows the picture as it would look over black. The window is opaque, even one opened with `transparent: true`.
- **The window keeps the last picture.** When the system asks for it again (the window is uncovered, or resized), the runtime shows the last pixels again by itself; the program still gets its `Redraw` and `Resized` events.
- **A window is drawn one way.** A window shows either a GPU screen's frames (14.24) or `present`'s pixels, for as long as it is open. `present` on a window that has a `gpu.screen`, or `gpu.screen` on a window that was given pixels, is a panic (a contract).
- **Errors.** `Unavailable(reason)` when the system can't show pixels in this window: on X11, also a window whose colours aren't 8 bits each of red, green and blue (a screen of 16-bit colour). On a closed window, or one with no area (minimized), `present` does nothing.
- **Waiting for a frame.** `present` doesn't take part in the 50 ms wait of a resize on Windows (14.22.1): the runtime shows the last pixels again itself.
- It needs `Window`. `window.present_id` is what it is built on, by the window's number.
- Under `kavach test`, the fake window (11.5) accepts the pixels and drops them. The size contract is still checked, and so is drawing one way.

**Choosing a GPU or pixels.** A program that wants the GPU where there is one, and pixels where there is none, asks for a screen first. `gpu.screen` fails with `GpuError.Unavailable` when there is no GPU at all, not even a software one (14.24.3), or the GPU can't draw into this window; then the program draws its own pixels. A failed `gpu.screen` leaves the window free for `present`:

```kavach
use std.gpu
use std.window

fn show(win: AppWindow, pixels: [UInt8], width: Int, height: Int) ! Error uses Window {
    const screen = gpu.screen(win) catch _ => {
        try win.present(pixels, width, height)        // no GPU at all
        return
    }
    const frame = try screen.frame()
    frame.clear(0.1, 0.1, 0.1)                        // then draw with the GPU
    frame.show()
}
```
