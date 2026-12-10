# while

`while cond { … }` repeats while a `Bool` condition holds; `while true { … }` is an endless loop.

Spec: [4.5 while](../../../../docs/spec/04-control-flow.md#45-while). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-countdown](basic-countdown.kav) | basic | positive | while repeats its body while its condition holds. |
| [forms-condition-with-and](forms-condition-with-and.kav) | forms | positive | A while condition may join two tests with `and`. |
| [forms-endless-with-break](forms-endless-with-break.kav) | forms | positive | `while true` is an endless loop that a break leaves. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 13 rows | the condition from a comparison, a chain, a `let`, `not`, a method, a call, a field, an item, `and`/`or`, `!= none`, an `if`, a `match`, `??` |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, each | a `let` of every non-float type from values.toml compared with `!=` until it is equal |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 10 rows | while in while, in `for`, in `if`, in a `match` arm, in a block's value; `for`, `if`, `match` inside it; labeled `break` and `continue` from an inner while |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | in a method, a lambda's block, a task, a `match` arm's block, an `if` branch, a function a module constant calls |
| [places-function-return](places-function-return.kav) | places | positive | A return inside a while loop leaves the loop and gives the function's result. |
| [mix-drain-a-list](mix-drain-a-list.kav) | mix | positive | A while loop takes items off the end of a list with pop until it is empty. |
| [misuse-int-condition](misuse-int-condition.kav) | misuse | negative | A while condition must be a Bool: a count is not true or false. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | no round, one round, 100,000 rounds, the condition worked out before each round, counting up to the largest `Int8` |
| [recipes-years-to-double](recipes-years-to-double.kav) | recipes | positive | A while loop adds yearly interest in whole rupees until savings have doubled, and counts the years. |
| [stages-tested-let-is-not-known](stages-tested-let-is-not-known.kav) | stages | failure | A let a while tests and changes is no longer a known value after the loop, so a division by it is not refused while compiling and panics while running when the loop never ran. |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | a condition broken after `and`, in parentheses before it, a method on the next line, comments in the body, `while true` with a condition over lines before `break` |
| [layout-brace-on-the-next-line](layout-brace-on-the-next-line.kav) | layout | negative | the `{` on the line after the condition ends the statement (1.1) |
| n/a | chain | | a `while` is a statement and gives no value (4.5), so nothing chains on it; a condition that chains calls is in [inputs.cases.toml](inputs.cases.toml) |
| n/a | fails | | 4.5 gives `while` no failure of its own: a panic in its condition or body stops it as any panic does (5.6), as [stages-tested-let-is-not-known](stages-tested-let-is-not-known.kav) shows |
