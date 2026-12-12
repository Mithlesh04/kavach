# std.window.start_resize

`win.start_resize(edge: Edge)` hands a resize from that side or corner to the system, which follows the pointer until the left button is let go. `Edge` is `North`, `South`, `East`, `West` and the four corners. It needs `Window`. macOS does nothing with it. The case is the spec's `pressed`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#borderless-windows).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pressed-in-the-corner](basic-pressed-in-the-corner.kav) | basic | positive | the spec's `pressed`: the corner resizes, the top moves |
| [conformance: window-edges-name-sides-and-corners](../../../conformance/14-standard-library/window-edges-name-sides-and-corners.kav) | basic | conformance | every `Edge`: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
