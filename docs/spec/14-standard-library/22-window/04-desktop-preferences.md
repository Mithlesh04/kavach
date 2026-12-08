# 14.22.4 Desktop preferences

A person chooses how their desktop looks: dark or light, an accent colour, high contrast, less motion, larger text. `window.preferences() -> Preferences` reads what they chose, so a program draws in the same way. It needs `Window`, as these say something about the person. It is a function of the module, so a program can choose its colours before it opens a window.

`Preferences` is a record:

| Field | Holds |
|---|---|
| `theme: Theme` | `Theme.Light` or `Theme.Dark`: the look the person chose for apps |
| `accent: (r: Float, g: Float, b: Float)` | The accent colour, each part from 0 to 1, linear, as `frame.clear` (14.24) takes it: the system gives it in sRGB, and it is converted, so it shows as the person chose it. *Not built yet:* today the parts are sRGB, so the accent shows lighter |
| `high_contrast: Bool` | Whether a high-contrast look is on: draw with few, strong colours |
| `reduced_motion: Bool` | Whether the person asked for less motion: skip or shorten animations |
| `text_scale: Float` | How much larger to draw text than usual, 1 or more: `1.5` is half as large again |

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
        print(`dark: {dark}, text {14.0 * p.text_scale} pt`)
    }
}
```

- **`PreferencesChanged`** comes to every open window when any of them changes, without `listen_input()`. It carries nothing: the program calls `preferences()` again.
- **When a change is seen.** The runtime looks when the system says its theme changed, and when a window gets the keyboard back, as it does after a person changes a setting in another program. A change made while a window keeps the keyboard is seen at the next of these.
- **Where a system doesn't say**, a field has its default: `Light`, the accent `(r: 0.0, g: 0.19, b: 0.65)` (Windows' default blue, `#0078D4`, in linear light), no high contrast, no reduced motion, text scale 1. A program with no windows, or on a server, gets these too.
- **Windows** gives all five. **Linux** gives the theme and reduced motion from GTK's settings (`GTK_THEME` and its `settings.ini`); the desktop portal that GNOME and KDE fill is not read yet. **macOS** gives the defaults for now.
- Under `kavach test`, the `Window` fake gives preferences of its own, never the machine's (11.5).
