# 14.22.3 Windows for applications

Tools, editors, charts and user interfaces want more say over their windows than a game does: where a window is, how big it may get, its own title bar, the pointer's shape. `window.open` takes these as named arguments, each with a default, and the window's methods change them later. Each needs `Window`.

```kavach
const win = try window.open("Editor", 1200, 800, position: (x: 100, y: 80), min_size: (width: 640, height: 400))
win.set_max_size(1920, 1080)
```

## Size and position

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

## Borderless windows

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

## Pointer shapes

`win.set_cursor(cursor: Cursor)` sets the pointer's shape while it is over the window: an I-beam over text, a hand over a link, arrows on an edge that resizes. A window starts with `Default`, and keeps a shape until it is set again. `win.cursor() -> Cursor` gives the shape last set, `Default` at first.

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

hovered(win, true)
print(win.cursor())                     // Text
```

- Each system draws its own shapes. A shape it doesn't have shows as the nearest it has.
- `Hidden` only hides the pointer. Unlike `lock_cursor` (14.22), it doesn't keep the pointer in the window, so it needs no `Input`.

## Monitors

`window.monitors() -> [Monitor]` gives the screens connected to the machine, the main one first, so a program can place a window on one, or size it to fit. It needs `Window`, and gives `[]` where the system shows no windows.

`Monitor` is a record:

| Field | Holds |
|---|---|
| `name: String` | The name the system gives the screen, `""` where it gives none |
| `x: Int`, `y: Int` | Where its top-left corner is, in pixels on the desktop |
| `width: Int`, `height: Int` | Its size, in pixels |
| `scale: Float` | How many pixels make one point on it, as `win.scale()` says for a window on it |
| `main: Bool` | Whether it is the main screen, whose top-left corner is the desktop's `(0, 0)` |
| `work: (x: Int, y: Int, width: Int, height: Int)` | Its work area: the part the task bar and docks leave free, in pixels on the desktop, as `x` and `y` are. The whole screen where the system doesn't say |
| `refresh_hz: Float` | How many times a second it shows a new picture, as `60.0` or `59.94`; `0.0` where the system doesn't say |

```kavach
const screens = window.monitors()
if let m = screens.first() {
    // In the middle of the main screen's free part, clear of the task bar.
    const free = m.work
    const win = try window.open("Centered", 800, 600, position: (x: free.x + (free.width - 800) / 2, y: free.y + (free.height - 600) / 2))
}
```

- The list is read when `monitors()` is called: call it again after a screen is connected or taken away, or the task bar is moved.
- **Wayland** names no main screen: there, `main` is `false` for each.
- The work area lies inside the screen. Windows says where it is. On Linux and macOS it is the whole screen for now: a program there leaves a margin at the edges.

## Dropped files

A person can drag files from a file manager onto a window. Three events tell the program:

| `Event` | When |
|---|---|
| `FileHovered(path: String, x: Float = 0.0, y: Float = 0.0)` | A file being dragged is over the window at `x`, `y`: one event for each file dragged |
| `FileDropped(path: String, x: Float = 0.0, y: Float = 0.0)` | The file was dropped on the window at `x`, `y`: one event for each file |
| `FileHoverEnded` | The files dragged left the window, or the drag was given up, without a drop |

```kavach
for e in win.events() {
    match e {
        Event.FileHovered(_) => { highlight = true },
        Event.FileHoverEnded => { highlight = false },
        Event.FileDropped(path, x, y) => {
            highlight = false
            open_file(path, x, y)      // reading it needs `Fs.read`
        },
        _ => {}
    }
}
```

- They come without `listen_input()`: a person who drops a file gives it to the program, so they aren't the keystrokes `Input` guards. Reading the file needs `Fs.read`, as any file does.
- `path` is the file's full path, as the system gives it.
- `x` and `y` are where the pointer is, in pixels from the window's top left, as `MouseMoved` gives them: so a program can tell which part of the window a file is over, or was dropped on. Every file of one drag has the same place. `FileHovered` comes when the files come over the window, not at each move over it.
- No `FileHoverEnded` comes after a drop.
- **Wayland** gives no dropped files: none of these events come there.

## Transparency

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

## The native handle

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

## Owners, popups and modal windows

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

## Held buttons and input methods

While a mouse button is held, the window keeps the pointer: `MouseMoved` still comes when the pointer goes past the window's edge, with places outside it (below 0, or past its size), and `MouseButton` with `down: false` comes when the button is let go, even out there. So a slider or a selection the person drags doesn't stop at the edge.

```kavach
match e {
    Event.MouseMoved(x, _) if dragging => { value = x / width },   // below 0, or past 1, outside
    Event.MouseButton(0, false) => { dragging = false },
    _ => {}
}
```

- `MouseLeft` still comes when the pointer leaves, and `MouseEntered` when it comes back.
- This is so on **Windows** and **X11**. **Wayland** leaves it to the compositor (Open questions).

While an input method composes (14.22.2), the keys it takes are its own:

- On **Windows**, `Key` still comes for each of them, with `name` `"Process"`: a program shouldn't act on keys while `Composing` shows text.
- On **X11**, no `Key` comes for them.
- **Wayland** leaves it to the compositor (Open questions).
