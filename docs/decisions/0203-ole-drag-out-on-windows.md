# 0203. OLE drag out on Windows

- **Status:** Accepted (a maintainer, 2026-12-09)
- **Date:** 2026-12-09
- **Changes:** `runtime/window` on Windows, spec [14.22.7](../spec/14-standard-library/22-window/07-dragging-out-and-gestures.md); carries out [decision 0200](0200-dragging-data-out.md), and adds an `unsafe` exception to `AGENTS.md` section 8

## Context

A maintainer chose, on 2026-12-09, to build `win.start_drag_out` on Windows with OLE's `DoDragDrop`, called by hand, not with the `drag` crate ([decision 0200](0200-dragging-data-out.md)). Only this way can text be dragged, and a copy told from a move.

`DoDragDrop` takes two COM objects the program makes: an `IDataObject`, which holds what is dragged, and an `IDropSource`, which says when the drag ends. It runs its own message loop on the thread that owns the window until the drop, and gives the effect the program dropped on chose. These calls are `unsafe` in Rust, and `unsafe` is denied in `runtime/window` (AGENTS.md section 8).

## Decision

1. **One file:** `runtime/window/src/drag_windows.rs`, built on Windows only, holds all of it. It starts with `#![allow(unsafe_code)]`; no other file of `runtime/window` allows `unsafe`.
2. **Through the `windows` crate 0.62**, already in the build through `gpu-allocator`, and `windows-core` 0.62, whose paths the `#[implement]` macro writes. Both are Windows-only dependencies of `runtime/window`. No new crate comes into `Cargo.lock`; only features of `windows` are added (`Win32_Foundation`, `Win32_Graphics_Gdi`, `Win32_System_Com`, `Win32_System_Com_StructuredStorage`, `Win32_System_Memory`, `Win32_System_Ole`, `Win32_System_SystemServices`, `Win32_UI_Shell`).
3. **The COM objects are safe Rust.** `#[implement]` makes the tables; our `Data` (files as `CF_HDROP`, text as `CF_UNICODETEXT`, in global memory) and `Source` (Escape gives up; letting go of the left button drops; a button never seen held gives up, so a click stays a click) are plain structs.
4. **The `unsafe` surface is exactly these calls**, each in its own block with a `SAFETY:` comment:
   - `OleInitialize` and `OleUninitialize`, a balanced pair around the drag;
   - `DoDragDrop`, with the two objects and the effect it writes;
   - `GlobalAlloc`, `GlobalLock`, `GlobalUnlock`, `GlobalFree` and one `copy_nonoverlapping`, to copy bytes into memory the program dropped on frees;
   - reading the `FORMATETC` OLE passes to `GetData` and `QueryGetData` (`as_ref`, which is `None` for null);
   - `SHCreateStdEnumFmtEtc`, which lists the formats.
5. **SAFETY rules.** Every block runs on the event loop's thread, which owns the windows and where `winit` set up OLE; `drag` is called only through `with_window`. No pointer is kept after a call. Memory handed to OLE in a `STGMEDIUM` belongs to the receiver, which frees it; memory not handed out is freed here. Everything that can be done without `unsafe` is: the bytes of a file list and of text, and the mapping of `DoDragDrop`'s answer to `DragOutcome`, are pure functions in `drag.rs` with unit tests on every system.

## Consequences

- Windows has all of 14.22.7: files and text, and `Copied` told from `Moved`.
- One more place where `unsafe` is allowed: about 200 lines, one thread, each block commented.
- While the drag runs, the event loop's thread is in `DoDragDrop`'s loop: `winit` keeps the windows' events, and pictures given to `present`, and gives them after it (spec 14.22.7).
- No test on the build server runs this code; it is checked with `cargo check` and `cargo clippy` on Windows, and by hand: drag a file and a text out to Explorer and to an editor.

## Alternatives considered

- **The `drag` crate:** no text on Windows and no copy told from a move ([decision 0200](0200-dragging-data-out.md)).
- **`windows-sys` with the COM tables written by hand:** more `unsafe`, for no gain.
- **The shell's own data object (`SHCreateDataObject`) and `SHDoDragDrop`:** less code of our own, but the shell then holds what is dragged with rules of its own; the maintainer asked for our own `IDataObject` and `IDropSource`.
