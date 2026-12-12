# std.window.maximize

`win.maximize()` makes the window fill the screen it is on, but the task bar, taking it out of full screen and out of the task bar first. Its state is then `Maximized`, and a `StateChanged` event says so. It needs `Window`. Under the fake window the state changes at once, and the size stays. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fills-the-screen](basic-fills-the-screen.kav) | basic | positive | `Maximized`, and one `StateChanged` |
| [conformance: window-state-follows-each-call](../../../conformance/14-standard-library/window-state-follows-each-call.kav) | basic | conformance | `maximize()` also leaves full screen: already a conformance test, linked, not copied |
| [conformance: window-state-needs-window](../../../conformance/14-standard-library/window-state-needs-window.kav) | misuse | conformance | a function with only `Input` |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
