# std-window

Usage tests for `std.window` ([spec 14.22](../../../docs/spec/14-standard-library/22-window/README.md)): windows, their events, monitors, desktop preferences and pixels. Every case runs under `kavach test` against the fake window (`with Window = fake`, spec [11.8](../../../docs/spec/11-testing.md#118-hand-written-tests)) or is a compile error, so nothing is shown on the machine and nothing reads its real screen.

| Item | Covers | Cases |
|---|---|---|
| [open](open/README.md) | `window.open` and its named settings | 4 |
| [title](title/README.md) | `win.title`, `win.set_title` | 4 |
| [set-size](set-size/README.md) | `win.set_size` and the size limits | 4 |
| [events](events/README.md) | `win.events`, `Event`, scripted events | 4 |
| [wake](wake/README.md) | `win.wake`, `Woken` | 4 |
| [monitors](monitors/README.md) | `window.monitors` | 3 |
| [preferences](preferences/README.md) | `window.preferences` | 3 |
| [present](present/README.md) | `win.present` | 3 |
