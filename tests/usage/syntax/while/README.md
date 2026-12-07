# while

`while cond { … }` repeats while a `Bool` condition holds; `while true { … }` is an endless loop.

Spec: [4.5 while](../../../../docs/spec/04-control-flow.md#45-while). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-countdown](basic-countdown.kav) | basic | positive | while repeats its body while its condition holds. |
| [forms-condition-with-and](forms-condition-with-and.kav) | forms | positive | A while condition may join two tests with `and`. |
| [forms-endless-with-break](forms-endless-with-break.kav) | forms | positive | `while true` is an endless loop that a break leaves. |
| [places-function-return](places-function-return.kav) | places | positive | A return inside a while loop leaves the loop and gives the function's result. |
| [mix-drain-a-list](mix-drain-a-list.kav) | mix | positive | A while loop takes items off the end of a list with pop until it is empty. |
| [misuse-int-condition](misuse-int-condition.kav) | misuse | negative | A while condition must be a Bool: a count is not true or false. |
| [recipes-years-to-double](recipes-years-to-double.kav) | recipes | positive | A while loop adds yearly interest in whole rupees until savings have doubled, and counts the years. |
| [stages-tested-let-is-not-known](stages-tested-let-is-not-known.kav) | stages | failure | A let a while tests and changes is no longer a known value after the loop, so a division by it is not refused while compiling and panics while running when the loop never ran. |
