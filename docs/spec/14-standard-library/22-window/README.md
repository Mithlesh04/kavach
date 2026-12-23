# 14.22 std.window

Windows on the screen, and the keyboard and mouse input that comes to them. Games, tools, charts and user interfaces start here; UI frameworks are packages built on this module, `std.gpu` and `std.font` ([decision 0191](../../../decisions/0191-ui-frameworks-as-packages.md)). Windows come through the `winit` crate on Windows, Linux (X11 and Wayland) and macOS ([decision 0104](../../../decisions/0104-windows-through-winit.md)).

Two capabilities (8.1) keep them apart:

- `Window` opens windows, changes them, and reads their window events.
- `Input` reads the keyboard, the mouse and text typed in them, and gamepads (14.26).

A function that only draws needs no `Input`, so it can't read what a person types.

| Function or method | Gives |
|---|---|
| `window.open(title, width, height) -> AppWindow ! WindowError` | A new window of `width` × `height` pixels, shown at once |
| `win.events() -> [Event]` | The events that came, waiting for at least one while other tasks run (9.7). On a closed window it gives `[]` at once |
| `win.poll() -> [Event]` | The events that came, without waiting; empty when none did |
| `win.run(f)` | Calls `f(event)` for each event as it comes, until `f` gives `false` or the window closes |
| `win.wake()` | Makes the window's waiting `events()` give a `Woken` event, from any task: a task that finished work, or a timer, tells the window's loop to look |
| `win.listen_input()` | From now on, keyboard, mouse, text and gamepad events come too. Needs `Input` |
| `win.size() -> (width: Int, height: Int)` | The inside of the window, in pixels; `(0, 0)` once `close()` was called |
| `win.scale() -> Float` | How many pixels make one point on this screen: `2.0` on most high-DPI screens |
| `win.set_title(title)` | Changes the title |
| `win.title() -> String` | The title `set_title` last gave the window, or the one it opened with |
| `win.set_fullscreen(on)` | Fills the screen the window is on, or leaves it |
| `win.set_text_input(on)` | Lets input methods (IME) compose text in the window: from now on `Composing` events come while a person composes, and `Text` when they finish. Off at first, so a game's keys never open an input method. Needs `Input` |
| `win.set_caret(x: Float, y: Float, width: Float, height: Float)` | Where the text being typed is, in pixels from the window's top left, so the input method shows its list of choices beside it. Needs `Input` |
| `win.lock_cursor(on)` | Hides the mouse pointer and keeps it in the window, as a game's camera wants; `Motion` events still come. Needs `Input` |
| `win.number() -> Int` | The window's number, which `std.gpu` (14.24) draws into it by |
| `win.present(pixels, width, height) ! WindowError` | Shows a picture of the program's own pixels in the window, with no GPU (14.22.5) |
| `win.start_drag_out(files, text) -> DragOutcome` | Drags files or text out of the window to another program, and says how it ended (14.22.7) |
| `win.set_accessibility(tree)`, `win.update_accessibility(nodes)`, `win.accessibility()` | Tells screen readers what is in the window, as a tree of `AccessNode`s, and changes it (14.22.8) |
| `win.set_menu(items) ! WindowError` | Gives the window the system's menu bar (14.22.9) |
| `win.show_menu(items, x, y) ! WindowError` | Opens the system's menu at a place in the window, as a right click does (14.22.9) |
| `win.close()` | Closes the window; a window is closed anyway when its last holder ends. After it, the window has no events left to give |

`title()`, as `cursor()` (14.22.3), gives what the program set, not what the system shows, so it is the same under `kavach test`'s fake window (11.5), and after `close()`:

```kavach
const win = try window.open("Editor", 800, 600)
win.set_title("notes.txt - Editor")
print(win.title())                      // notes.txt - Editor
```

`Event` is a union:

| `Event` | When |
|---|---|
| `Closed` | The person asked to close the window. It stays open until `close()` or its last holder ends, so a program can ask "save first?" |
| `Resized(width: Int, height: Int)` | Its inside has this size now, in pixels |
| `Scaled(factor: Float)` | It moved to a screen with another scale |
| `Focused(on: Bool)` | It gained or lost the keyboard |
| `Key(key: String, down: Bool, name: String = "", repeat: Bool = false, modifiers: Modifiers = Modifiers())` | A key went down or up. `key` names the key's place, not its letter, as the W3C's `KeyboardEvent.code` does: `KeyW` is the same key on every keyboard layout, as a game wants. `name` is what the key means in the keyboard's layout, as `KeyboardEvent.key` gives it: `z` or `Z`, `Enter`, `ArrowLeft`, `Backspace`, ` ` for the space bar. A key held down comes again and again with `repeat` true, as a text box wants; a game skips those |
| `Text(text: String)` | Text typed, after the keyboard layout and input methods (IME), as a text box wants; held keys repeat here |
| `MouseMoved(x: Float, y: Float, modifiers: Modifiers = Modifiers())` | The pointer is here, in pixels from the window's top left |
| `MouseButton(button: Int, down: Bool, clicks: Int = 1, modifiers: Modifiers = Modifiers())` | A button went down or up: 0 left, 1 right, 2 middle, 3 back, 4 forward. `clicks` counts quick presses in one place: 2 for a double click, 3 for a triple click (below) |
| `Wheel(x: Float, y: Float, pixels: Bool = false, phase: String = "Moved", modifiers: Modifiers = Modifiers())` | The wheel turned, in lines, or in pixels when `pixels` is true, as a touchpad scrolls; `y` above 0 is away from the person. `phase` is `Began`, `Moved` or `Ended` for a touchpad's gesture, `Moved` for a wheel |
| `Motion(x: Float, y: Float)` | The mouse moved this much, however the pointer moved or stopped: for a game's camera |
| `PadConnected(pad: Int, name: String)` | A gamepad is connected, or was when the window began to listen: its number and its name (14.26) |
| `PadGone(pad: Int)` | The gamepad was disconnected |
| `PadButton(pad: Int, button: String, down: Bool)` | A button of the standard layout went down or up, named by its place: `South`, `Start`, `DPadUp` (14.26) |
| `PadAxis(pad: Int, axis: String, value: Float)` | A stick or trigger moved: `LeftX`, `LeftY`, `RightX`, `RightY` from -1 to 1 (left and down are -1, so `LeftY` and `RightY` are positive upwards), `LeftTrigger`, `RightTrigger` from 0 to 1 |
| `Touch(id: Int, x: Float, y: Float, phase: String, pressure: Float)` | A finger or pen on a touch screen, in pixels from the window's top left. `phase` is `Began`, `Moved`, `Ended` or `Cancelled` (the system took the touch away); `id` is the same from `Began` to its end, so several fingers are told apart. `pressure` is from 0 to 1, or 1 where the screen doesn't measure it |
| `Redraw` | The system asks for the window to be drawn again: it was shown, uncovered or resized |
| `Woken` | `win.wake()` was called |
| `MouseEntered` | The pointer came into the window |
| `MouseLeft` | The pointer left the window |
| `Composing(text: String, from: Int, to: Int)` | An input method is composing `text`, not yet typed: show it where the caret is, underlined. The part from character `from` to `to` is the one it works on, where its caret is when they are equal; both are -1 when it shows none. An empty `text` ends the composing: the `Text` typed, if any, comes next |
| `Moved(x: Int, y: Int)` | It moved: its outer top-left corner is here, in pixels on the desktop (14.22.3) |
| `FileHovered(path: String, x: Float = 0.0, y: Float = 0.0)` | A file being dragged is over the window, at `x`, `y` (14.22.3) |
| `FileDropped(path: String, x: Float = 0.0, y: Float = 0.0)` | A file was dropped on the window, at `x`, `y` (14.22.3) |
| `FileHoverEnded` | The files dragged left the window without a drop (14.22.3) |
| `PreferencesChanged` | The desktop's preferences changed: dark or light, the accent colour, contrast, motion or text size. Read `window.preferences()` again (14.22.4) |
| `StateChanged(state: WindowState)` | It was minimized, maximized, restored, or put in or out of full screen: it is `state` now (14.22.6) |
| `Pinch(scale: Float, phase: String)` | Two fingers on a touchpad moved apart or together: multiply the zoom by `scale` (14.22.7) |
| `Rotate(degrees: Float, phase: String)` | Two fingers on a touchpad turned by `degrees`, anticlockwise above 0 (14.22.7) |
| `AccessAction(id: Int, action: String)` | A screen reader asks for `action`, such as `Click`, on the node `id` of the window's accessibility tree (14.22.8) |
| `MenuChosen(id: String)` | The person picked the menu item with this `id` (14.22.9) |
| `Covered(on: Bool)` | The system stopped showing the window, or shows it again: a program may stop drawing while it is covered (14.22.10) |

The events from `Key` to `Composing`, but `Redraw` and `Woken`, come only after `listen_input()`, and so do `Pinch` and `Rotate`. Gamepad events come to every window that listens to input.

`Modifiers` is a record of four `Bool`s, each `false` by default: `shift`, `ctrl`, `alt`, and `meta` (the Windows key, or Command on a Mac). It says which were held when the key, button, move or wheel came: a `Key` going down whose `name` is `z` and whose `modifiers.ctrl` is true is Ctrl+Z, on any layout.

`WindowError` is `Unavailable(reason: String)`: the system shows no windows here, as on a server with no screen.

```kavach
use std.window

fn main() ! WindowError uses Window, Input, Console {
    const win = try window.open("Swarm", 1280, 720)
    win.listen_input()
    let running = true
    while running {
        const events = win.events()
        running = not events.is_empty()     // `[]` only once the window is closed
        for e in events {
            match e {
                Event.Closed => { running = false },
                Event.Key(key, down) => if down and key == "Escape" { running = false },
                Event.Resized(w, h) => print(`now {w} × {h}`),
                _ => {}
            }
        }
    }
}
```

A game reads `win.poll()` once a frame instead, so it never waits for the person. `run` is for programs that only answer events:

```kavach
win.run(e => match e {
    Event.Key(key, down) => not (down and key == "Escape"),   // false ends `run`
    _ => true,
})
```

- The system's event loop runs on a thread of the runtime's own, so a slow frame never freezes a window.
- `window.open_id`, `events_id`, `texts_id`, `listen_id`, `size_id`, `scale_id`, `set_title_id`, `set_fullscreen_id`, `lock_cursor_id`, `wake_id`, `text_input_id`, `caret_id`, `set_id`, `info_id`, `monitors_id`, `monitor_names_id`, `preferences_id`, `present_id`, `drag_out_id`, `menu_id`, `access_id`, `access_numbers_id`, `access_texts_id` and `close_id` are what `open` and the methods are built on, by the window's number.
- Under `kavach test`, `Window` and `Input` are faked (11.5): a window lives in memory, shows nothing, and gets generated events that end in `Closed`; a `test` block chooses its own with `with Window = fake(events: [...])` (11.8).

## Sections

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 14.22.1 Waking and drawing again | [01-waking.md](01-waking.md) |
| 14.22.2 Text input | [02-text-input.md](02-text-input.md) |
| 14.22.3 Windows for applications | [03-windows-for-applications.md](03-windows-for-applications.md) |
| 14.22.4 Desktop preferences | [04-desktop-preferences.md](04-desktop-preferences.md) |
| 14.22.5 Pixels without a GPU | [05-pixels.md](05-pixels.md) |
| 14.22.6 Window state | [06-window-state.md](06-window-state.md) |
| 14.22.7 Dragging out and gestures | [07-dragging-out-and-gestures.md](07-dragging-out-and-gestures.md) |
| 14.22.8 Accessibility | [08-accessibility.md](08-accessibility.md) |
| 14.22.9 Menus | [09-menus.md](09-menus.md) |
| 14.22.10 Covered windows | [10-covered-windows.md](10-covered-windows.md) |

## Open questions

- macOS shows windows only from a program's first thread. Until the runtime gives that thread to the event loop, `window.open` there fails with `Unavailable`.
- A pen's tilt and its buttons.
- For a maintainer's review (14.22.2): the new fields have defaults, so `Event.Key(key: "KeyW", down: true)` still makes a key; momentum scrolling after a touchpad's gesture comes as more `Wheel` events, with no phase of its own.
- For a maintainer's review (14.22.1): `wake()` gives an event of its own, `Woken`, beside the system's `Redraw`, so a program can tell its own wakes from the system's; a program's own "draw again" (`winit`'s `request_redraw`) is left out, as `wake()` covers it. The 50 ms a resize waits for a frame is three frames at 60 Hz. Drawing into a window is `std.gpu` (14.24).
- For a maintainer's review (14.22.3): window settings are named arguments of `window.open` with defaults, not a settings record, as `audio.play` takes its own; sizes and positions are in pixels, as `size()` is, not in points; `0` on a side of `set_min_size` or `set_max_size` removes that side's limit; `Moved` comes without `listen_input()`, as `Resized` does.
- For a maintainer's review (14.22.3): a borderless window is `decorated: false`, as `winit` names it; `start_drag` and `start_resize` hand the move to the system, as each system's own title bar does, rather than the program moving the window at each `MouseMoved`, which lags and can't cross onto another monitor smoothly; `Edge` names the sides by the compass, as `winit` does.
- For a maintainer's review (14.22.3): `Cursor`'s shapes are named as CSS names its cursors, as a user interface built like a web page knows them, and are a closed union, not text; a picture of the program's own as a pointer is left for later; `set_cursor` needs `Window`, not `Input`, as it changes what is shown, not what is read.
- For a maintainer's review (14.22.3): a monitor's work area is read on Windows with `GetMonitorInfoW`, in `runtime/process`, where [decision 0110](../../../decisions/0110-std-system.md) allows the calls that read the machine, as the desktop's preferences are ([decision 0155](../../../decisions/0155-desktop-preferences.md)), so it needs no record of its own; `winit`'s monitor and Windows' are matched by their top-left corner. On Linux and macOS it is the whole screen for now: X11 gives one work area for all screens together, Wayland none, and macOS's needs AppKit calls. `work` uses the desktop's pixels, as `x` and `y` do, not the screen's own. `refresh_hz` is in hertz, a `Float`, not `winit`'s whole millihertz. The fake window has two monitors, so a program's choice of screen is tested too.
- For a maintainer's review (14.22, 14.22.3): `title()` and `cursor()` give what the program last set, kept by `std.window` and shared by every copy of the window, not read back from the system; so they need no system call, give the same under the fake window, and still give it after `close()`. They need `Window`, as the window's other getters do.
- For a maintainer's review (14.22.3): `window.monitors()` is a function of the module, not of a window, so a program can choose a screen before it opens one; it needs `Window`; the main monitor comes first.
- For a maintainer's review (14.22.3): dropped files come without `listen_input()`, as a person who drops a file gives it to the program; a drop gives paths, not the files' bytes, so reading them still needs `Fs.read`; text or pictures dragged from another program are left for later. A dropped file's place is read from the system when `winit` gives the drop, as `winit` 0.30 gives none: on Windows with `GetCursorPos`, on X11 with `QueryPointer` through `x11rb` ([decision 0315](../../../decisions/0315-where-a-file-is-dropped.md)); its fields have defaults, so a file event made without them still makes one.
- Wayland (14.22.3): whether `MouseMoved` comes outside the window while a button is held, and whether `Key` comes for keys an input method takes, are left to the compositor; neither is checked yet.
- For a maintainer's review (14.22.3): `transparent` is chosen at `open` only, as some systems choose a window's pixel format when they make it; a transparent window's picture is shown as premultiplied, as drawing over a clear of opacity 0 leaves it; clicks on its transparent parts still go to it (letting them through is left for later).
- For a maintainer's review (14.22.3): `handle()` gives a record of numbers, not a type only native code can use, so any interop (10.7) can take it; it names the windowing system, as Linux has two; it needs `Window`, as what native code can do with it goes beyond any capability Kavach checks.
- A child window, drawn inside another as one of its parts, isn't offered: `winit` 0.30 makes one only through `unsafe` code. A program draws such a part into its own window instead.
- For a maintainer's review (14.22.3): an owned window's positions count from its owner's inside, so a menu is placed by where its button is; closing an owner closes what it owns in `std.window` itself, so it holds on every system; `popup` and `modal` are flags beside `owner`, not kinds of window, as a popup may also have no owner (a tooltip of its own); `modal` without an owner is a contract failure, not ignored.
- For a maintainer's review (14.22.4, [decision 0155](../../../decisions/0155-desktop-preferences.md)): preferences are in `std.window` and need `Window`; the accent is three numbers, not a colour type, until the standard library has one; `PreferencesChanged` carries no values; a change is seen at a theme change or at focus, not at once; Linux reads only GTK's settings, and macOS nothing yet.
- For a maintainer's review (14.22.4, the caret, the wheel and the double click): each is an `Int` with a default in the record, so a `Preferences` made by hand needs no change; `caret_blink_ms` is half of one blink, as Windows gives it (GTK's `gtk-cursor-blink-time` is a whole blink, so it is halved), and `0` when the caret doesn't blink; `wheel_lines` is `0` where the person chose a page at a time; `double_click_distance` counts across and down apart, as GTK does, and is half of Windows' double-click rectangle, which is centred on the first press; the defaults are Windows' own (530 ms, 3 lines, 500 ms) and the 4 pixels clicks were counted with before. A window reads the double click again only when it looks for changed preferences, not at each press.
- For a maintainer's review (14.22.4, the desktop portal on Linux, [decision 0198](../../../decisions/0198-dbus-on-linux.md)): the portal comes before GTK's settings for each of its four keys; a value of 0 ("no preference") and an accent with a part outside 0 to 1 count as not given, so GTK's settings decide them, while `color-scheme` 2 (prefer light) gives `Light` whatever GTK says; the portal's `SettingChanged` signal isn't listened to, so a change is seen at the same moments as before; each read opens a new connection to the bus and waits at most half a second for the portal.
- For a maintainer's review (14.22.5, [decision 0157](../../../decisions/0157-drawing-without-a-usable-gpu.md)): `present` takes `[UInt8]`, as `std.image` gives pixels and `gpu.texture` takes them, not `Bytes`; the picture is shown at one pixel to one, not scaled, black where it doesn't reach; opacity is dropped, as the colors are taken as premultiplied; the window shows the last pixels again by itself when the system asks; a window drawn both by `gpu.screen` and by `present` is a panic, not an error to handle; a program chooses by asking for a screen first. Not yet: showing only the part of the window that changed (softbuffer's damage), and a setting that makes `gpu.screen` refuse, to try pixels on a machine with a GPU.
- For a maintainer's review (14.22.7, pinch and rotate): `Pinch`'s `scale` is a factor to multiply by, `1 +` the change `winit` gives (macOS's magnification), not the change itself, so a pinch of no size is 1 and zooming is one multiplication; a step the system can't measure (`winit` may give NaN) is 1, and a turn's is 0. `Rotate`'s `degrees` are anticlockwise, as macOS and `winit` give them, though the window's `y` grows downwards. Both are the change since the last event, not since `Began`. Neither carries the pointer's place or the modifiers: `MouseMoved` gives the place. The fake's generated events have neither, as only macOS sends them; Windows' Ctrl+wheel pinch is left as Windows sends it, not turned into `Pinch`, as a program can't tell it from a Ctrl+wheel turn.
- A maintainer accepted these as built (14.22.6, 2026-12-08): `restore()` gives `Normal` from any state, full screen too, rather than the state before minimizing, as Windows' own restore does; `maximize()` also leaves full screen; `request_attention()` flashes the task bar button until the window gets the keyboard (`winit`'s informational kind), not the window too; `state()` reads the system at each call; as no system tells each change, the runtime looks after the program's own calls, at `state()`, and when the window moves, resizes, gets or loses the keyboard or is covered, and a `StateChanged` comes when it finds another state; hidden is not a state of its own, and there is no `visible()`; the fake's generated events don't minimize or maximize the window, only its own calls and scripted events do. A task bar's progress and badge, and an event when the system shuts down or the person logs off, are left for later.
- For a maintainer's review (14.22.7): `start_drag_out` gives a union of four, `DragOutcome`, not an error, as a drag given up is no failure; files are offered to be copied only, never moved, so a file manager (which on Windows moves a file dropped within one drive) never takes away a file the program keeps, while text may be moved, so an editor can cut what was dragged; it needs `Window` only, not `Clipboard`, as the person carries the data over themselves; relative paths are made full from the current folder, and files are not checked; called with no mouse button held, it starts nothing and gives `Cancelled`, rather than dropping at once where the pointer is; the calling task waits for the drop. Left for later: a picture under the pointer while dragging (the system's own is used), other kinds of data (pictures, links, HTML), where the drop happened, and dragging out on Linux and macOS.
- For a maintainer's review (14.22.7): Windows' drag is OLE's `DoDragDrop`, called by hand (a maintainer chose it 2026-12-09, [decision 0200](../../../decisions/0200-dragging-data-out.md), with its `unsafe` in [decision 0203](../../../decisions/0203-ole-drag-out-on-windows.md)); text dragged with files is only copied; while the drag runs, the window's events and pictures given to `present` wait on the event loop's thread, and come after it.
- For a maintainer's review (14.22.8): the tree is a list of plain records with the parent's `children` as ids, as AccessKit takes it, not nested records, so a change gives only the nodes that changed; a broken tree, two `Focused` nodes in one call, and an update before any tree are panics, not errors, as they are mistakes in the program; roles and states are closed unions of the common parts only (tables, trees, tooltips and menu bars later); which actions a node is offered follows from its role and states, not from a field of its own; `value` is text only (a slider's number, smallest and largest value, and the `SetValue` action, which carries a value the event has no field for, later); `AccessAction` comes without `listen_input()`; bounds are in pixels from the window's top left, as `set_caret` takes them; `accessibility()` reads the kept tree back, as `title()` does, for tests and for checking.
- For a maintainer's review (14.22.9): menus are lists of a union, `MenuItem`, given whole to `set_menu` and `show_menu`, not objects the program changes item by item, so the program keeps their state and sets the menu again; a pick is an event, `MenuChosen`, also for `show_menu`, which doesn't wait; shortcuts are text checked by a contract, keys named by their place as `Key` names them, with `Meta` for Command; `&` marks a label's key as Windows writes it; `MenuChosen` comes without `listen_input()`; `x` and `y` are `Float`s, as `MouseMoved` gives them; the methods fail with the existing `WindowError.Unavailable` where menus aren't built, rather than a new error. Left for later: icons in items, radio groups, the system's own items (Copy, Paste, the macOS application menu), and menus on Linux (GTK, which `winit` doesn't use) and macOS.
- For a maintainer's review (14.22.9): Windows' menus are its own, called by hand (a maintainer chose it 2026-12-09, [decision 0207](../../../decisions/0207-menus-by-hand.md)); shortcuts are matched by the key's place (its scan code), as `Key` events name keys, not by the layout's letter, and are shown in the menu as `Ctrl+S`, `Win+Left`; a shortcut's key going down is taken by the menu and doesn't come as a `Key` event.
- (14.22.9) A shortcut that isn't one of the forms above, such as `"Ctrl+S"` for `"Ctrl+KeyS"`, is a contract failure found only when the program runs. Should the checker reject such a text written in the program, as it rejects other contracts it can decide before the program runs (chapter 7, Phase 3)?
- For a maintainer's review (14.22.10): `Covered` is an event of its own, not a `WindowState`, as a covered window may be in any state; Windows gives it only for a minimized window, as `winit` there gives no `Occluded`, and a window on another virtual desktop (DWM's "cloaked") isn't told yet. On Wayland a program that stops drawing at once leaves the suspending configure uncommitted; a compositor that waits for it may pause up to its timeout (about 200 ms) while it rearranges windows ([decision 0330](../../../decisions/0330-covered-windows-on-wayland.md)).
