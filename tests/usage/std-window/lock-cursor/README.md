# std.window.lock_cursor

`win.lock_cursor(on)` hides the mouse pointer and keeps it in the window, as a game's camera wants; `Motion` events still come. It needs `Input`. Unlike `set_cursor(Cursor.Hidden)`, it keeps the pointer in the window. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-motion-still-comes](basic-motion-still-comes.kav) | basic | positive | a scripted `Motion` while locked |
| [conformance: window-lock-cursor-needs-input](../../../conformance/14-standard-library/window-lock-cursor-needs-input.kav) | misuse | conformance | a function with only `Window`: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
