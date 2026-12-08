# 0200. Dragging data out of a window on Windows

- **Status:** Proposed
- **Date:** 2026-12-08
- **Changes:** spec [14.22.7](../spec/14-standard-library/22-window/07-dragging-out-and-gestures.md) (`win.start_drag_out`)

## Context

`win.start_drag_out(files, text)` hands files and text to the system's drag, and says whether they were `Copied`, `Moved` or `Cancelled` (spec 14.22.7). Windows comes first; Linux and macOS give `Unavailable` for now.

On Windows a drag out is OLE's `DoDragDrop`. It takes two COM objects the program makes: an `IDataObject`, which holds the data (files as `CF_HDROP`, text as `CF_UNICODETEXT`), and an `IDropSource`, which says when the drag ends (the left button let go, Escape pressed). It runs a loop of its own on the thread that owns the window, here the event loop's thread, until the drop, and gives the effect the target chose. `winit` already calls `OleInitialize` on that thread, for the drop side (`FileDropped`).

`winit` 0.30 has no drag out. Two ways are open. Both need Windows code no test on the build server runs; a check by hand drags a file to Explorer.

**The `drag` crate** (CrabNebula, 2.1.1) gives `start_drag(handle, item, image, on_drop, options)` with a safe API over a raw window handle. Read 2026-12-08, it falls short of 14.22.7:

- On Windows it drags **files only**. `DragItem::Data` (text) gives "a dummy drag operation of current folder that will be cancelled upon dropping".
- It gives `Dropped` or `Cancel`, not the effect: `Copied` and `Moved` can't be told apart.
- It offers one effect, copy or move, chosen before the drag.
- It brings `windows` 0.52 and `windows-core` 0.58, two more versions of crates the build has at 0.62 (through `gpu-allocator`), each compiled again.
- On Linux it needs GTK 0.18, which `winit` can't use; it would be a Windows-only dependency.

**COM calls by hand** through the `windows` crate 0.62, already in the build (through `gpu-allocator`, with `windows-implement` for its `#[implement]` macro). About 200 lines: an `IDataObject` with `CF_HDROP` and `CF_UNICODETEXT`, an `IDropSource`, and the `DoDragDrop` call with the effect it gives. The calls are `unsafe` (`DoDragDrop`, `GlobalAlloc` and `GlobalLock` for the data, reading `FORMATETC`), so they need a place in AGENTS.md section 8's list, each with a `SAFETY:` comment.

## Decision

To be chosen by a maintainer. The recommendation is **COM calls by hand**, in one file, `runtime/window/src/drag_windows.rs`, through `windows` 0.62 as a Windows-only direct dependency of `runtime/window`, with its `unsafe` allowed there only, each use with a `SAFETY:` comment. It gives all of 14.22.7: text, files, and `Copied` told from `Moved`, with no new crate in `Cargo.lock`.

Until it is chosen, Windows gives `Unavailable` too, and everything else of 14.22.7 is built: the method, `DragOutcome`, the op, the fake window's answer and the checks before the system is asked.

## Consequences

- With the recommendation: one more place where `unsafe` is allowed, small and on one thread; the effect `DoDragDrop` gives is mapped by a pure function with unit tests. Explorer's "optimized move" can't happen, as files are offered to be copied only (spec 14.22.7).
- With the crate instead: no `unsafe` of Kavach's own, but 14.22.7 shrinks to files only and `Copied` or `Cancelled`, and the build compiles two more versions of the `windows` crates on Windows.

## Alternatives considered

- **The `drag` crate**, above: it can't drag text on Windows, nor tell a copy from a move.
- **`windows-sys` 0.61** (already a dependency of `runtime/process` and `runtime/native`) with the COM tables written by hand: more `unsafe` than `windows`' `#[implement]`, for no gain.
- **The program moves the pointer and draws a picture itself:** it can't reach another program; only the system's drag can.
