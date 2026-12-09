# XXXX. The system's menus on Windows

- **Status:** Proposed
- **Date:** 2026-12-09
- **Changes:** spec [14.22.9](../spec/14-standard-library/22-window/09-menus.md) (`win.set_menu`, `win.show_menu`, `Event.MenuChosen`)

## Context

`win.set_menu(items)` gives a window the system's menu bar, and `win.show_menu(items, x, y)` opens the system's menu where the person clicked. A pick comes as `Event.MenuChosen(id)`, from the bar, the menu, or an item's shortcut (spec 14.22.9). Windows comes first; Linux and macOS give `WindowError.Unavailable` for now. The tray icon (to-do step 7 item 2, task 11) opens a menu of the same `MenuItem`s, so the choice here is the tray's too.

`winit` 0.30 has no menus. On Windows a menu bar is `CreateMenu`, `AppendMenuW` and `SetMenu` on the window; a menu at a place is `CreatePopupMenu` and `TrackPopupMenuEx`; a pick is a `WM_COMMAND` message to the window, which `winit` doesn't pass on, so the window's procedure must be subclassed; shortcuts are an accelerator table, which only works when the message loop calls `TranslateAcceleratorW` before it dispatches a message (`winit`'s `with_msg_hook` on Windows). Every one of these calls is `unsafe` from Rust. Both ways below need Windows code no test on the build server runs; a check by hand opens a menu bar and a right-click menu, picks an item with the mouse, its `&` letter and its shortcut.

**The `muda` crate** (Tauri, 0.22, read 2026-12-09) builds menus from items with ids, attaches one to a window with `Menu::init_for_hwnd(hwnd)`, shows one at a place with `show_context_menu_for_hwnd(hwnd, position)`, subclasses the window for `WM_COMMAND` itself, parses shortcuts such as `Ctrl+KeyS`, and sends each pick as a `MenuEvent` with the item's id, through one handler a process has (`MenuEvent::set_event_handler`). It is what the `tray-icon` crate builds its menus on.

- `init_for_hwnd`, `remove_for_hwnd` and `show_context_menu_for_hwnd` are `unsafe fn`s, as they take a raw window handle; and the message hook that calls `TranslateAcceleratorW` with the menu's accelerator table is `unsafe` too. Four calls in all, on the event loop's thread.
- Its `CheckMenuItem` changes its own check mark when picked; spec 14.22.9 says the program keeps the state, so each pick sets the item's check back as the program last gave it (or the menu is made again at the next `set_menu`).
- On Linux it needs GTK 3, which `winit` doesn't use: it would be a Windows-only dependency until Linux menus are chosen.

**The system's calls by hand** through `windows-sys` 0.61, already a dependency of `runtime/process` and `runtime/native`: about 250 lines in one file, for the menu handles, a window subclass (`SetWindowSubclass`) that turns `WM_COMMAND` into `MenuChosen`, the accelerator table, shortcut text parsed into virtual keys, and the message hook. More `unsafe` calls (about a dozen), each with a `SAFETY:` comment, and no new crate.

## Decision

To be chosen by a maintainer. The recommendation is **`muda`**, as a Windows-only dependency of `runtime/window`, in one file, `runtime/window/src/menus_windows.rs`, with its four `unsafe` calls allowed there only, each with a `SAFETY:` comment (a line in AGENTS.md section 8). The tray icon takes `muda` through `tray-icon` anyway, so menus by hand would be written twice, and both share `muda`'s one event handler: the record for the tray and this one are chosen together.

Until it is chosen, Windows gives `Unavailable` too, and everything else of 14.22.9 is built: the methods, `MenuItem`, `MenuChosen`, the op, the contracts, the menu passed to the runtime, and the fake window's answer.

## Consequences

- With the recommendation: one more place where `unsafe` is allowed, small and on one thread; one crate shared by the window's menus and the tray's. The shortcut text spec 14.22.9 allows is a part of what `muda` parses, so every one checked by the contract is accepted.
- With the calls by hand: no new crate, but more `unsafe` code of Kavach's own, and the tray's menus made again by hand, or `muda` added for the tray anyway.

## Alternatives considered

- **The calls by hand**, above: more `unsafe`, and the tray would still bring `muda`.
- **Menus drawn by the program** in a popup window (spec 14.22.3): possible today, but they don't look or work as the system's do, can't be read by screen readers through the system, and can't be a window's menu bar.
- **`muda` on Linux too**, through GTK: a second windowing toolkit beside `winit`'s, left for a later decision with the tray's Linux part.
