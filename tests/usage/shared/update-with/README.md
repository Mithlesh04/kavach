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
| n/a | stages | | update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) runs `update_with` at every stage on 1, 2 and all cores |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): `shared-update-gives-a-result`, `update-results-come-back-from-tasks`.
