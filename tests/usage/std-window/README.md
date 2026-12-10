# std-window

Usage tests for `std.window` ([spec 14.22](../../../docs/spec/14-standard-library/22-window/README.md)): windows, their events, monitors, desktop preferences, pixels, menus, accessibility and dragging out. Every case runs under `kavach test` against the fake window (`with Window = fake`, spec [11.8](../../../docs/spec/11-testing/08-hand-written-tests.md)) or is a compile error, so nothing is shown on the machine and nothing reads its real screen.

| Item | Covers | Cases |
|---|---|---|
| [open](open/README.md) | `window.open` and its named settings | 6 |
| [title](title/README.md) | `win.title`, `win.set_title` | 4 |
| [set-size](set-size/README.md) | `win.set_size` and the size limits | 4 |
| [events](events/README.md) | `win.events`, `Event`, scripted events | 4 |
| [wake](wake/README.md) | `win.wake`, `Woken` | 5 |
| [monitors](monitors/README.md) | `window.monitors` | 5 |
| [preferences](preferences/README.md) | `window.preferences` | 5 |
| [present](present/README.md) | `win.present` | 4 |
| [maximize](maximize/README.md) | `win.maximize` | 1 |
| [minimize](minimize/README.md) | `win.minimize` | 1 |
| [restore](restore/README.md) | `win.restore`, the spec's `title_bar_pressed` | 1 |
| [request-attention](request-attention/README.md) | `win.request_attention` | 1 |
| [state](state/README.md) | `win.state`, `WindowState`, `StateChanged` | 3 |
| [set-fullscreen](set-fullscreen/README.md) | `win.set_fullscreen` | 2 |
| [set-always-on-top](set-always-on-top/README.md) | `win.set_always_on_top`, `always_on_top:` | 1 |
| [set-resizable](set-resizable/README.md) | `win.set_resizable` | 1 |
| [set-min-size](set-min-size/README.md) | `win.set_min_size` | 2 |
| [set-max-size](set-max-size/README.md) | `win.set_max_size` | 1 |
| [set-decorated](set-decorated/README.md) | `win.set_decorated`, `decorated:` | 1 |
| [start-drag](start-drag/README.md) | `win.start_drag` | 1 |
| [start-resize](start-resize/README.md) | `win.start_resize`, `Edge`, the spec's `pressed` | 2 |
| [set-cursor](set-cursor/README.md) | `win.set_cursor`, `win.cursor`, the spec's `hovered` | 1 |
| [set-text-input](set-text-input/README.md) | `win.set_text_input`, `Composing` | 2 |
| [lock-cursor](lock-cursor/README.md) | `win.lock_cursor` | 2 |
| [run](run/README.md) | `win.run` | 2 |
| [set-caret](set-caret/README.md) | `win.set_caret` | 1 |
| [start-drag-out](start-drag-out/README.md) | `win.start_drag_out`, `DragOutcome` | 2 |
| [set-accessibility](set-accessibility/README.md) | `win.set_accessibility`, `AccessNode`, `AccessRole`, `AccessState` | 2 |
| [update-accessibility](update-accessibility/README.md) | `win.update_accessibility`, `AccessAction` | 1 |
| [accessibility](accessibility/README.md) | `win.accessibility` | 1 |
| [set-menu](set-menu/README.md) | `win.set_menu`, `MenuItem`, `MenuChosen` | 2 |
| [show-menu](show-menu/README.md) | `win.show_menu` | 2 |
| [size](size/README.md) | `win.size` | 1 |
| [scale](scale/README.md) | `win.scale` | 2 |
| [number](number/README.md) | `win.number` | 2 |
| [close](close/README.md) | `win.close` | 1 |
| [position](position/README.md) | `win.position` | 1 |
| [set-position](set-position/README.md) | `win.set_position`, `Moved` | 2 |

`std.window` is experimental (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)); it is still covered in every category (format.md), and its cases are rewritten when it changes. The tables below cover many items at once, one row each; every item's README links the rows that are its own.

| File | Category | Cases | About |
|---|---|---|---|
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 25 | every argument passed by name, and `poll` beside `events` |
| [layout-over-lines.cases.toml](layout-over-lines.cases.toml) | layout | 39 | calls written over lines, with comments, spaces and a tab |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 33 | arguments from variables, expressions and collections; the window from a list, an optional and a tuple |
| [types-every-type.cases.toml](types-every-type.cases.toml) | types | 126 | each type a method takes or gives: every `Cursor`, `Edge`, `WindowState`, `AccessRole`, `AccessState`, `MenuItem` and `Event` |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 30 | getters inside expressions, and calls nested in a method's arguments |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 8 | a getter's result feeding the next call |
| [places-calls-in-functions-loops-and-tasks.cases.toml](places-calls-in-functions-loops-and-tasks.cases.toml) | places | 163 | each method in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](places-reads-in-functions-blocks-and-tasks.cases.toml) | places | 68 | each getter as a value in a function, a block, a branch, an arm, a lambda, a task and a loop |
| [places-module-functions.cases.toml](places-module-functions.cases.toml) | places | 24 | `window.monitors` and `window.preferences` in the same places |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 38 | each item with control flow, optionals, records, collections, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](edges-limits-and-closed-windows.cases.toml) | edges | 46 | the smallest and largest values, nothing given, and calls on a closed window |
| [misuse-needs-capability.cases.toml](misuse-needs-capability.cases.toml) | misuse | 31 | a call where `Window` or `Input` isn't listed |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 32 | arguments missing, extra or of the wrong type |
| [misuse-result-as-another-type.cases.toml](misuse-result-as-another-type.cases.toml) | misuse | 8 | a getter's result used as another type |
| [fails-contracts-broken-while-running.cases.toml](fails-contracts-broken-while-running.cases.toml) | fails | 23 | contracts broken by values worked out while running |
| [stages-known-while-compiling.cases.toml](stages-known-while-compiling.cases.toml) | stages | 4 | a contract a written value always breaks, refused while compiling |
| [stages-found-only-while-running.cases.toml](stages-found-only-while-running.cases.toml) | stages | 5 | written mistakes the spec checks only while running |
