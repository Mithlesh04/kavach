# std-window

Usage tests for `std.window` ([spec 14.22](../../../docs/spec/14-standard-library/22-window/README.md)): windows, their events, monitors, desktop preferences, pixels, menus, accessibility and dragging out. Every case runs under `kavach test` against the fake window (`with Window = fake`, spec [11.8](../../../docs/spec/11-testing/08-hand-written-tests.md)) or is a compile error, so nothing is shown on the machine and nothing reads its real screen.

| Item | Covers | Cases |
|---|---|---|
| [open](open/README.md) | `window.open` and its named settings | 5 |
| [title](title/README.md) | `win.title`, `win.set_title` | 4 |
| [set-size](set-size/README.md) | `win.set_size` and the size limits | 4 |
| [events](events/README.md) | `win.events`, `Event`, scripted events | 4 |
| [wake](wake/README.md) | `win.wake`, `Woken` | 4 |
| [monitors](monitors/README.md) | `window.monitors` | 5 |
| [preferences](preferences/README.md) | `window.preferences` | 4 |
| [present](present/README.md) | `win.present` | 3 |
| [maximize](maximize/README.md) | `win.maximize` | 1 |
| [minimize](minimize/README.md) | `win.minimize` | 1 |
| [restore](restore/README.md) | `win.restore`, the spec's `title_bar_pressed` | 1 |
| [request-attention](request-attention/README.md) | `win.request_attention` | 1 |
| [state](state/README.md) | `win.state`, `WindowState`, `StateChanged` | 2 |
| [set-fullscreen](set-fullscreen/README.md) | `win.set_fullscreen` | 1 |
| [set-always-on-top](set-always-on-top/README.md) | `win.set_always_on_top`, `always_on_top:` | 1 |
| [set-resizable](set-resizable/README.md) | `win.set_resizable` | 1 |
| [set-min-size](set-min-size/README.md) | `win.set_min_size` | 1 |
| [set-max-size](set-max-size/README.md) | `win.set_max_size` | 1 |
| [set-decorated](set-decorated/README.md) | `win.set_decorated`, `decorated:` | 1 |
| [start-drag](start-drag/README.md) | `win.start_drag` | 1 |
| [start-resize](start-resize/README.md) | `win.start_resize`, `Edge`, the spec's `pressed` | 1 |
| [set-cursor](set-cursor/README.md) | `win.set_cursor`, `win.cursor`, the spec's `hovered` | 1 |
| [set-text-input](set-text-input/README.md) | `win.set_text_input`, `Composing` | 1 |
| [lock-cursor](lock-cursor/README.md) | `win.lock_cursor` | 1 |
| [run](run/README.md) | `win.run` | 1 |
| [set-caret](set-caret/README.md) | `win.set_caret` | 1 |
| [start-drag-out](start-drag-out/README.md) | `win.start_drag_out`, `DragOutcome` | 1 |
| [set-accessibility](set-accessibility/README.md) | `win.set_accessibility`, `AccessNode`, `AccessRole`, `AccessState` | 1 |
| [update-accessibility](update-accessibility/README.md) | `win.update_accessibility`, `AccessAction` | 1 |
| [accessibility](accessibility/README.md) | `win.accessibility` | 1 |
| [set-menu](set-menu/README.md) | `win.set_menu`, `MenuItem`, `MenuChosen` | 1 |
| [show-menu](show-menu/README.md) | `win.show_menu` | 1 |
| [size](size/README.md) | `win.size` | 1 |
| [scale](scale/README.md) | `win.scale` | 1 |
| [number](number/README.md) | `win.number` | 1 |
| [close](close/README.md) | `win.close` | 1 |
| [position](position/README.md) | `win.position` | 1 |
| [set-position](set-position/README.md) | `win.set_position`, `Moved` | 1 |

`std.window` is experimental (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)), so the items above have `basic` cases only.
