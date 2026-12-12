# std.window.set_max_size

`win.set_max_size(width, height)` is the largest inside a person can give the window, in pixels; `0` on a side removes that side's limit, and a negative side is a contract failure. `set_size` is kept within it. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#size-and-position).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-side-without-a-limit](basic-a-side-without-a-limit.kav) | basic | positive | both sides capped, then only the height |
| [conformance: window-size-limits-are-not-negative](../../../conformance/14-standard-library/window-size-limits-are-not-negative.kav) | fails | conformance | a negative side: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
