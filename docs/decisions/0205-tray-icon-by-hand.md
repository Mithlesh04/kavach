# 0205. A tray icon through each system's own calls

- **Status:** Accepted (the coordinator, 2026-12-09, for a maintainer's review)
- **Date:** 2026-12-09
- **Changes:** spec 14.30 ("A tray icon"), 8.1 (`Window`), 11.5 and 11.8 (the fake `Window`, `fake(tray: [...])`); widens what `runtime/process` may do with `unsafe`, as [decision 0199](0199-notifications-by-hand.md) did ([decision 0105](0105-std-process.md), [decision 0110](0110-std-system.md))

## Context

A program that works in the background, as a chat program or a sync tool, keeps an icon in the system's tray, so the person can reach it while its window is closed. The UI framework's asks (to-do step 7 item 2, ask 16) need it. Kavach has no way to show one.

Windows shows tray icons through `Shell_NotifyIconW`, and tells clicks on them to a window the program names. Linux desktops show a StatusNotifierItem offered on D-Bus (KDE, and GNOME with its AppIndicator extension); older ones used GTK's status icons. macOS has `NSStatusItem`.

The `tray-icon` crate does this for all three. On Linux it needs GTK and `libappindicator`, and on every system it expects the program to run an event loop on the thread that made the icon. A Kavach program that only shows a tray icon has no window and no event loop.

## Decision

- **`app.tray(icon: Image, tooltip: String) -> Tray ! AppError`** in `std.app`, needing `Window`. The icon stays while the `Tray` lives, and goes when it drops. **`tray.events(send: Sender<TrayEvent>)`** puts each click into a channel until its task is cancelled, as `system.events` does (14.25). `TrayEvent` is `Clicked`, `DoubleClicked` or `RightClicked`.
- **Windows: by hand, in `runtime/process`.** `Shell_NotifyIconW` (add, set the version, delete), `CreateIcon` and `DestroyIcon` from `windows-sys`, already a dependency, each in `unsafe` with its `SAFETY:` comment. One thread of the runtime's own holds a top-level window that is never shown, as `system.events` does, and hears every tray's clicks and Explorer's restart (`TaskbarCreated`), after which each icon is shown again. No new crate.
- **An icon is at most 256 by 256 pixels**, checked in Kavach before the system is asked; the system scales it to the tray's size.
- **Linux comes with D-Bus's StatusNotifierItem**, through `zbus` ([decision 0198](0198-dbus-on-linux.md)), with no GTK. Until then `app.tray` fails with `Unavailable`, and so does macOS.
- **Tests never show one.** Under `kavach test` the fake `Window` shows nothing, and a test scripts the clicks with `with Window = fake(tray: [...])`. The pixels Windows gets and the tooltip's cut are tested on every system; a real icon is checked by hand on Windows.

## Consequences

- A program can sit in the tray with one call and a channel, as it hears the machine's events, and a UI framework gets a tray icon without a crate of its own.
- `runtime/process` holds more `unsafe`: about ten calls, plain Win32 with fixed structures, fewer and simpler than 0199's WinRT tables.
- A tray icon has no menu of its own yet: a program hears `RightClicked` and shows its own. A menu of the tray's own would use the window menus' items (14.22, to-do step 7 item 2 task 12).
- A program ended without its `drop`s leaves its icon until the person's pointer passes over it, as Windows removes the icons of ended programs only then.
- Linux and macOS programs get `Unavailable` for now.

## Alternatives considered

- **The `tray-icon` crate.** Safe to call and covers three systems, but a new dependency with GTK and `libappindicator` on Linux, and it needs an event loop on the icon's thread, which a program without a window doesn't have. Its Windows part is the same ten calls.
- **Clicks as window events (`Event.TrayClicked`).** A program without a window would have no way to hear them.
- **A capability of its own.** Showing an icon is like a notification: it is about the screen, so `Window` covers it.
- **The place of each click on the screen.** Useful only to place a menu, which waits for the tray's own menu.
