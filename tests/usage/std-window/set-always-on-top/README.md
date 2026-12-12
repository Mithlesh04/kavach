# std.window.set_always_on_top

`win.set_always_on_top(on)` says whether the window stays above other windows; `window.open` takes it as `always_on_top: Bool = false`. It needs `Window`. Wayland does nothing with it. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-opened-on-top-then-not](basic-opened-on-top-then-not.kav) | basic | positive | opened on top, then let go behind |
| [conformance: window-size-and-position-can-change](../../../conformance/14-standard-library/window-size-and-position-can-change.kav) | basic | conformance | on a real window, with the other settings: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
