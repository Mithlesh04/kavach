# std.window.wake

`win.wake()` makes the window's waiting `events()` give a `Woken` event, from any task: a task that finished work, or a timer, tells the window's loop to look. Several wakes before the events are taken give one `Woken`; on a closed window it does nothing. Spec [14.22.1](../../../../docs/spec/14-standard-library/22-window/01-waking.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wake-gives-woken](basic-wake-gives-woken.kav) | basic | positive | one wake, one `Woken` |
| [places-from-a-task](places-from-a-task.kav) | places | positive | woken from a spawned task |
| [edges-closed-window](edges-closed-window.kav) | edges | positive | a closed window stays quiet |
| [misuse-wake-gives-nothing](misuse-wake-gives-nothing.kav) | misuse | negative | its result kept in a variable |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [recipes-a-download-tells-the-window](recipes-a-download-tells-the-window.kav) | recipes | positive | a small real task |
| n/a | chain | | it takes nothing and gives nothing |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | types | | it takes nothing and gives nothing |
| n/a | nest | | it takes nothing and gives nothing, so it is neither inside an expression nor has one inside it |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |

Already in the conformance tests: several wakes come once, the window waits while other tasks run ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
