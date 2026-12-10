# std.window.monitors

`window.monitors() -> [Monitor]` gives the screens connected to the machine, the main one first, so a program can place a window before it opens one. A `Monitor` has `name`, `x`, `y`, `width`, `height`, `scale`, `main`, `work` (the part the task bar leaves free) and `refresh_hz`. It needs `Window`, and gives `[]` where the system shows no windows. The fake window has two monitors. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#monitors), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-monitor](basic-fake-monitor.kav) | basic | positive | the two fake monitors, field by field |
| [chain-centre-a-window](chain-centre-a-window.kav) | chain | positive | the main monitor places a window |
| [basic-centre-in-the-work-area](basic-centre-in-the-work-area.kav) | basic | positive | a window centred in the main monitor's work area |
| [basic-fastest-refresh-rate](basic-fastest-refresh-rate.kav) | basic | positive | the monitor of the highest `refresh_hz` |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a `pub` function without `uses Window` |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-module-functions.cases.toml](../places-module-functions.cases.toml) | places | positive, 12 rows | read in a function, a block, an `if`, a task, a loop and a lambda |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [recipes-limits-from-the-screen](../set-min-size/recipes-limits-from-the-screen.kav) | recipes | positive | a small real task that uses it |
| n/a | inputs, edges | | it takes no arguments; real monitors depend on the machine |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
