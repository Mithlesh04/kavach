# task.wait

`task.wait()` waits for the task to end and gives its result as `T ! Error`: the value, or the task's error (a panic in it comes out as an error too). The result stays in the task, so calling it again gives the same. Spec [9.1](../../../../docs/spec/09-concurrency/01-tasks.md#91-tasks).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-gives-the-result](basic-gives-the-result.kav) | basic | positive | the value of the spawned call |
| [inputs-task-from-a-list](inputs-task-from-a-list.kav) | inputs | positive | tasks taken from a list, waited in any order |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | two waits in one expression |
| [chain-catch-then-join](chain-catch-then-join.kav) | chain | positive | the value feeds `join` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | `none`, empty list, empty text, zero, smallest and largest `Int` |
| [misuse-wait-without-handling](misuse-wait-without-handling.kav) | misuse | negative | the error must be handled |
| [recipes-cheapest-of-several-shops](recipes-cheapest-of-several-shops.kav) | recipes | positive | prices looked up at once, a failed one skipped |
| [recipes-sum-sales-in-chunks](recipes-sum-sales-in-chunks.kav) | recipes | positive | chunks summed on any core, then added |
| [recipes-dashboard-from-two-lookups](recipes-dashboard-from-two-lookups.kav) | recipes | positive | two lookups at once, a failed one passed on |
| n/a | stages | | the same result in run and build at every core count is spawn's [stages matrix](../../syntax/spawn/stages-same-at-every-core-count.matrix.toml) |
| [fails-after-cancel](fails-after-cancel.kav) | fails | positive | wait on a task that cancel stopped fails with the error "the task was cancelled" |
| n/a | forms | | one way to write it: `task.wait()`; a time limit on it, `.wait().timeout(d)`, is in [syntax/timeout](../../syntax/timeout/README.md) |
| n/a | layout | | made by the tool from the other cases |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | each built-in value type from tasks of three spawn kinds |
| n/a | places | | a method call goes wherever its task does; the inputs case waits on tasks taken from a list |
| [mix-after-shared-updates](mix-after-shared-updates.kav) | mix | positive | waits that let `Shared` updates from two tasks be read |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | `ok`/`err` arms after `within`, a time limit then a second wait on a channel, `continue` in a `for`, a generic function, an optional record, a record method, a closed channel, an example |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `spawn-and-wait`, `wait-gives-the-task-error`, `waiting-again-gives-the-same-value`, `waiters-on-other-cores-each-get-the-value`, `waiting-for-a-cancelled-task-fails`, `a-panic-stops-only-its-task`, `timeouts-end-a-wait`.
