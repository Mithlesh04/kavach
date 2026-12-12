# std.window.start_drag_out

`win.start_drag_out(files: [String] = [], text: String = "") -> DragOutcome` starts the system's drag of files, text or both out of the window, waits until the person drops it or gives up, and says how it ended: `Copied`, `Moved`, `Cancelled` or `Unavailable`. Files are only copied; text may be moved. Called with no mouse button held, or with nothing to drag, it gives `Cancelled`. It needs `Window`. Linux and macOS give `Unavailable` for now. Spec [14.22.7](../../../../docs/spec/14-standard-library/22-window/07-dragging-out-and-gestures.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-line-is-kept-unless-moved](basic-a-line-is-kept-unless-moved.kav) | basic | positive | text dragged out of a list, kept when not moved |
| [conformance: window-drag-out-fake-gives-cancelled](../../../conformance/14-standard-library/window-drag-out-fake-gives-cancelled.kav) | basic | conformance | files, text, both, nothing, a closed window: already a conformance test, linked, not copied |
| [conformance: window-drag-out-outcome-kinds](../../../conformance/14-standard-library/window-drag-out-outcome-kinds.kav) | basic | conformance | the four outcomes |
| [conformance: window-drag-out-needs-window](../../../conformance/14-standard-library/window-drag-out-needs-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
