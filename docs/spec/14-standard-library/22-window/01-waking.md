# 14.22.1 Waking and drawing again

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
