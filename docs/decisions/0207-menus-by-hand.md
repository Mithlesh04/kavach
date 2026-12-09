# 0207. The system's menus on Windows, by hand

- **Status:** Accepted (a maintainer, 2026-12-09)
- **Date:** 2026-12-09
- **Changes:** `runtime/window` on Windows, spec [14.22.9](../spec/14-standard-library/22-window/09-menus.md) (`win.set_menu`, `win.show_menu`, `Event.MenuChosen`); adds an `unsafe` exception to `AGENTS.md` section 8

## Context

`win.set_menu(items)` gives a window the system's menu bar, and `win.show_menu(items, x, y)` opens the system's menu where the person clicked. A pick comes as `Event.MenuChosen(id)`, from the bar, the menu, or an item's shortcut (spec 14.22.9). Windows comes first; Linux and macOS give `WindowError.Unavailable` for now.

`winit` 0.30 has no menus. Two ways were open: the `muda` crate, which the `tray-icon` crate builds on, or the system's calls by hand. A maintainer chose, on 2026-12-09, to call the system by hand, as the tray icon ([decision 0205](0205-tray-icon-by-hand.md)) and the drag out ([decision 0203](0203-ole-drag-out-on-windows.md)) do: no new crate, and only the calls Kavach needs. Every one of them is `unsafe` in Rust, and `unsafe` is denied in `runtime/window` (AGENTS.md section 8).

## Decision

1. **One file:** `runtime/window/src/menus_windows.rs`, built on Windows only, holds every system call. It starts with `#![allow(unsafe_code)]`.
2. **Through the `windows` crate 0.62**, already a Windows-only dependency of `runtime/window` (decision 0203). Only features are added: `Win32_UI_WindowsAndMessaging` and `Win32_UI_Input_KeyboardAndMouse`. No new crate comes into `Cargo.lock`.
3. **The menu bar** is `CreateMenu`, with `CreatePopupMenu` for each submenu, filled by `AppendMenuW` (`MF_GRAYED` for a disabled item, `MF_CHECKED` for a checked one, `MF_SEPARATOR`, `MF_POPUP`), and given to the window by `SetMenu`. The bar before is taken back with `GetMenu` and destroyed with `DestroyMenu`. A shortcut is shown after a tab in its item's text, as Windows' menus show one.
4. **A pick from the bar** is a `WM_COMMAND` to the window, which `winit` doesn't hand on. So `set_bar` subclasses the window once (`SetWindowSubclass`, from `comctl32`): its procedure turns a command into the item's id and gives `MenuChosen`, hands every other message on with `DefSubclassProc`, and takes itself off at `WM_NCDESTROY` (`RemoveWindowSubclass`). Commands are numbered from 1 in the items' order, by a pure function.
5. **Shortcuts** are matched in the same subclass: a `WM_KEYDOWN` or `WM_SYSKEYDOWN` whose scan code (with the extended bit) and modifiers held (`GetKeyState` of Ctrl, Shift, Alt and either Windows key) are an enabled item's shortcut gives that item's `MenuChosen`, and is not handed on. Keys are matched by their place, the scan code, as `Key` events name them, not by the layout's virtual key. This needs no accelerator table and no hook in `winit`'s message loop. The scan codes and the text shown for each key are a table in `menu_keys.rs`, with unit tests on every system.
6. **A menu at a place** is `CreatePopupMenu`, filled the same way, its corner turned from the window's inside to the screen by `ClientToScreen`, and opened with `TrackPopupMenu` and `TPM_RETURNCMD | TPM_NONOTIFY`, which gives the command picked and sends no message. It runs on the event loop's thread, asked for without waiting, so `show_menu` gives back at once (spec 14.22.9); the menu is destroyed when it closes.
7. **The `unsafe` surface is exactly these calls**, each in its own block with a `SAFETY:` comment: `CreateMenu`, `CreatePopupMenu`, `AppendMenuW`, `GetMenu`, `SetMenu`, `DestroyMenu`, `TrackPopupMenu`, `ClientToScreen`, `GetKeyState`, `SetWindowSubclass`, `RemoveWindowSubclass` and `DefSubclassProc`, and the subclass procedure itself (an `unsafe extern "system" fn`).
8. **SAFETY rules.** Every block runs on the event loop's thread, which owns the windows: `set_bar` and `show` are called only through `with_window` and `on_window`. No pointer is kept after a call: texts are UTF-16 copies alive for the call. A menu is owned by exactly one place at a time: built here, then given to the window by `SetMenu` or to its parent menu by `MF_POPUP`, and destroyed here only when no window holds it.

## Consequences

- Windows has all of 14.22.9: the bar, menus at a place, check marks, disabled items, `&` letters (Windows draws them), and shortcuts.
- One more place where `unsafe` is allowed: about 250 lines, one thread, each block commented.
- A shortcut's key going down doesn't come as a `Key` event, as with any accelerator on Windows; its key going up does.
- While a menu at a place is open, the event loop's thread is in `TrackPopupMenu`'s loop: the windows' events wait, as during a drag out (14.22.7).

## Alternatives considered

- **The `muda` crate:** four `unsafe` calls only, but a crate Kavach doesn't need elsewhere, as the tray is by hand too, and one event handler for the whole process.
- **An accelerator table** (`CreateAcceleratorTableW`) with `TranslateAcceleratorW`: it needs a hook in `winit`'s message loop, and virtual keys, which follow the layout, not the key's place.
- **Menus drawn by the program** in a popup window (spec 14.22.3): possible today, but they don't look or work as the system's do, and can't be a window's menu bar.
