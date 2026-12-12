# std.window.set_menu

`win.set_menu(items: [MenuItem]) ! WindowError` gives the window the system's menu bar, in place of the one before; `set_menu([])` takes it away. `MenuItem` is `Item(id:, label:, shortcut:, enabled:, checked:)`, `Submenu(label:, items:, enabled:)` or `Separator`. A pick comes as `Event.MenuChosen(id)`. The program keeps the menu's state and sets it again. It needs `Window`. Linux and macOS have no menus yet, and fail with `WindowError.Unavailable`. Spec [14.22.9](../../../../docs/spec/14-standard-library/22-window/09-menus.md).

The case runs under the fake window, which accepts the menu and shows nothing (11.8).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-menu-from-the-programs-state](basic-menu-from-the-programs-state.kav) | basic | positive | a menu made from the editor's state, set again after a scripted pick |
| [conformance: window-menu-chosen-comes-as-scripted](../../../conformance/14-standard-library/window-menu-chosen-comes-as-scripted.kav) | basic | conformance | scripted picks come in order: already a conformance test, linked, not copied |
| [conformance: window-menus-fake-shows-nothing](../../../conformance/14-standard-library/window-menus-fake-shows-nothing.kav) | basic | conformance | every kind of item, an empty bar, a closed window |
| [conformance: window-menu-shortcut-is-checked](../../../conformance/14-standard-library/window-menu-shortcut-is-checked.kav) | fails | conformance | `Ctrl+S` breaks the contract |
| [conformance: window-menus-need-window](../../../conformance/14-standard-library/window-menus-need-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
