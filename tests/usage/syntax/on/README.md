# on

`on` before a `for` says where its rounds run: `on cores` (all the program's cores), `on cores(n)` (at most `n`), `on threads(n)` (waiting work, at most `n` rounds at once). Either way the loop gives the one-core result. `on` before a value works the value out with library work on those cores, and gives the same value. Spec [4.9](../../../../docs/spec/04-control-flow.md#49-where-a-loop-runs).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sum-of-prices](basic-sum-of-prices.kav) | basic | positive | `total +=` in an `on cores` loop |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive, matrix | every loop form × label × way of adding × 0, 1, 1000 rounds, on 1, 2 and all cores |
| [forms-before-a-value.cases.toml](forms-before-a-value.cases.toml) | forms | positive, 3 rows | `on cores` before a float sum gives the same bits |
| n/a | layout | | made by the tool |
| [places-inside-a-task](places-inside-a-task.kav) | places | positive | an `on cores` loop inside a `spawn cores` task |
| [mix-break-and-continue](mix-break-and-continue.kav) | mix | positive | `continue` and `break` as on one core |
| [mix-return-first-match.matrix.toml](mix-return-first-match.matrix.toml) | mix | positive, matrix | `return` gives the first index in order, repeated |
| [misuse-writes-another-rounds-slot](misuse-writes-another-rounds-slot.kav) | misuse | negative | `out[i + 1]` is another round's slot |
| [misuse-pushes-to-an-outer-list](misuse-pushes-to-an-outer-list.kav) | misuse | negative | `push` changes a list every round shares |
| [fails-a-round-panics](fails-a-round-panics.kav) | fails | failure | a division by zero in a round panics |
| [recipes-check-each-order](recipes-check-each-order.kav) | recipes | positive | `on threads` rounds print in round order |
| [conformance: on-cores-count-of-zero-is-an-error, on-cores-count-under-one-panics](../../../conformance/04-control-flow/README.md) | stages | conformance | a count written as 0 is a compile error; one worked out while running panics. [forms.matrix.toml](forms.matrix.toml) runs every stage on 1, 2 and all cores |

Already in the conformance tests ([tests/conformance/04-control-flow](../../../conformance/04-control-flow/README.md)): the `on-cores-*` and `on-threads-*` files, among them printing, float sums, a list written two ways, a row width that can change, a `Shared` change, counts of zero, rows of a grid, the `enumerate` index, at most `n` rounds and `[run] threads`; and `on-before-a-value-gives-the-same-value`.

Not written: `while` with `on` (the spec says it can't take `on`, but not whether that is a syntax error or a checker error), `on threads(0)` written as a number (the count rule is stated for `cores(n)`), and `on cores(n)` with `n` a `const` of 0 (whether a constant counts as written as a number, so a compile error, or as worked out while running, so a panic).
