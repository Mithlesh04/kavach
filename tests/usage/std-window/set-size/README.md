# std.window.set_size

`win.set_size(width, height)` asks for an inside of that size in pixels, each side at least 1 (less is a contract failure). The system may give another size, to fit the screen or the window's limits; the `Resized` event that follows says what it got. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-resized-follows](basic-resized-follows.kav) | basic | positive | the size reads back and `Resized` follows |
| [edges-kept-within-max](edges-kept-within-max.kav) | edges | positive | past `max_size`, and 1 by 1 |
| [fails-zero-side](fails-zero-side.kav) | fails | failure | a side of 0 |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a function with only `Input` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 2 rows | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 1 row | contracts broken by values worked out while running |
| [recipes-remember-where-the-window-was](../set-position/recipes-remember-where-the-window-was.kav) | recipes | positive | a small real task that uses it |
| [recipes-limits-from-the-screen](../set-min-size/recipes-limits-from-the-screen.kav) | recipes | positive | a small real task that uses it |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that always breaks its contract |
| n/a | chain | | it gives nothing; its sizes are plain `Int`s |
