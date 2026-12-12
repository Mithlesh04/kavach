# std.window.start_drag

`win.start_drag()` hands the window's move to the system, which moves it with the pointer until the left button is let go: for a title bar the program draws itself. It is called right after the left button's `MouseButton` event, while the button is down. It needs `Window`; `Input` reads the button. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#borderless-windows).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-press-on-the-title-bar](basic-press-on-the-title-bar.kav) | basic | positive | a press in the top 32 pixels, from scripted events |
| [conformance: window-dragging-a-window-needs-window](../../../conformance/14-standard-library/window-dragging-a-window-needs-window.kav) | misuse | conformance | a function with only `Input`: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
