# std.window.set_fullscreen

`win.set_fullscreen(on)` fills the screen the window is on, or leaves it. In full screen the state is `Fullscreen` (14.22.6). The fake window takes its fake monitor's size, 1920 by 1080, then the size before. It needs `Window`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-in-and-out](basic-in-and-out.kav) | basic | positive | the monitor's size and `Fullscreen`, then back |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
