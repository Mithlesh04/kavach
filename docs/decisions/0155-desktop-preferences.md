# 0155. Desktop preferences: `window.preferences()` and `PreferencesChanged`

- **Status:** Accepted (chosen while a maintainer was away, 2026-11-30; for review), amended by [0198](0198-dbus-on-linux.md) (Linux reads the desktop portal first)
- **Date:** 2026-11-30
- **Changes:** spec [14.22.4](../spec/14-standard-library/22-window/04-desktop-preferences.md#14224-desktop-preferences) and 11.5; `std.window`, `runtime/window`, `runtime/process`, the checker, the interpreter, the KIR and native code

## Context

A user interface follows what the person chose for their desktop: a dark or light look, an accent colour, high contrast, less motion, and larger text. The UI framework asked for these, with an event when they change (to-do step 7, item 2, ask 16). Each system keeps them in its own place: Windows in the registry and in `SystemParametersInfo`; Linux in the XDG desktop portal, GSettings or GTK's settings file; macOS in its user defaults. A maintainer was away and asked for the choices to be made and recorded for review.

## Decision

```kavach
use std.window

fn main() ! WindowError uses Window, Console {
    const p = window.preferences()
    print(if p.theme == Theme.Dark { "dark" } else { "light" })
    const win = try window.open("Notes", 800, 600)
    for e in win.events() {
        match e {
            Event.PreferencesChanged => print(`text scale now {window.preferences().text_scale}`),
            _ => {}
        }
    }
}
```

1. **In `std.window`, as `window.preferences() -> Preferences`.** The values are about how windows look, and the change event comes through a window's events, so they sit beside `window.monitors()`. `std.app` holds a program's folders and dialogs; a program that reads preferences opens windows anyway. It is a function of the module, not of a window, so a program can choose its colours before it opens one.
2. **It needs `Window`.** The values say something about the person (a high-contrast setting, larger text), so a library that only computes can't read them unseen, as with `monitors()`. A new capability of its own would be one more word for every UI program to write, for values no less private than the screens' sizes.
3. **`Preferences` is a record:** `theme: Theme` (`Light | Dark`), `accent: (r: Float, g: Float, b: Float)`, `high_contrast: Bool`, `reduced_motion: Bool` and `text_scale: Float`. The standard library has no colour type yet; the accent is three numbers from 0 to 1, as `frame.clear(r, g, b, a)` (14.24) takes them, so it goes to the GPU as it is. A colour type, with a literal, is ask 34's, and would replace the tuple then.
4. **One event, `PreferencesChanged`, with no fields.** The program reads `window.preferences()` again. The values don't fit the five numbers an event carries, and a program that redraws on a change wants all of them anyway. It comes to every open window, without `listen_input()`: it is not something a person types.
5. **How a change is noticed.** The runtime reads the values when the first window opens, and again when the system says the theme changed (`winit`'s `ThemeChanged`) and when a window gets the keyboard. If any differ, each open window gets one `PreferencesChanged`. Windows' own message for other settings (`WM_SETTINGCHANGE`) is sent straight to a window's procedure, where `winit` doesn't pass it on; a person changes these settings in another program, so the window gets the keyboard back after each change, and the event comes then.
6. **How each system is read.** Reading is never writing: each call only asks.
   - **Windows:** the theme from the registry (`AppsUseLightTheme`, the value Windows' own apps and `winit` read); the accent from `Explorer\Accent\AccentColorMenu`, else `DWM\AccentColor`; the text scale from `Accessibility\TextScaleFactor` (100 to 225 per cent); high contrast and reduced motion from `SystemParametersInfoW` (`SPI_GETHIGHCONTRAST`, `SPI_GETCLIENTAREAANIMATION`). It needs `unsafe` calls, made in `runtime/process`, where decision 0110 allows them for reading what machine the program runs on; no new crate.
   - **Linux:** GTK's settings (`GTK_THEME`, then `~/.config/gtk-4.0/settings.ini` and `gtk-3.0`'s): a dark theme and whether animations are on. The XDG desktop portal, which GNOME and KDE fill, is read over D-Bus, and needs a crate for it and a decision record; it is left for later.
   - **macOS:** not read yet; the defaults below. Windows there wait for the first thread anyway (14.22).
   - **Where nothing is said**, the defaults: `Light`, Windows' default blue `(r: 0.0, g: 0.19, b: 0.66)` (`#0078D4` in linear light, as `frame.clear` takes colours; a maintainer chose linear on 2026-12-08, usage review B10), no high contrast, no reduced motion, text scale 1.
7. **Under `kavach test`**, the `Window` fake gives generated preferences, chosen once a case from its seed: either theme, one of a few accents, each flag, a text scale of 1, 1.25, 1.5 or 2; a generated `PreferencesChanged` draws new ones. A `test` block's fake (`with Window = fake`) gives the defaults, so it can check what a program does with them. The real machine is never read.

## Consequences

- A UI follows the desktop's look and its accessibility settings from its first frame, and changes with them.
- Changes made while a window keeps the keyboard (a shortcut that turns on high contrast) are seen at the next theme change or focus, not at once.
- On Linux, only GTK's settings are read until the portal is: GNOME's dark style may be missed where `settings.ini` isn't written.

## Alternatives considered

- **`app.preferences()` in `std.app`.** The event is a window's, so the two would live apart.
- **No capability.** A library could read a person's accessibility settings without saying so.
- **A capability of its own (`Desktop`).** One more word for every UI program, for no gain over `Window`.
- **The new values in the event** (`PreferencesChanged(preferences: Preferences)`). They don't fit the runtime's five numbers an event; a program reads them in one call anyway.
- **One event per value** (`ThemeChanged`, `TextScaled`). More cases to match, and a program redraws for any of them.
- **Reading on every `events()` call.** A registry read per frame for values that change a few times a year.
- **`UISettings` through the `windows` crate.** Safe calls, but a new direct dependency and a WinRT start-up; the registry and `SystemParametersInfoW` hold the same values.
