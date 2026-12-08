# 14.22.6 Window state

A program that draws its own title bar (14.22.3) needs the buttons the system's title bar has: minimize, maximize or restore, and close (`close()`, 14.22). These methods ask the system for the others. `state()` says what the window is now, and a `StateChanged` event says when that changes, whoever changed it: the program, or the person through the task bar, a key, or the system's own title bar. Each needs `Window`.

| Method | Gives |
|---|---|
| `win.minimize()` | Puts the window away, into the task bar or the dock |
| `win.maximize()` | Makes it fill the screen it is on, but the task bar; out of full screen and out of the task bar first |
| `win.restore()` | Gives it back its own size and place: out of the task bar, out of maximized and out of full screen |
| `win.hide()` | Takes it off the screen and out of the task bar; its state stays what it was |
| `win.show()` | Shows a hidden window again |
| `win.request_attention()` | Asks the person to look at the window, as the system does: its task bar button flashes until the window gets the keyboard, a dock icon bounces once. It does nothing while the window has the keyboard |
| `win.state() -> WindowState` | What the window is now |

`WindowState` is a union:

| `WindowState` | The window |
|---|---|
| `Normal` | Is shown at its own size and place |
| `Minimized` | Is put away, in the task bar or the dock |
| `Maximized` | Fills the screen it is on, but the task bar |
| `Fullscreen` | Fills the whole screen: `set_fullscreen(true)` (14.22) |

A minimized window is `Minimized`, whatever it was before. One in full screen is `Fullscreen`, even if it was maximized before. So after `restore()` the state is `Normal`, after `maximize()` it is `Maximized`, and after `minimize()` it is `Minimized`.

| `Event` | When |
|---|---|
| `StateChanged(state: WindowState)` | The window's state changed: it is `state` now |

```kavach
/// The left button went down at `x`, `y`. The title bar is the top 32
/// pixels; its right end has three buttons, 40 pixels each:
/// minimize, maximize or restore, and close.
fn title_bar_pressed(win: AppWindow, x: Float, y: Float) uses Window {
    if y >= 32.0 {
        return
    }
    const from_right = Float(win.size().width) - x
    if from_right < 40.0 {
        win.close()
    } else if from_right < 80.0 {
        if win.state() == WindowState.Maximized { win.restore() } else { win.maximize() }
    } else if from_right < 120.0 {
        win.minimize()
    } else {
        win.start_drag()
    }
}
```

The middle button shows a square or two, as the state is. A program keeps it up to date from the events, as the person may maximize the window by a double click on the title bar of a system that does that, or by a key:

```kavach
for e in win.events() {
    match e {
        Event.StateChanged(state) => { maximized = state == WindowState.Maximized },
        _ => {}
    }
}
```

- **The system makes each change.** Windows makes it at once. Other systems may make it a little later, so `state()` right after a call may still give the state before it. The `StateChanged` that follows says when the change came.
- One `StateChanged` comes for each change, in the order of the changes. A call that changes nothing, such as `restore()` on a `Normal` window, gives none.
- A `Resized` usually comes too, as a maximized or restored window has another size. On Windows, a minimized window's inside is `(0, 0)`.
- `StateChanged` comes without `listen_input()`, as `Resized` does.
- `hide()` doesn't change the state, and gives no `StateChanged`. A hidden window gets no input. `show()` on a window that is shown does nothing.
- On a closed window, the methods do nothing, and `state()` gives `Normal`.
- **Wayland** doesn't tell a program that its window is minimized: there, `state()` never gives `Minimized`, and no `StateChanged` comes for it. Wayland can't hide a window either: `hide` and `show` do nothing there. Asking for attention needs a compositor with the `xdg_activation` protocol; on others, it does nothing.
- `window.set_id` and `window.info_id` (14.22) are what they are built on, by the window's number.
- Under `kavach test`, the fake window (11.5) keeps the state as Windows does: each method changes it at once, with a `StateChanged`. Its size changes only in and out of full screen, as `set_fullscreen` changes it. `hide`, `show` and `request_attention` show nothing there. A scripted `StateChanged` (11.8) sets the state `state()` reads.
