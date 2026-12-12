# std.window.set_decorated

`win.set_decorated(on)` says whether the system draws the window's title bar and border; `window.open` takes it as `decorated: Bool = true`, and `false` makes a borderless window. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#borderless-windows).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-border-given-back](basic-border-given-back.kav) | basic | positive | borderless, then bordered; the inside keeps its size |
| [conformance: window-borderless-windows-can-get-a-border-back](../../../conformance/14-standard-library/window-borderless-windows-can-get-a-border-back.kav) | basic | conformance | on a real window: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
