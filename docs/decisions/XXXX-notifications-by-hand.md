# XXXX. Notifications through each system's own calls

- **Status:** Proposed
- **Date:** 2026-12-08
- **Changes:** spec 14.30 ("Notifications"), 8.1 (`Window`), 11.5 and 11.8 (the fake `Window`); widens what `runtime/process` may do with `unsafe` ([decision 0105](0105-std-process.md), [decision 0110](0110-std-system.md))

## Context

A desktop program has to tell the person something while its window is hidden: a message came, an export is done. The UI framework's asks (to-do step 7 item 2, ask 16) need the system's notifications. Today a program can only show a dialog, which takes the focus and waits.

Each system has its own way. Windows shows toasts through WinRT's `ToastNotificationManager`. Linux desktops take `Notify` on `org.freedesktop.Notifications` over D-Bus. macOS has `UNUserNotificationCenter`, which needs a signed bundle.

Crates do this: `tauri-winrt-notification` for Windows, `notify-rust` for Windows, Linux and macOS. Each brings the `windows` crate's WinRT bindings, or a D-Bus library, as new dependencies.

## Decision

- **`app.notify(title, text) ! AppError`** in `std.app`, needing `Window`. Only a title and plain text; no clicks, buttons, pictures or sounds.
- **Windows: by hand, in `runtime/process`.** About ten WinRT calls (`RoActivateInstance`, `RoGetActivationFactory`, the objects' own methods by their place in each interface's table, and `Release`), each in `unsafe` with its `SAFETY:` comment, as `runtime/process` already makes the system's calls for 0105 and 0110. `windows-sys`, already a dependency, has no WinRT, so the six functions of `combase.dll` are declared there by name (`raw-dylib`). No new crate.
- **The program's name is registered** under `HKEY_CURRENT_USER\Software\Classes\AppUserModelId\Kavach.<name>`, as Microsoft documents for programs without a package: Windows shows toasts only under a name it knows. `<name>` is the executable's file name. It is written once per run, at the first notification, and only then.
- **Each notification is made on a thread of its own**, which starts WinRT for itself and ends it. A task may move between threads, and a thread of the program may already have COM started another way.
- **Linux comes with D-Bus** (to-do step 7 item 2, task 09): `Notify` on the session bus. Until then it fails with `Unavailable`, and so does macOS.
- **Tests never show one.** Under `kavach test` the fake `Window` shows nothing and succeeds; only the text made for Windows and the name are tested, on every system. A real toast is checked by hand on Windows.

## Consequences

- A program can tell the person something with one call, and a UI framework gets notifications without a crate of its own.
- `runtime/process` holds more `unsafe`: COM objects reached through their tables by hand, where a wrong place in a table would call the wrong method. The places are few and written next to the interfaces' ids, and checked by hand on Windows.
- A program that ever showed a notification leaves one key under `HKEY_CURRENT_USER` after it is removed.
- Linux and macOS programs get `Unavailable` for now.

## Alternatives considered

- **`notify-rust` or `tauri-winrt-notification`.** Safe to call and already tested, but a new dependency each (the `windows` crate's WinRT parts, or `zbus`), for about a hundred lines of calls.
- **A tray icon's balloon (`Shell_NotifyIconW` with `NIF_INFO`).** Plain Win32 and no name to register, but it adds an icon to the tray for each notification, which must stay while it shows; the tray icon is its own task.
- **Borrowing another program's name**, as PowerShell's, so nothing is registered. The person would see the toast come from Windows PowerShell.
- **Never failing, as `app.keep_awake`.** A program on a system without notifications could then never know, nor fall back to a dialog.
