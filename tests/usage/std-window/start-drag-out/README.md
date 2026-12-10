# std.window.start_drag_out

`win.start_drag_out(files: [String] = [], text: String = "") -> DragOutcome` starts the system's drag of files, text or both out of the window, waits until the person drops it or gives up, and says how it ended: `Copied`, `Moved`, `Cancelled` or `Unavailable`. Files are only copied; text may be moved. Called with no mouse button held, or with nothing to drag, it gives `Cancelled`. It needs `Window`. Linux and macOS give `Unavailable` for now. Spec [14.22.7](../../../../docs/spec/14-standard-library/22-window/07-dragging-out-and-gestures.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-line-is-kept-unless-moved](basic-a-line-is-kept-unless-moved.kav) | basic | positive | text dragged out of a list, kept when not moved |
| [conformance: window-drag-out-fake-gives-cancelled](../../../conformance/14-standard-library/window-drag-out-fake-gives-cancelled.kav) | basic | conformance | files, text, both, nothing, a closed window: already a conformance test, linked, not copied |
| [conformance: window-drag-out-outcome-kinds](../../../conformance/14-standard-library/window-drag-out-outcome-kinds.kav) | basic | conformance | the four outcomes |
| [conformance: window-drag-out-needs-window](../../../conformance/14-standard-library/window-drag-out-needs-window.kav) | misuse | conformance | without `uses Window` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 2 rows | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 2 rows | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 5 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 3 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-result-as-another-type.cases.toml](../misuse-result-as-another-type.cases.toml) | misuse | negative, 1 row | its result used as another type |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-drag-a-file-row-out](recipes-drag-a-file-row-out.kav) | recipes | positive | a small real task |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
