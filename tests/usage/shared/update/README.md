# shared.update

`s.update(f)` holds the value's lock, gives `f` the value, stores what `f` gives, and gives the new value; the result may be left unused. Updates from many tasks, on any number of cores, never lose one. The function may not wait. Spec [6.2](../../../../docs/spec/06-memory.md#62-level-2-shared-state), [9.5](../../../../docs/spec/09-concurrency/05-no-data-races.md#95-no-data-races).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-to-a-list](basic-add-to-a-list.kav) | basic | positive | a new list from the old one |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a lambda, a named function, a block lambda, a lambda calling a function |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | the new value in an expression |
| [chain-into-len](chain-into-len.kav) | chain | positive | `len` on the new list |
| [edges-empty-the-list](edges-empty-the-list.kav) | edges | positive | replaced by an empty list |
| [mix-from-many-tasks.matrix.toml](mix-from-many-tasks.matrix.toml) | mix | positive, matrix | every spawn kind × `update` or `update_with` × three loads, on 1, 2 and all cores, repeated 20 times |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 8 rows | with `continue`, a lambda keeping a local, record `with`, a dict, the new value in an `if`, a `match` on a union, an optional with `??`, tasks of a function that can fail |
| [mix-in-a-test-block](mix-in-a-test-block.kav) | mix | positive | in a `test` block with `assert`, and in `main` |
| [misuse-gives-the-wrong-type](misuse-gives-the-wrong-type.kav) | misuse | negative | text for an `Int` |
| [recipes-shared-event-log](recipes-shared-event-log.kav) | recipes | positive | tasks add lines to one log |
| [recipes-requests-allowed-per-user](recipes-requests-allowed-per-user.kav) | recipes | positive | a rate limit counted per user |
| [recipes-best-score-of-the-players](recipes-best-score-of-the-players.kav) | recipes | positive | the best score kept by every player's task |
| n/a | stages | | [mix-from-many-tasks.matrix.toml](mix-from-many-tasks.matrix.toml) already runs every stage on 1, 2 and all cores, repeated |
| n/a | forms | | one way to write it: a method call |
| n/a | layout | | made by the tool from the other cases |
| [../get/types.matrix.toml](../get/types.matrix.toml) | types | positive, matrix | a new value of each built-in value type |
| n/a | places | | a method call goes wherever its `Shared` does; update's [mix-from-many-tasks.matrix.toml](../update/mix-from-many-tasks.matrix.toml) runs it in tasks of every spawn kind |
| [fails-inside-its-own-update](fails-inside-its-own-update.kav) | fails | failure | an `update` inside its own `update` panics |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md), [09-concurrency](../../../conformance/09-concurrency/README.md)): `shared-updates-never-lose-one`, `shared-update-gives-a-result`, the `update-cant-*` files (no waits inside), `update-inside-its-own-update-panics`, `crossed-updates-never-wait-for-ever`, `another-tasks-update-waits-for-the-lock`, `a-panic-inside-update-lets-the-value-go`, `tasks-share-a-shared-value`.
