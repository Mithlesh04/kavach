# on

`on` before a `for` says where its rounds run: `on cores` (all the program's cores), `on cores(n)` (at most `n`), `on threads(n)` (waiting work, at most `n` rounds at once). Either way the loop gives the one-core result. `on` before a value works the value out with library work on those cores, and gives the same value. Spec [4.9](../../../../docs/spec/04-control-flow.md#49-where-a-loop-runs).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sum-of-prices](basic-sum-of-prices.kav) | basic | positive | `total +=` in an `on cores` loop |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive, matrix | every loop form × label × way of adding × 0, 1, 1000 rounds, on 1, 2 and all cores |
| [forms-before-a-value.cases.toml](forms-before-a-value.cases.toml) | forms | positive, 3 rows | `on cores` before a float sum gives the same bits |
| n/a | layout | | made by the tool |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 11 rows | the count written, from a `const`, a `let`, a call, an expression; bare `cores`; `threads` written and from a call; over a range and `enumerate` |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | each round writes its own slot of a list of every type in values.toml, on `cores`, `cores(2)` and `threads(2)`, on 1, 2 and all cores |
| [nest.matrix.toml](nest.matrix.toml) | nest | positive, matrix | an `on` loop, or a plain one, inside each kind of `on` loop, adding into the round's own `let` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | the value `on` works out, in parentheses, then `first`, `map`, an index, arithmetic |
| [places-inside-a-task](places-inside-a-task.kav) | places | positive | an `on cores` loop inside a `spawn cores` task |
| [mix-break-and-continue](mix-break-and-continue.kav) | mix | positive | `continue` and `break` as on one core |
| [mix-return-first-match.matrix.toml](mix-return-first-match.matrix.toml) | mix | positive, matrix | `return` gives the first index in order, repeated |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | more cores or threads than exist, one core, one round, no round, the largest `Int` total, negative numbers |
| [misuse-writes-another-rounds-slot](misuse-writes-another-rounds-slot.kav) | misuse | negative | `out[i + 1]` is another round's slot |
| [misuse-pushes-to-an-outer-list](misuse-pushes-to-an-outer-list.kav) | misuse | negative | `push` changes a list every round shares |
| [misuse-cores-count-of-zero](misuse-cores-count-of-zero.kav) | misuse | negative | `on cores(0)`, written or a const |
| [fails-a-round-panics](fails-a-round-panics.kav) | fails | failure | a division by zero in a round panics |
| [recipes-check-each-order](recipes-check-each-order.kav) | recipes | positive | `on threads` rounds print in round order |
| [conformance: on-cores-count-of-zero-is-an-error, on-cores-count-under-one-panics](../../../conformance/04-control-flow/README.md) | stages | conformance | a count written as 0 is a compile error; one worked out while running panics. [forms.matrix.toml](forms.matrix.toml) runs every stage on 1, 2 and all cores |

Already in the conformance tests ([tests/conformance/04-control-flow](../../../conformance/04-control-flow/README.md)): the `on-cores-*` and `on-threads-*` files, among them printing, float sums, a list written two ways, a row width that can change, a `Shared` change, counts of zero, rows of a grid, the `enumerate` index, at most `n` rounds and `[run] threads`; and `on-before-a-value-gives-the-same-value`.

Not written: `on` before a value whose chain is not in parentheses (`on cores xs.sort().len()`), as 4.9 doesn't say whether the chain is part of the value it covers; `while` with `on` (the spec says it can't take `on`, but not whether that is a syntax error or a checker error). `on threads(0)` is in [misuse-threads-count-of-zero](misuse-threads-count-of-zero.kav), and a `const` count of 0, which counts as written as a number, in [stages-count-from-a-const](stages-count-from-a-const.kav).
