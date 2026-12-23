# 14.22.10 Covered windows

A window no one can see needs no drawing. The system says when it stops showing a window, and when it shows it again, with a `Covered` event. A program may then stop drawing until the window is shown again, and save the work and the battery.

| `Event` | When |
|---|---|
| `Covered(on: Bool)` | The system stopped showing the window (`true`), or shows it again (`false`) |

`Covered` comes without `listen_input()`, as `Focused` does. When `Covered(false)` comes, the program draws again at once: a covered window's picture may be old, and the system may not ask with a `Redraw`.

```kavach
use std.window

fn main() ! WindowError uses Window, Console {
    const win = try window.open("Clock", 400, 300)
    let covered = false
    let running = true
    while running {
        for e in win.events() {
            match e {
                Event.Closed => { running = false },
                Event.Covered(on) => { covered = on },
                _ => {}
            }
        }
        if running and not covered {
            print("draw the clock")
        }
    }
}
```

Each system says it in its own way, and some don't say it at all. A program that never gets `Covered` draws as before.

| System | `Covered(true)` comes when |
|---|---|
| Wayland | The compositor suspends the window (xdg-shell's `suspended` state, version 6): it chooses when, such as when the window is minimized, on another workspace, behind other windows, or the screen is locked. Compositors older than that version, and some others (Sway), never say |
| X11 | The window is wholly behind other windows (`VisibilityNotify`). A compositing window manager draws every window off the screen first, so under one the server may never say |
| macOS | No part of the window can be seen: it is minimized, on another Space, or behind other windows |
| Windows | The window is minimized: the runtime tells it, as Windows gives no other sign |

- A covered window still gets every other event, and may still be drawn: the picture is kept or thrown away, as the system does. On Wayland a covered window gets no frames, so a picture drawn with `std.gpu` (14.24) may wait until the window is shown again.
- A window the program hides itself (`hide()`, 14.22.6) may or may not get `Covered`, by system: the program knows it hid it.
- Under `kavach test` (11.5), `Covered` comes only when a `test` block scripts it (11.8); the generated events have none.
- On Wayland, `Covered` comes through a patched `winit` ([decision 0330](../../../decisions/0330-covered-windows-on-wayland.md)).
