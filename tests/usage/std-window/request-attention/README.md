# std.window.request_attention

`win.request_attention()` asks the person to look at the window, as the system does: its task bar button flashes until the window gets the keyboard, or a dock icon bounces once. It does nothing while the window has the keyboard, and doesn't change the state. It needs `Window`. The fake window shows nothing. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-state-stays](basic-state-stays.kav) | basic | positive | after the keyboard is lost: no state change, no event |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
