# 14.22.4 Desktop preferences

A person chooses how their desktop looks: dark or light, an accent colour, high contrast, less motion, larger text; and how it answers them: how fast a caret blinks, how far the wheel scrolls, how quick a double click is. `window.preferences() -> Preferences` reads what they chose, so a program draws and answers in the same way. It needs `Window`, as these say something about the person. It is a function of the module, so a program can choose its colours before it opens a window.

`Preferences` is a record:

| Field | Holds |
|---|---|
| `theme: Theme` | `Theme.Light` or `Theme.Dark`: the look the person chose for apps |
| `accent: (r: Float, g: Float, b: Float)` | The accent colour, each part from 0 to 1, linear, as `frame.clear` (14.24) takes it: the system gives it in sRGB, and it is converted, so it shows as the person chose it. *Not built yet:* today the parts are sRGB, so the accent shows lighter |
| `high_contrast: Bool` | Whether a high-contrast look is on: draw with few, strong colours |
| `reduced_motion: Bool` | Whether the person asked for less motion: skip or shorten animations |
| `text_scale: Float` | How much larger to draw text than usual, 1 or more: `1.5` is half as large again |
| `caret_blink_ms: Int = 530` | How long a text caret stays shown, and then hidden, in milliseconds: half of one blink. `0`: the caret doesn't blink |
| `wheel_lines: Int = 3` | How many lines one notch of the mouse wheel scrolls. `0`: a page at a time |
| `double_click_ms: Int = 500` | The most milliseconds between two presses that make a double click |
| `double_click_distance: Int = 4` | The most pixels the second press may be from the first, across and down, to make a double click |

```kavach
use std.window

fn main() ! WindowError uses Window, Console {
    let p = window.preferences()
    const win = try window.open("Notes", 800, 600)
    while true {
        for e in win.events() {
            match e {
                Event.PreferencesChanged => {
                    p = window.preferences()         // read them again
                },
                Event.Closed => return,
                _ => {}
            }
        }
        const dark = p.theme == Theme.Dark
        print(`dark: {dark}, text {14.0 * p.text_scale} pt, caret blinks every {p.caret_blink_ms} ms`)
    }
}
```

- **`PreferencesChanged`** comes to every open window when any of them changes, without `listen_input()`. It carries nothing: the program calls `preferences()` again.
- **When a change is seen.** The runtime looks when the system says its theme changed, and when a window gets the keyboard back, as it does after a person changes a setting in another program. A change made while a window keeps the keyboard is seen at the next of these.
- **Where a system doesn't say**, a field has its default: `Light`, the accent `(r: 0.0, g: 0.19, b: 0.65)` (Windows' default blue, `#0078D4`, in linear light), no high contrast, no reduced motion, text scale 1, and the defaults in the table for the last four. A program with no windows, or on a server, gets these too. The last four have their defaults in the record too, so `Preferences(theme: Theme.Dark, accent: a, high_contrast: false, reduced_motion: false, text_scale: 1.0)` still makes one.
- **Clicks.** A window counts clicks (14.22.2) with `double_click_ms` and `double_click_distance`, as the runtime last read them: when the first window opened, or at the last look for a change (above).
- **Windows** gives all nine: the caret's blink from `GetCaretBlinkTime`, the wheel's step from `SPI_GETWHEELSCROLLLINES`, the double click's time from `GetDoubleClickTime`, and its distance as half the width of the double-click rectangle (`SM_CXDOUBLECLK`), rounded up. **Linux** reads the desktop portal first, which GNOME and KDE fill: `org.freedesktop.portal.Settings` on the session bus, over D-Bus ([decision 0198](../../../decisions/0198-dbus-on-linux.md)), gives the theme (`color-scheme`), the accent (`accent-color`), high contrast (`contrast`) and reduced motion (`reduced-motion`), from the `org.freedesktop.appearance` namespace. Each of these the portal doesn't give, or gives as "no preference", and all of them with no session bus or no portal, come from GTK's settings, as does the rest: `GTK_THEME` and its `settings.ini` give the theme, reduced motion, the caret's blink and the double click (`gtk-cursor-blink`, half of `gtk-cursor-blink-time`, `gtk-double-click-time`, `gtk-double-click-distance`). Neither gives the text scale or the wheel's step, so they are the defaults. A portal that doesn't answer within half a second counts as none. **macOS** gives the defaults for now.
- Under `kavach test`, the `Window` fake gives preferences of its own, never the machine's (11.5).
