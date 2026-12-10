# std.window.restore

`win.restore()` gives the window back its own size and place: out of the task bar, out of maximized and out of full screen. Its state is then `Normal`; a call that changes nothing gives no `StateChanged`. It needs `Window`. The case is the spec's `title_bar_pressed`: a title bar the program draws itself, with minimize, maximize or restore, and close. Spec [14.22.6](../../../../docs/spec/14-standard-library/22-window/06-window-state.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-title-bar-buttons](basic-title-bar-buttons.kav) | basic | positive | the spec's `title_bar_pressed`: maximize, restore, minimize, close |
| [conformance: window-state-calls-on-a-closed-window-do-nothing](../../../conformance/14-standard-library/window-state-calls-on-a-closed-window-do-nothing.kav) | basic | conformance | a closed window stays `Normal`: already a conformance test, linked, not copied |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 3 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-player-that-pauses-while-minimized](../state/recipes-a-player-that-pauses-while-minimized.kav) | recipes | positive | a small real task that uses it |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | types | | it takes nothing and gives nothing |
| n/a | nest | | it takes nothing and gives nothing, so it is neither inside an expression nor has one inside it |
| n/a | chain | | it gives nothing to chain from |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
