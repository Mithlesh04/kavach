# std.window.open

`window.open(title, width, height, resizable:, position:, min_size:, max_size:, always_on_top:, decorated:, transparent:, …) -> AppWindow ! WindowError` opens a window of `width` × `height` pixels, shown at once; it needs `Window`. On a machine with no screen it fails with `Unavailable`. Under `kavach test` with `with Window = fake`, the window lives in memory, at scale 1, and gets no events. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md).

These cases run only against the fake window, so nothing is shown on the machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-window-has-its-size](basic-fake-window-has-its-size.kav) | basic | positive | the size asked, scale 1, no events |
| [basic-owned-window-closes-with-its-owner](basic-owned-window-closes-with-its-owner.kav) | basic | positive | a dialog with `owner:` closes with its owner |
| [inputs-named-settings](inputs-named-settings.kav) | inputs | positive | named settings after the size |
| [chain-open-then-number](chain-open-then-number.kav) | chain | positive | two windows, two numbers |
| [misuse-size-is-whole-pixels](misuse-size-is-whole-pixels.kav) | misuse | negative | a `Float` width |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 5 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | contracts broken by values worked out while running |
| [recipes-a-palette-beside-the-editor](recipes-a-palette-beside-the-editor.kav) | recipes | positive | a small real task |
| [stages-found-only-while-running.cases.toml](../stages-found-only-while-running.cases.toml) | stages | failure, 1 row | a mistake written in the code that is found only while running |
| n/a | edges | | a real window, or `Unavailable` on a machine with no screen, depends on the machine |
