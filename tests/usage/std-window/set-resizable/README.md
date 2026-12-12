# std.window.set_resizable

`win.set_resizable(on)` says whether a person can resize the window by its border; `window.open` takes it as `resizable: Bool = true`. The program's own `set_size` still works. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#size-and-position).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-program-still-resizes](basic-program-still-resizes.kav) | basic | positive | not resizable by a person, resized by `set_size` |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
