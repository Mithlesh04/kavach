# std.window.state

`win.state() -> WindowState` says what the window is now: `Normal`, `Minimized`, `Maximized` or `Fullscreen`. A `StateChanged(state)` event comes at each change, whoever made it, so a program keeps its own title bar's buttons up to date from the events. It needs `Window`. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kept-up-from-events](basic-kept-up-from-events.kav) | basic | positive | the spec's maximize button kept from `StateChanged` events |
| [basic-a-closed-window-is-normal](basic-a-closed-window-is-normal.kav) | basic | positive | `Maximized` at once under the fake, `Normal` once closed |
| [conformance: window-state-scripted-change-is-what-state-reads](../../../conformance/14-standard-library/window-state-scripted-change-is-what-state-reads.kav) | basic | conformance | a scripted change is what `state()` reads: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
