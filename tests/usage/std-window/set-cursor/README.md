# std.window.set_cursor

`win.set_cursor(cursor: Cursor)` sets the pointer's shape while it is over the window, named as CSS names its cursors: `Default`, `Pointer`, `Text`, the resize arrows, `Hidden` and the rest. `win.cursor()` gives the shape last set, `Default` at first, on the fake window as on a real one. It needs `Window`, not `Input`. The case is the spec's `hovered`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#pointer-shapes).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-hovered](basic-hovered.kav) | basic | positive | the spec's `hovered`: `Text` over text, `Default` elsewhere |
| [conformance: window-pointer-shape-needs-window](../../../conformance/14-standard-library/window-pointer-shape-needs-window.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
