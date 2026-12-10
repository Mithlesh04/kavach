# std.window.state

`win.state() -> WindowState` says what the window is now: `Normal`, `Minimized`, `Maximized` or `Fullscreen`. A `StateChanged(state)` event comes at each change, whoever made it, so a program keeps its own title bar's buttons up to date from the events. It needs `Window`. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kept-up-from-events](basic-kept-up-from-events.kav) | basic | positive | the spec's maximize button kept from `StateChanged` events |
| [basic-a-closed-window-is-normal](basic-a-closed-window-is-normal.kav) | basic | positive | `Maximized` at once under the fake, `Normal` once closed |
| [conformance: window-state-scripted-change-is-what-state-reads](../../../conformance/14-standard-library/window-state-scripted-change-is-what-state-reads.kav) | basic | conformance | a scripted change is what `state()` reads: already a conformance test, linked, not copied |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 4 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 1 row | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-result-as-another-type.cases.toml](../misuse-result-as-another-type.cases.toml) | misuse | negative, 1 row | its result used as another type |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-player-that-pauses-while-minimized](recipes-a-player-that-pauses-while-minimized.kav) | recipes | positive | a small real task |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | inputs | | it takes no arguments |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
