# std.window.show_menu

`win.show_menu(items: [MenuItem], x: Float, y: Float) ! WindowError` opens the system's menu with its top-left corner at `x`, `y`, in pixels from the window's top left, as `MouseMoved` gives them. It gives back at once: a pick comes as `Event.MenuChosen(id)` among the window's events, and a menu closed with no pick gives none. It needs `Window`. Spec [14.22.9](../../../../docs/spec/14-standard-library/22-window/09-menus.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-click-opens-a-menu](basic-right-click-opens-a-menu.kav) | basic | positive | a menu at the pointer on a right button's release, its pick a later event |
| [conformance: window-menus-fake-shows-nothing](../../../conformance/14-standard-library/window-menus-fake-shows-nothing.kav) | basic | conformance | an empty menu, a closed window: already a conformance test, linked, not copied |
| [conformance: window-menus-need-window](../../../conformance/14-standard-library/window-menus-need-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
