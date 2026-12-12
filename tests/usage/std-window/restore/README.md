# std.window.restore

`win.restore()` gives the window back its own size and place: out of the task bar, out of maximized and out of full screen. Its state is then `Normal`; a call that changes nothing gives no `StateChanged`. It needs `Window`. The case is the spec's `title_bar_pressed`: a title bar the program draws itself, with minimize, maximize or restore, and close. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-title-bar-buttons](basic-title-bar-buttons.kav) | basic | positive | the spec's `title_bar_pressed`: maximize, restore, minimize, close |
| [conformance: window-state-calls-on-a-closed-window-do-nothing](../../../conformance/14-standard-library/window-state-calls-on-a-closed-window-do-nothing.kav) | basic | conformance | a closed window stays `Normal`: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
