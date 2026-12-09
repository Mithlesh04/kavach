# runtime/window/

Windows and the keyboard and mouse input that comes to them, for `std.window` (spec 14.22), through `winit` (decision 0104); a window's own pixels through `softbuffer` (decision 0157). Apart from `native/`, so a program without windows doesn't link `winit` (decision 0024).

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-window`, over `winit`, `softbuffer` for pixels shown with no GPU, `runtime/process` for the desktop's preferences, and on Windows `windows` for OLE's drag |
| `src/lib.rs` | The event loop on a thread of its own, and windows by number. After a `Redraw`, it waits up to 50 ms for a frame of a window drawn into, so a resize is drawn as it goes (spec 14.22.1) |
| `src/calls.rs` | The calls the interpreter and native code make: `open`, `set`, `info`, `monitor_numbers`, `monitor_names`, `set_title`, `set_fullscreen`, `lock_cursor`, `close`, and `with_window`, which runs code on the event loop's thread with a window, as `std.gpu` needs to make its surface |
| `src/drag.rs` | Dragging files and text out of a window to another program (spec 14.22.7): `drag_out`, with nothing to drag or a closed window giving `Cancelled` before the system is asked, relative paths made full; the bytes of a file list and of text, and how the drag ended, as pure functions; Linux and macOS give `Unavailable` for now |
| `src/drag_windows.rs` | Windows' drag out ([decision 0203](../../docs/decisions/0203-ole-drag-out-on-windows.md)): OLE's `DoDragDrop` with our own `IDataObject` and `IDropSource`, on the event loop's thread; the only file of this crate where `unsafe` is allowed |
| `src/pixels.rs` | A window's own pixels shown with no GPU (spec 14.22.5, decision 0157), through `softbuffer`: `present`, RGBA turned into `0RGB`, each window's surface on the event loop's thread with its last picture, shown again when the system asks; and whether a window is drawn by a GPU screen or by pixels, never both |
| `src/inbox.rs` | Each window's inbox of events: `take`, `ready`, `on_event` (a task waiting while others run leaves its waker), `wake`, `listen_input`, `deliver_input` (a gamepad's event, from `runtime/input`, to every window that listens to input), `size`, `scale`, `transparent`, `is_open`, and `frame_shown`, which `std.gpu` calls at each frame shown |
| `src/events.rs` | `winit`'s events turned into `std.window`'s, numbered as its `Event` variants are; a window's state numbered, with a `StateChanged` when it is another than the program was last told (spec 14.22.6) |
| `src/monitors.rs` | The screens connected (spec 14.22.3), the main one first, read on the event loop's thread |
| `src/preferences.rs` | The desktop's preferences (spec 14.22.4): read through `runtime/process`, and looked at again when a window opens, gets the keyboard or the theme changes, giving each window a `PreferencesChanged` when they changed; clicks are counted with the double click last read (14.22.2) |
| `src/settings.rs` | What a program says about its window (spec 14.22.3): the settings `open` takes as numbers, the changes `set` makes (minimizing, maximizing, restoring, hiding and showing too, spec 14.22.6), pointer shapes and edges by number, owned windows and popups as each system offers them, and where a window is, its native handle and its state |
| `src/errors.rs` | Windowing errors as a program sees them: the reason, without where in winit's source it failed |
| `src/tests.rs` | Events translated (input only after listening, touches with their phase, id and pressure), wakes and redraws coming once, a window's state numbered and its changes given once each, waiting tasks woken, the wait for a frame, and a window opened or refused |
