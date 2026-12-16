# 11.5 Capabilities are faked automatically

All side effects go through capabilities (chapter 8). Because of that, `kavach test` can replace every capability with a fake and **never** touches the real world.

| Capability | Automatic fake |
|---|---|
| Your own (`Payments`, `Email`, …) | Each call returns a generated success value **or** one of its declared errors, including `Denied`. A body the capability has (8.2) never runs |
| `Fs` | In-memory file system |
| `Net` | Generated responses, timeouts and connection errors; no real network |
| `Clock` | A controlled clock that can jump forward; the machine's zone is `UTC` (14.4) |
| `Env` | Each variable generated, or not set |
| `Random` | Seeded, so every run can be repeated |
| `Console` | Captured output |
| `Ai` | `ask<T>` returns generated values of `T` (11.6); no model is called |
| `Window` | Windows in memory, with generated events that end in `Closed`, and generated desktop preferences; no window is shown |
| `Input` | No real keyboard, mouse or gamepad: their events come from the fake window, and pads are generated |
| `Keychain` | The system's secret store in memory, empty at the start of each case (14.30) |
| `System` | The machine's changes are only those the test scripts (14.25); the person's languages are `["en-US"]` and their region `US` (14.30); the system's fonts are `Noto Sans` and `Noto Sans Mono` at 10 points (14.31.2) |

The built-in fakes in detail:

- `Fs`: each case starts with an empty file system in memory. A file the case didn't write is decided the first time the case reaches it: missing (`NotFound`), or there with generated text; it stays that way for the rest of the case. Writes, appends, folders and removals happen in memory, and folders are made as needed. Like a real disk, the fake one can be full: for some paths, decided the first time the case writes there, every write fails with `Failed(path, "no space left on device")`, so code is tried on what it does when saving fails. It keeps the read-only and permission bits set on a file, which `info` reads back; `set_owner` fails with `Failed`, as on Windows; `symlink` makes a link in memory, which reads what its target holds. `uses Fs("./data")` still limits the paths (8.1).
- `Net`: nothing goes on the network. A `connect` or `connect_tls` either fails with a generated `NetError` (`Refused` or `TimedOut`) or reaches a fake server. The fake server takes what the case writes; a read gives a generated answer, then the end of the stream. A request that starts like HTTP (`GET /path HTTP/1.1`) gets an HTTP response with a generated status (200, 404 or 500) and body, so code built on `std.http` is tried on success and on failure. `connect_unix` is answered as `connect` is. Every `listen` (`listen_tls`, `listen_quic` and `listen_unix` too), `bind` and `connect_quic` fails with `Refused` or `TimedOut`, so `net.free_port()` fails and `net.is_free(port)` gives `false`.
- `Env`: `env(name)` reads no real variable. Each name is decided the first time the case reads it: not set (the call fails), or set to generated text: empty, a word, a number, a URL or `true`. It stays that way for the rest of the case, and is a secret as a real one is (10.13). `cli.args()` gives `[]`. A `test` block's environment is empty instead (11.8).
- `Clock`: every case starts at 2026-01-01 00:00 UTC, and `sleep` moves the clock forward at once instead of waiting. A `test` block chooses its own moment with `time.freeze` ([14.4](../14-standard-library/04-time.md#the-clock-in-tests)).
- `Random`: each `test` block and `example` draws from a seed made from the run's seed and its name, and each generated case from its arguments, so adding a test doesn't change another's numbers ([14.15](../14-standard-library/15-random.md)). A task it spawns draws from a generator of its own, seeded with the next number of the task that spawned it, so what a task draws doesn't depend on the order tasks take turns in.
- `Window`: `window.open` shows nothing. It gives a window in memory of the size asked, at scale 1, on the main of two fake monitors: `window.monitors()` gives `Monitor(name: "Fake", x: 0, y: 0, width: 1920, height: 1080, scale: 1.0, main: true, work: (x: 0, y: 0, width: 1920, height: 1040), refresh_hz: 60.0)`, whose task bar takes 40 pixels at the bottom, then `Monitor(name: "Fake 2", x: 1920, y: 0, width: 2560, height: 1440, scale: 1.0, main: false, work: (x: 1920, y: 0, width: 2560, height: 1440), refresh_hz: 144.0)` on its right. What a setter sets, a getter reads back: `set_size` (kept within the window's smallest and largest size, as a system keeps it), `set_position` and `set_fullscreen` (the main monitor's size, then the size before). A `Resized` or `Moved` event follows each change, as on a real system, and `wake()` gives a `Woken`. `handle()` gives `system: ""`: there is no window for native code. `present` (14.22.5) accepts the pixels and drops them. The system's dialogs (14.30) show nothing: the person cancels, so they give `none`, or `false` for `confirm`. `app.keep_awake` (14.30) does nothing, `app.notify` shows nothing and succeeds, and `app.tray` shows nothing, and its `events` gets no clicks: it closes its channel at once.
- `window.preferences()` (14.22.4) never reads the machine. In a generated case it gives preferences chosen from the case: either theme, one of a few accents, high contrast and reduced motion on or off, a text scale of 1, 1.25, 1.5 or 2, a caret that blinks or doesn't, a wheel step of a page or a few lines, and a few double-click times and distances; they stay the same until a generated `PreferencesChanged`, which chooses new ones. Under `with Window = fake` (11.8) it gives the defaults: `Theme.Light`, the accent `(r: 0.0, g: 0.19, b: 0.66)`, `false`, `false`, `1.0`, and 530, 3, 500 and 4 for the caret, the wheel and the double click.
- The fake window's events are generated from the case: resizes (when it is resizable), focus, `Redraw`, moves, dropped files and `PreferencesChanged`, and after `listen_input()` keys, text, mouse moves, buttons, the wheel, touches and gamepad buttons. Each `events()` gives at least one, and `poll()` may give none. After 0 to 24 of them, decided from the case, `Closed` comes; after it, `events()` and `poll()` give `[]`, as a closed window's do. So a loop that ends on `Closed`, or on no events, always ends.
- Drawing (14.24): `gpu.screen(win)` on a fake window gives a screen whose frames go nowhere: `clear`, `draw` and `show` are accepted and dropped, though an index past the last vertex is still a panic. Canvases, textures and pipelines show nothing on the screen, so they are the real ones: a test draws into a canvas and reads its pixels back. `kavach test` writes the shaders of every pipeline the program makes, as `kavach run` does: in a function, a method or a `test` block alike. A machine with no GPU has no canvas: `gpu.canvas` fails with `Unavailable`.
- `Input`: no real keyboard, mouse or gamepad is read. Keys and the mouse come from the fake window. `input.pads()` gives no pad, or one generated pad, decided from the case; in a `test` block, the pads its scripted pad events connect (11.8). `rumble` does nothing.

What a case finds (files, errors) is decided from its arguments, so the same case finds the same world again when it is shrunk or replayed (11.4).

```kavach
fn save(note: String) -> String ! FsError uses Fs
    ensure result == note
{
    try fs.write_text("notes/today.txt", note)    // in memory, in a test
    try fs.read_text("notes/today.txt")
}
```

So **error paths get tested without you writing them.** If `refund` declares `! PaymentError`, every caller is run once where it returns `Declined` and once where it returns `Unavailable`.

A window's loop is tried the same way. Generated tests call `run_editor` with many event streams, and each ends:

```kavach
fn run_editor(title: String) -> Int ! WindowError uses Window, Input
    ensure result >= 0
{
    const win = try window.open(title, 800, 600)   // in memory, in a test
    win.listen_input()
    let keys = 0
    let open = true
    while open {
        for e in win.events() {
            match e {
                Event.Key(_, true) => {
                    keys += 1
                },
                Event.Closed => {
                    open = false
                },
                _ => {}
            }
        }
    }
    keys
}
```

To check what is drawn, draw into a canvas, which needs no window, and read it back. A function that takes a `Frame` draws into a window's frame and a canvas's alike:

```kavach
fn paint(frame: Frame) uses Window {
    frame.clear(1.0, 0.0, 0.0)
}

test "the background is red" uses Window {
    const canvas = try gpu.canvas(2, 2)
    const frame = try canvas.frame()
    paint(frame)
    frame.show()
    assert canvas.pixels()[0:4] == [255, 0, 0, 255]
}
```

To use a hand-written fake instead, provide it in a `test` block (11.8).
