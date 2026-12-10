# std.window.set_cursor

`win.set_cursor(cursor: Cursor)` sets the pointer's shape while it is over the window, named as CSS names its cursors: `Default`, `Pointer`, `Text`, the resize arrows, `Hidden` and the rest. `win.cursor()` gives the shape last set, `Default` at first, on the fake window as on a real one. It needs `Window`, not `Input`. The case is the spec's `hovered`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#pointer-shapes).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-hovered](basic-hovered.kav) | basic | positive | the spec's `hovered`: `Text` over text, `Default` elsewhere |
| [conformance: window-pointer-shape-needs-window](../../../conformance/14-standard-library/window-pointer-shape-needs-window.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 2 rows | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 21 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-result-as-another-type.cases.toml](../misuse-result-as-another-type.cases.toml) | misuse | negative, 1 row | its result used as another type |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-camera-that-follows-the-mouse](../lock-cursor/recipes-a-camera-that-follows-the-mouse.kav) | recipes | positive | a small real task that uses it |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
