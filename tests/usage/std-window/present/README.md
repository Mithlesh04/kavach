# std.window.present

`win.present(pixels: [UInt8], width: Int, height: Int) ! WindowError` shows a picture the program made, four numbers a pixel (red, green, blue, opacity), row by row from the top, with no GPU. The size is a contract: `width` and `height` at least 1, and `pixels.len()` is `width * height * 4`. It needs `Window`. The fake window accepts the pixels and drops them, and still checks the size. Spec [14.22.5](../../../../docs/spec/14-standard-library/22-window/05-pixels.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-takes-an-image](basic-fake-takes-an-image.kav) | basic | positive | an `Image`'s pixels shown |
| [chain-pixels-made-in-a-loop](chain-pixels-made-in-a-loop.kav) | chain | positive | a gradient at the window's size |
| [misuse-pixels-are-uint8](misuse-pixels-are-uint8.kav) | misuse | negative | a `[Int]` of pixels |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 5 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 2 rows | contracts broken by values worked out while running |
| [recipes-a-progress-bar-without-a-gpu](recipes-a-progress-bar-without-a-gpu.kav) | recipes | positive | a small real task |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that always breaks its contract |
