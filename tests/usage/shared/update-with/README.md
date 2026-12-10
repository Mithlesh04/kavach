# shared.update_with

`s.update_with(f)` holds the lock like `update`, but `f` gives a pair: the new value and a result. `update_with` stores the new value and gives the result, so a task can take something and know what it took in one step. Spec [6.2](../../../../docs/spec/06-memory.md#62-level-2-shared-state).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reserve-seats](basic-reserve-seats.kav) | basic | positive | take seats only when enough are left |
| n/a | inputs | | takes a function, as `update` does: see [update/inputs.cases.toml](../update/inputs.cases.toml) |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | the result in an expression |
| [chain-into-len](chain-into-len.kav) | chain | positive | `len` on the text it gives |
| [edges-take-from-an-empty-queue](edges-take-from-an-empty-queue.kav) | edges | positive | `none` from an empty queue |
| [misuse-gives-not-a-pair](misuse-gives-not-a-pair.kav) | misuse | negative | the function gives one value, not a pair |
| [recipes-hand-out-tickets](recipes-hand-out-tickets.kav) | recipes | positive | tasks take ticket numbers in turn |
| [recipes-workers-take-from-a-shared-queue](recipes-workers-take-from-a-shared-queue.kav) | recipes | positive | jobs taken from a shared queue |
| [recipes-reserve-stock-for-orders](recipes-reserve-stock-for-orders.kav) | recipes | positive | stock reserved by orders from several tasks |
| n/a | stages | | update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) runs `update_with` at every stage on 1, 2 and all cores |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | the pair's two types are its own: the cases give back a `Bool`, a `String` and an optional; the held value of each type is in get's [types.matrix.toml](../get/types.matrix.toml) |
| n/a | places | | a method call goes wherever its `Shared` does; update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) runs it in tasks of every spawn kind |
| [../update/mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) | mix | positive, matrix | `update` or `update_with` from tasks of every spawn kind |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 6 rows | a queue drained by two tasks with `if let` and `break`, a `Bool` in an `if`, a tuple taken apart, ids for `cores` tasks sorted, before `fail`, a `match` on a union |
| n/a | fails | | 6.2 names the panic of an `update` inside its own `update`; it doesn't say the same of `update_with`, so no case guesses it |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): `shared-update-gives-a-result`, `update-results-come-back-from-tasks`.
