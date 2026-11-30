# 14.22 std.window

Windows on the screen, and the keyboard and mouse input that comes to them. Games, tools, charts and user interfaces (`std.ui`, later) start here. Windows come through the `winit` crate on Windows, Linux (X11 and Wayland) and macOS ([decision 0104](../../decisions/0104-windows-through-winit.md)).

Two capabilities (8.1) keep them apart:

- `Window` opens windows, changes them, and reads their window events.
- `Input` reads the keyboard, the mouse and text typed in them, and gamepads (14.26).

A function that only draws needs no `Input`, so it can't read what a person types.

| Function or method | Gives |
|---|---|
| `window.open(title, width, height) -> AppWindow ! WindowError` | A new window of `width` × `height` pixels, shown at once |
| `win.events() -> [Event]` | The events that came, waiting for at least one while other tasks run (9.7) |
| `win.poll() -> [Event]` | The events that came, without waiting; empty when none did |
| `win.run(f)` | Calls `f(event)` for each event as it comes, until `f` gives `false` or the window closes |
| `win.wake()` | Makes the window's waiting `events()` give a `Woken` event, from any task: a task that finished work, or a timer, tells the window's loop to look |
| `win.listen_input()` | From now on, keyboard, mouse, text and gamepad events come too. Needs `Input` |
| `win.size() -> (width: Int, height: Int)` | The inside of the window, in pixels; `(0, 0)` once `close()` was called |
| `win.scale() -> Float` | How many pixels make one point on this screen: `2.0` on most high-DPI screens |
| `win.set_title(title)` | Changes the title |
| `win.set_fullscreen(on)` | Fills the screen the window is on, or leaves it |
| `win.set_text_input(on)` | Lets input methods (IME) compose text in the window: from now on `Composing` events come while a person composes, and `Text` when they finish. Off at first, so a game's keys never open an input method. Needs `Input` |
| `win.set_caret(x, y, width, height)` | Where the text being typed is, in pixels from the window's top left, so the input method shows its list of choices beside it. Needs `Input` |
| `win.lock_cursor(on)` | Hides the mouse pointer and keeps it in the window, as a game's camera wants; `Motion` events still come. Needs `Input` |
| `win.number() -> Int` | The window's number, which `std.gpu` (14.24) draws into it by |
| `win.close()` | Closes the window; a window is closed anyway when its last holder ends. After it, the window has no events left to give |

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
| `PadAxis(pad: Int, axis: String, value: Float)` | A stick or trigger moved: `LeftX`, `LeftY`, `RightX`, `RightY` from -1 to 1, `LeftTrigger`, `RightTrigger` from 0 to 1 |
| `Touch(id: Int, x: Float, y: Float, phase: String, pressure: Float)` | A finger or pen on a touch screen, in pixels from the window's top left. `phase` is `Began`, `Moved`, `Ended` or `Cancelled` (the system took the touch away); `id` is the same from `Began` to its end, so several fingers are told apart. `pressure` is from 0 to 1, or 1 where the screen doesn't measure it |
| `Redraw` | The system asks for the window to be drawn again: it was shown, uncovered or resized |
| `Woken` | `win.wake()` was called |
| `MouseEntered` | The pointer came into the window |
| `MouseLeft` | The pointer left the window |
| `Composing(text: String, from: Int, to: Int)` | An input method is composing `text`, not yet typed: show it where the caret is, underlined. The part from character `from` to `to` is the one it works on, where its caret is when they are equal; both are -1 when it shows none. An empty `text` ends the composing: the `Text` typed, if any, comes next |
| `Moved(x: Int, y: Int)` | It moved: its outer top-left corner is here, in pixels on the desktop (14.22.3) |
| `FileHovered(path: String)` | A file being dragged is over the window (14.22.3) |
| `FileDropped(path: String)` | A file was dropped on the window (14.22.3) |
| `FileHoverEnded` | The files dragged left the window without a drop (14.22.3) |
| `PreferencesChanged` | The desktop's preferences changed: dark or light, the accent colour, contrast, motion or text size. Read `window.preferences()` again (14.22.4) |

The events from `Key` to `Composing`, but `Redraw` and `Woken`, come only after `listen_input()`. Gamepad events come to every window that listens to input.

`Modifiers` is a record of four `Bool`s, each `false` by default: `shift`, `ctrl`, `alt`, and `meta` (the Windows key, or Command on a Mac). It says which were held when the key, button, move or wheel came: a `Key` going down whose `name` is `z` and whose `modifiers.ctrl` is true is Ctrl+Z, on any layout.

`WindowError` is `Unavailable(reason: String)`: the system shows no windows here, as on a server with no screen.

```kavach
use std.window

fn main() ! WindowError uses Window, Input, Console {
    const win = try window.open("Swarm", 1280, 720)
    win.listen_input()
    let running = true
    while running {
        for e in win.events() {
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
- `window.open_id`, `events_id`, `texts_id`, `listen_id`, `size_id`, `scale_id`, `set_title_id`, `set_fullscreen_id`, `lock_cursor_id`, `wake_id`, `text_input_id`, `caret_id`, `set_id`, `info_id`, `monitors_id`, `monitor_names_id`, `preferences_id` and `close_id` are what `open` and the methods are built on, by the window's number.
- Under `kavach test`, `Window` and `Input` are faked (11.5): a window lives in memory, shows nothing, and gets generated events that end in `Closed`; a `test` block chooses its own with `with Window = fake(events: [...])` (11.8).

## 14.22.1 Waking and drawing again

A program that only answers events sleeps in `events()` until something happens, so it costs no power while nothing does. Other tasks run while it waits (9.7), as they do while a task waits for a socket. When one of them has something to show, it calls `win.wake()`, and the waiting `events()` gives a `Woken` event:

```kavach
use std.window
use std.time

fn main() ! WindowError uses Window, Console, Clock {
    const win = try window.open("Clock", 320, 200)
    const _ticks = spawn {
        for _ in 0..3 {
            time.sleep_ms(1000)
            win.wake()                  // the loop below looks again
        }
    }
    let woken = 0
    while woken < 3 {
        for e in win.events() {
            match e {
                Event.Woken => {
                    woken += 1
                },
                Event.Redraw => print("draw the window"),
                _ => {}
            }
        }
    }
}
```

- `wake()` may be called from any task, and from a task on another core (9.8). Several wakes before the events are taken give one `Woken`, and so do several `Redraw`s: each says "look again", not how many times.
- `wake()` on a closed window does nothing.
- `Redraw` comes when the system needs the window's picture: when it is first shown, uncovered or resized. A program that draws only when something changes draws at each `Redraw`, and after its own changes.
- **Resizing on Windows.** While a person drags a window's border, Windows runs its own loop, and the window's events wait. A window that `std.gpu` (14.24) has drawn into is drawn again at each step: after each `Redraw`, the system waits up to 50 ms for the program's next `frame.show()`, so the picture follows the border instead of stretching. A program that doesn't draw in time is not stopped: the resize goes on.

## 14.22.2 Text input

A text box needs more than a game: what each key means, keys that repeat, which modifiers are held, clicks counted, and the text an input method composes before it is typed. They all come in the one `Event` stream; a program that doesn't read a field leaves it.

```kavach
fn edit(box: TextBox, e: Event) -> TextBox {
    match e {
        Event.Key(_, true, "Backspace", _, _) => box.delete_back(),
        Event.Key(_, true, "z", _, m) if m.ctrl => box.undo(),
        Event.Text(text) => box.insert(text),
        Event.Composing(text, from, to) => box.composing(text, from, to),
        Event.MouseButton(0, true, 2, _) => box.select_word(),
        _ => box,
    }
}
```

- **Names and places.** `key` stays the key's place, for games and shortcuts by place; `name` is what the layout makes of it, for shortcuts by letter (Ctrl+Z is the key named `z`, wherever a layout puts it). Typed text comes as `Text`, not from `name`: a dead key, an input method, or Shift with another key all change what is typed.
- **Repeats.** A key held down gives `Key` events with `repeat` true at the system's repeat rate, with no `Key` up between them, and a `Text` each time when it types.
- **Clicks.** A press of the same button within 500 ms and 4 pixels of the last press makes `clicks` one more; otherwise it is 1. Its release has the same `clicks`.
- **Input methods.** Chinese, Japanese, Korean and many other languages are typed through an input method: a person types keys, picks from a list, and only then is text typed. `win.set_text_input(true)` turns them on for the window, when a text box has the focus; `set_text_input(false)` when none has, so a game's keys go to the game. While they compose, `Composing` events say what to show; `Text` gives what was typed in the end. `win.set_caret(x, y, width, height)` says where the caret is, so the input method shows its list beside it, and is said again when the caret moves.

## 14.22.3 Windows for applications

Tools, editors, charts and user interfaces want more say over their windows than a game does: where a window is, how big it may get, its own title bar, the pointer's shape. `window.open` takes these as named arguments, each with a default, and the window's methods change them later. Each needs `Window`.

```kavach
const win = try window.open("Editor", 1200, 800, position: (x: 100, y: 80), min_size: (width: 640, height: 400))
win.set_max_size(1920, 1080)
```

### Size and position

| Named argument of `window.open` | Default | Gives |
|---|---|---|
| `resizable: Bool` | `true` | Whether a person can resize the window by its border |
| `position: (x: Int, y: Int)?` | `none` | Where its outer top-left corner goes, in pixels on the desktop; `none` lets the system choose |
| `min_size: (width: Int, height: Int)?` | `none` | The smallest inside a person can give it, in pixels; a negative side is a contract failure |
| `max_size: (width: Int, height: Int)?` | `none` | The largest; a negative side is a contract failure |
| `always_on_top: Bool` | `false` | Whether it stays above other windows |

| Method | Gives |
|---|---|
| `win.position() -> (x: Int, y: Int)` | Where its outer top-left corner is, in pixels on the desktop; `(0, 0)` where the system doesn't say, and once `close()` was called |
| `win.set_position(x, y)` | Moves it there; a `Moved` event follows |
| `win.set_size(width, height)` | Asks for an inside of this size, each side at least 1 (less is a contract failure); the `Resized` event that follows says the size it got |
| `win.set_min_size(width, height)` | The smallest inside a person can give it; `0` on a side removes that side's limit, and a negative side is a contract failure |
| `win.set_max_size(width, height)` | The largest; `0` on a side removes that side's limit, and a negative side is a contract failure |
| `win.set_resizable(on)` | Whether a person can resize it by its border |
| `win.set_always_on_top(on)` | Whether it stays above other windows |

```kavach
const win = try window.open("Palette", 300, 500, resizable: false, always_on_top: true)
const p = win.position()
win.set_position(p.x + 20, p.y)          // a `Moved` event follows
```

- Sizes and positions are in pixels, as `size()` is. Divide by `scale()` for points.
- The desktop's pixels count from the top-left corner of the main monitor. A monitor to its left or above it has negative positions.
- The system may give another size than `set_size` asks for, to fit the screen or the limits. A program draws at the size `Resized` gives.
- **Wayland** doesn't let a window know or choose where it is: there, `position()` gives `(0, 0)`, `set_position` and the `position` argument do nothing, and no `Moved` comes. `always_on_top` does nothing there either.

### Borderless windows

A program that draws its own title bar opens a window without the system's, and asks the system to move or resize it when a person drags that title bar or an edge.

| Named argument of `window.open` | Default | Gives |
|---|---|---|
| `decorated: Bool` | `true` | Whether the system draws the window's title bar and border; `false` makes it borderless |

| Method | Gives |
|---|---|
| `win.set_decorated(on)` | Whether the system draws its title bar and border |
| `win.start_drag()` | The system moves the window with the pointer until the left button is let go |
| `win.start_resize(edge: Edge)` | The system resizes the window from `edge` with the pointer until the left button is let go |

`Edge` is a union: `North`, `South`, `East`, `West`, `NorthEast`, `NorthWest`, `SouthEast` and `SouthWest`. North is the top.

```kavach
/// The left button went down at `x`, `y`: in the bottom-right corner
/// it resizes, in the top 32 pixels it moves the window.
fn pressed(win: AppWindow, x: Float, y: Float) uses Window {
    const s = win.size()
    if x > Float(s.width) - 8.0 and y > Float(s.height) - 8.0 {
        win.start_resize(Edge.SouthEast)
    } else if y < 32.0 {
        win.start_drag()
    }
}
```

- Call them right after the left button's `MouseButton` event comes, while the button is down: the system follows the pointer from there. Called at another time, they may do nothing.
- While the system moves or resizes the window, `Moved` and `Resized` events come. On Windows, the window's other events wait meanwhile, as in a resize by the border (14.22.1).
- A window resized this way keeps its `min_size` and `max_size`.
- **macOS** can't resize a window this way: `start_resize` does nothing there. **Wayland** starts a drag only while the pointer is inside the window.

### Pointer shapes

`win.set_cursor(cursor: Cursor)` sets the pointer's shape while it is over the window: an I-beam over text, a hand over a link, arrows on an edge that resizes. A window starts with `Default`, and keeps a shape until it is set again.

`Cursor` is a union, named as CSS names its cursors:

| `Cursor` | Shows |
|---|---|
| `Default` | The system's usual arrow |
| `Pointer` | A hand: something to click, as a link |
| `Text` | An I-beam: text to select or type in |
| `Crosshair` | A cross: a precise place to pick |
| `Move` | Something to move |
| `Grab`, `Grabbing` | Something to drag, and something being dragged |
| `NotAllowed` | What is under it can't be used |
| `Wait` | The program is busy and takes no input |
| `Progress` | The program is busy but takes input |
| `Help` | Help is there |
| `EwResize`, `NsResize` | Resizing left and right, up and down |
| `NeswResize`, `NwseResize` | Resizing along a diagonal |
| `ColResize`, `RowResize` | Resizing a column, a row |
| `ZoomIn`, `ZoomOut` | Zooming |
| `Copy` | Dropping here copies |
| `Hidden` | No pointer is shown over the window |

```kavach
fn hovered(win: AppWindow, over_text: Bool) uses Window {
    win.set_cursor(if over_text { Cursor.Text } else { Cursor.Default })
}
```

- Each system draws its own shapes. A shape it doesn't have shows as the nearest it has.
- `Hidden` only hides the pointer. Unlike `lock_cursor` (14.22), it doesn't keep the pointer in the window, so it needs no `Input`.

### Monitors

`window.monitors() -> [Monitor]` gives the screens connected to the machine, the main one first, so a program can place a window on one, or size it to fit. It needs `Window`, and gives `[]` where the system shows no windows.

`Monitor` is a record:

| Field | Holds |
|---|---|
| `name: String` | The name the system gives the screen, `""` where it gives none |
| `x: Int`, `y: Int` | Where its top-left corner is, in pixels on the desktop |
| `width: Int`, `height: Int` | Its size, in pixels |
| `scale: Float` | How many pixels make one point on it, as `win.scale()` says for a window on it |
| `main: Bool` | Whether it is the main screen, whose top-left corner is the desktop's `(0, 0)` |

```kavach
const screens = window.monitors()
if let m = screens.first() {
    // In the middle of the main screen.
    const win = try window.open("Centered", 800, 600, position: (x: m.x + (m.width - 800) / 2, y: m.y + (m.height - 600) / 2))
}
```

- The list is read when `monitors()` is called: call it again after a screen is connected or taken away.
- **Wayland** names no main screen: there, `main` is `false` for each.

### Dropped files

A person can drag files from a file manager onto a window. Three events tell the program:

| `Event` | When |
|---|---|
| `FileHovered(path: String)` | A file being dragged is over the window: one event for each file dragged |
| `FileDropped(path: String)` | The file was dropped on the window: one event for each file |
| `FileHoverEnded` | The files dragged left the window, or the drag was given up, without a drop |

```kavach
for e in win.events() {
    match e {
        Event.FileHovered(_) => { highlight = true },
        Event.FileHoverEnded => { highlight = false },
        Event.FileDropped(path) => {
            highlight = false
            open_file(path)            // reading it needs `Fs.read`
        },
        _ => {}
    }
}
```

- They come without `listen_input()`: a person who drops a file gives it to the program, so they aren't the keystrokes `Input` guards. Reading the file needs `Fs.read`, as any file does.
- `path` is the file's full path, as the system gives it.
- No `FileHoverEnded` comes after a drop.
- **Wayland** gives no dropped files: none of these events come there.

### Transparency

| Named argument of `window.open` | Default | Gives |
|---|---|---|
| `transparent: Bool` | `false` | Whether what is behind the window shows through where its picture is not opaque |

A transparent window shows its picture with each pixel's opacity: what `std.gpu` (14.24) clears to with `frame.clear(r, g, b, a)` and draws over it. A rounded panel, a shadow, or an overlay draws on a clear of opacity 0:

```kavach
const win = try window.open("Overlay", 400, 300, decorated: false, transparent: true)
const screen = try gpu.screen(win)       // std.gpu (14.24)
const frame = try screen.frame()
frame.clear(0.0, 0.0, 0.0, 0.0)             // all of it shows what is behind
```

- The picture's colors are taken as already multiplied by their opacity, as drawing over a clear of opacity 0 leaves them: a half-transparent red is `(0.5, 0.0, 0.0, 0.5)`.
- It needs a system that puts windows together: Windows, macOS, Wayland, and X11 with a compositor. Where there is none, or the GPU can't show opacity in a window, the window is opaque.
- A window with a title bar keeps the title bar opaque.
- A person's clicks still go to the window where it is transparent.

### The native handle

`win.handle() -> NativeHandle` gives the system's own handle of the window, for native code (10.7) that does what `std.window` doesn't: a web view or a video player inside the window, or a system menu. It needs `Window`.

`NativeHandle` is a record:

| Field | Holds |
|---|---|
| `system: String` | Which windowing system: `Win32`, `X11`, `Wayland` or `AppKit`; `""` once the window is closed |
| `window: Int` | The window: an `HWND` on Win32, the X11 window's id, the `wl_surface` pointer on Wayland, the `NSView` pointer on AppKit |
| `display: Int` | The connection to the system: the `Display` pointer on X11, the `wl_display` pointer on Wayland; 0 on Win32 and AppKit, which have none |

```kavach
const h = win.handle()
if h.system == "Win32" {
    webview.attach(h.window)           // a C library's function, through native code
}
```

- The handle is the window's for as long as it is open. Native code must not use it after `close()`, nor close the window itself.
- What native code does with the window, `std.window` doesn't know: a program that changes the window behind its back gets the events the system gives.

### Owners, popups and modal windows

A dialog, a menu or a list that drops down belongs to another window, its owner.

| Named argument of `window.open` | Default | Gives |
|---|---|---|
| `owner: AppWindow?` | `none` | The window this one belongs to: it closes when its owner closes, and stays above it where the system can |
| `popup: Bool` | `false` | A menu, a list or a tooltip: no title bar or border; on Windows also not in the task bar (the systems differ, below) |
| `modal: Bool` | `false` | A dialog that must be answered first: on Windows its owner takes no input while it is open (the systems differ, below). It needs an `owner` |

```kavach
// A menu just under a button at (x, y) of the editor's window, 24 pixels high.
const menu = try window.open("Menu", 200, 300, owner: editor, popup: true, position: (x: x, y: y + 24))
// A dialog the person answers before going back to the editor.
const ask = try window.open("Save changes?", 400, 160, owner: editor, modal: true, resizable: false)
```

- **Positions count from the owner.** For a window with an owner, `position`, `position()` and `set_position` count from the top-left corner of the owner's inside, so a menu opens where its button is wherever the owner is.
- Closing the owner closes the windows it owns, on every system: their `size()` is `(0, 0)` and they have no more events.
- When a modal window closes, its owner takes input again (on Windows, the one system that blocks it).
- `modal: true` without an `owner` is a contract failure.
- **Windows** keeps an owned window above its owner and hides it while its owner is minimized, and blocks the owner of a modal window. **X11** places a popup where it is asked, above other windows; an owned window that is not a popup is a separate window there, and its owner is not blocked. On **Wayland** and **macOS**, each opens as a separate window, and Wayland places it where it chooses.

## 14.22.4 Desktop preferences

A person chooses how their desktop looks: dark or light, an accent colour, high contrast, less motion, larger text. `window.preferences() -> Preferences` reads what they chose, so a program draws in the same way. It needs `Window`, as these say something about the person. It is a function of the module, so a program can choose its colours before it opens a window.

`Preferences` is a record:

| Field | Holds |
|---|---|
| `theme: Theme` | `Theme.Light` or `Theme.Dark`: the look the person chose for apps |
| `accent: (r: Float, g: Float, b: Float)` | The accent colour, each part from 0 to 1, as `frame.clear` (14.24) takes it |
| `high_contrast: Bool` | Whether a high-contrast look is on: draw with few, strong colours |
| `reduced_motion: Bool` | Whether the person asked for less motion: skip or shorten animations |
| `text_scale: Float` | How much larger to draw text than usual, 1 or more: `1.5` is half as large again |

```kavach
use std.window

fn main() ! WindowError uses Window, Console {
    let p = window.preferences()
    const win = try window.open("Notes", 800, 600)
    while true {
        for e in win.events() {
            match e {
                Event.PreferencesChanged => {
                    p = window.preferences()         // read them again
                },
                Event.Closed => return,
                _ => {}
            }
        }
        const dark = p.theme == Theme.Dark
        print(`dark: {dark}, text {14.0 * p.text_scale} pt`)
    }
}
```

- **`PreferencesChanged`** comes to every open window when any of them changes, without `listen_input()`. It carries nothing: the program calls `preferences()` again.
- **When a change is seen.** The runtime looks when the system says its theme changed, and when a window gets the keyboard back, as it does after a person changes a setting in another program. A change made while a window keeps the keyboard is seen at the next of these.
- **Where a system doesn't say**, a field has its default: `Light`, the accent `(r: 0.0, g: 0.47, b: 0.84)`, no high contrast, no reduced motion, text scale 1. A program with no windows, or on a server, gets these too.
- **Windows** gives all five. **Linux** gives the theme and reduced motion from GTK's settings (`GTK_THEME` and its `settings.ini`); the desktop portal that GNOME and KDE fill is not read yet. **macOS** gives the defaults for now.
- Under `kavach test`, the `Window` fake gives preferences of its own, never the machine's (11.5).

## Open questions

- macOS shows windows only from a program's first thread. Until the runtime gives that thread to the event loop, `window.open` there fails with `Unavailable`.
- A pen's tilt and its buttons.
- For a maintainer's review (14.22.2): the new fields have defaults, so `Event.Key(key: "KeyW", down: true)` still makes a key; momentum scrolling after a touchpad's gesture comes as more `Wheel` events, with no phase of its own; 500 ms and 4 pixels are the systems' usual double-click limits, not each machine's setting.
- For a maintainer's review (14.22.1): `wake()` gives an event of its own, `Woken`, beside the system's `Redraw`, so a program can tell its own wakes from the system's; a program's own "draw again" (`winit`'s `request_redraw`) is left out, as `wake()` covers it. The 50 ms a resize waits for a frame is three frames at 60 Hz. Drawing into a window is `std.gpu` (14.24).
- For a maintainer's review (14.22.3): window settings are named arguments of `window.open` with defaults, not a settings record, as `audio.play` takes its own; sizes and positions are in pixels, as `size()` is, not in points; `0` on a side of `set_min_size` or `set_max_size` removes that side's limit; `Moved` comes without `listen_input()`, as `Resized` does.
- For a maintainer's review (14.22.3): a borderless window is `decorated: false`, as `winit` names it; `start_drag` and `start_resize` hand the move to the system, as each system's own title bar does, rather than the program moving the window at each `MouseMoved`, which lags and can't cross onto another monitor smoothly; `Edge` names the sides by the compass, as `winit` does.
- For a maintainer's review (14.22.3): `Cursor`'s shapes are named as CSS names its cursors, as a user interface built like a web page knows them, and are a closed union, not text; a picture of the program's own as a pointer is left for later; `set_cursor` needs `Window`, not `Input`, as it changes what is shown, not what is read.
- A monitor's work area, the part the task bar and docks leave free, isn't in `Monitor` yet: `winit` 0.30 doesn't give it, and reading it from each system needs `unsafe` Rust, which needs a decision record of its own. Until then a program leaves a margin at the screen's edges.
- For a maintainer's review (14.22.3): `window.monitors()` is a function of the module, not of a window, so a program can choose a screen before it opens one; it needs `Window`; the main monitor comes first.
- For a maintainer's review (14.22.3): dropped files come without `listen_input()`, as a person who drops a file gives it to the program; a drop gives paths, not the files' bytes, so reading them still needs `Fs.read`; text or pictures dragged from another program, and the place of the pointer during a drag, are left for later.
- For a maintainer's review (14.22.3): `transparent` is chosen at `open` only, as some systems choose a window's pixel format when they make it; a transparent window's picture is shown as premultiplied, as drawing over a clear of opacity 0 leaves it; clicks on its transparent parts still go to it (letting them through is left for later).
- For a maintainer's review (14.22.3): `handle()` gives a record of numbers, not a type only native code can use, so any interop (10.7) can take it; it names the windowing system, as Linux has two; it needs `Window`, as what native code can do with it goes beyond any capability Kavach checks.
- A child window, drawn inside another as one of its parts, isn't offered: `winit` 0.30 makes one only through `unsafe` code. A program draws such a part into its own window instead.
- For a maintainer's review (14.22.3): an owned window's positions count from its owner's inside, so a menu is placed by where its button is; closing an owner closes what it owns in `std.window` itself, so it holds on every system; `popup` and `modal` are flags beside `owner`, not kinds of window, as a popup may also have no owner (a tooltip of its own); `modal` without an owner is a contract failure, not ignored.
- For a maintainer's review (14.22.4, [decision 0155](../../decisions/0155-desktop-preferences.md)): preferences are in `std.window` and need `Window`; the accent is three numbers, not a colour type, until the standard library has one; `PreferencesChanged` carries no values; a change is seen at a theme change or at focus, not at once; Linux reads only GTK's settings, and macOS nothing yet.
