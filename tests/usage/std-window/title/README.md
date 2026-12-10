# std.window.title

`win.title() -> String` gives the title `win.set_title(title)` last gave the window, or the one it opened with. It is kept by `std.window`, not read from the system, so it is the same under the fake window and after `close()`. Both need `Window`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reads-what-was-set](basic-reads-what-was-set.kav) | basic | positive | the opening title, then the one set |
| [edges-after-close-and-unicode](edges-after-close-and-unicode.kav) | edges | positive | an empty title, a Japanese and Cyrillic title, after `close()` |
| [nest-title-in-text](nest-title-in-text.kav) | nest | positive | in a template and a comparison |
| [misuse-set-title-takes-text](misuse-set-title-takes-text.kav) | misuse | negative | a number as the title |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 2 rows | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 2 rows | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 2 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 2 rows | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [recipes-an-editor-menu-and-its-commands](../set-menu/recipes-an-editor-menu-and-its-commands.kav) | recipes | positive | a small real task that uses it |
| n/a | chain | | `title()` gives a `String`, whose methods the `string` group covers, and `set_title` gives nothing |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
