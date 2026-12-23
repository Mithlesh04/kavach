# 0315. Where a file is dropped

- **Status:** Accepted (a maintainer, 2026-12-23)
- **Date:** 2026-12-23
- **Changes:** [0104](0104-windows-through-winit.md), [0203](0203-ole-drag-out-on-windows.md), spec [14.22.3](../spec/14-standard-library/22-window/03-windows-for-applications.md#dropped-files)

## Context

`FileHovered` and `FileDropped` gave a file's path but no place, so a user interface such as Roop couldn't tell which part of the window a file was dropped on. `winit` 0.30 gets the place from each system and throws it away: Windows hands its drop target a point, X11 sends one in each `XdndPosition`, and `winit` passes neither on. While a file is dragged, the window gets no pointer moves either: the program dragging holds the pointer. Wayland gives no drops at all.

## Decision

1. Both events get `x: Float = 0.0` and `y: Float = 0.0`, in pixels from the window's top left, as `MouseMoved` gives them. With the defaults, a file event made without them still makes one, and a pattern that names only `path` still matches.
2. When `winit` gives a hovered or a dropped file, the runtime asks the system where the pointer is, at that moment:
   - **Windows:** `GetCursorPos` and `ScreenToClient`, in `runtime/window/src/drag_windows.rs`, the file of the drag out, where `unsafe` is allowed already. Each call has a `SAFETY:` comment.
   - **X11:** `QueryPointer` on the window, through `x11rb`, which is safe Rust. `x11rb` is in the build already, through `winit`; `runtime/window` names it, with no feature of its own.
   - Anywhere else, or when the system doesn't answer, the place where the pointer was last seen.
3. Every file of one drag has the same place. `FileHovered` comes once, when the files come over the window, as before: not at each move.

## Consequences

- A drop on a list, a picture or a folder in a window goes to that part.
- `AGENTS.md`'s list of `unsafe` uses needs `GetCursorPos` and `ScreenToClient` for `drag_windows.rs`.
- The place while files are dragged over the window, not only where they came in, waits for a `winit` that gives it (0.31 has `DragMoved`).
- An X11 drop opens a short connection of its own to ask: drops are rare, so it isn't kept.

## Alternatives considered

- **`winit` 0.31**, whose drag events carry the place: not released as stable, and a move of the whole window runtime.
- **A drop target of our own on Windows**, in place of `winit`'s: the exact point OLE gives, but much more `unsafe` code for the same answer, since the pointer is where OLE's point is.
- **Only the place the pointer was last seen:** no call to the system, but wrong, as the window gets no pointer moves while a file is dragged.
