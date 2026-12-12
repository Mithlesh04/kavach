# std.window.minimize

`win.minimize()` puts the window away, into the task bar or the dock. Its state is then `Minimized`, whatever it was before, and a `StateChanged` event says so. It needs `Window`. Wayland never says a window is minimized. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-put-away](basic-put-away.kav) | basic | positive | `Minimized`, and one `StateChanged` |
| [conformance: window-state-changes-come-in-order](../../../conformance/14-standard-library/window-state-changes-come-in-order.kav) | basic | conformance | one event for each change, in order: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
