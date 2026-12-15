# std.window.size

`win.size() -> (width: Int, height: Int)` gives the inside of the window, in pixels; `(0, 0)` once `close()` was called. The fake window has the size it was opened with. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-size-asked-then-zero-after-close](basic-the-size-asked-then-zero-after-close.kav) | basic | positive | the size asked, then `(0, 0)` after `close()` |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-result-as-another-type.cases.toml](../misuse-result-as-another-type.cases.toml) | misuse | negative, 1 row | its result used as another type |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-remember-where-the-window-was](../set-position/recipes-remember-where-the-window-was.kav) | recipes | positive | a small real task that uses it |
| [recipes-limits-from-the-screen](../set-min-size/recipes-limits-from-the-screen.kav) | recipes | positive | a small real task that uses it |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | inputs | | it takes no arguments |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
