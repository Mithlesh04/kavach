# task.cancel

`task.cancel()` stops a task at its first stop point: a wait, the end of a loop's round, or the start of a function call. Every function it is in returns at once, their `Drop` cleanup runs, and the tasks it spawned are cancelled in turn. Cancelling a task that has ended does nothing. Cancelling is not an error: `catch` doesn't see it. Spec [9.6](../../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md#96-timeouts-and-cancellation).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cancel-before-it-runs](basic-cancel-before-it-runs.kav) | basic | positive | the work never happens; `wait` fails |
| n/a | inputs | | takes nothing |
| n/a | nest | | gives nothing |
| n/a | chain | | gives nothing |
| [edges-cancel-an-ended-task](edges-cancel-an-ended-task.kav) | edges | positive | does nothing to an ended task |
| [edges-cleanup-that-waits](edges-cleanup-that-waits.kav) | edges | positive | a `drop` that waits runs to its end |
| [mix-reaches-the-tasks-it-spawned](mix-reaches-the-tasks-it-spawned.kav) | mix | positive | inner tasks are cancelled and clean up |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 7 rows | a `match` arm, a task waiting on a channel, before `Shared` updates, a producer with no end, a generic function, before a `within` limit, a record field |
| [mix-nested-cancel-each-level.cases.toml](mix-nested-cancel-each-level.cases.toml) | mix | positive, 4 rows | of three nested tasks, main cancels the outer one, the outer cancels the middle one, the middle cancels the leaf, and the outer one is waited on twice after its cancel |
| [mix-nested-cancel-after-every-level-ended](mix-nested-cancel-after-every-level-ended.kav) | mix | positive | cancelling the outer of three nested tasks after they all ended does nothing |
| [mix-the-innermost-call-cleans-up-first](mix-the-innermost-call-cleans-up-first.kav) | mix | positive | the order values drop in across calls |
| [misuse-cancel-gives-nothing](misuse-cancel-gives-nothing.kav) | misuse | negative | no value to store |
| [recipes-keep-the-first-answer](recipes-keep-the-first-answer.kav) | recipes | positive | the slower search is cancelled |
| [recipes-stop-the-checks-after-a-failure](recipes-stop-the-checks-after-a-failure.kav) | recipes | positive | checks still running are cancelled after the first failure |
| [recipes-search-box-drops-old-queries](recipes-search-box-drops-old-queries.kav) | recipes | positive | each new query cancels the search before it |
| [recipes-nested-stop-a-crawl](recipes-nested-stop-a-crawl.kav) | recipes | positive | stopping a crawl stops every fetch it spawned, each counting itself in its cleanup |
| [stages-stuck-task-of-every-kind.matrix.toml](stages-stuck-task-of-every-kind.matrix.toml) | stages | positive, matrix | a stuck task of each kind, with or without calls, cancelled in run and build, on 1, 2 and all cores |
| n/a | forms | | one way to write it: a method call on the task |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | it stops a `Task<T>` of any `T` the same way; [stages-stuck-task-of-every-kind.matrix.toml](stages-stuck-task-of-every-kind.matrix.toml) cancels every spawn kind |
| n/a | places | | a method call goes wherever its task does; the recipes case cancels from the task that spawned it |
| n/a | fails | | cancelling never fails: cancelling an ended task does nothing, and cancelling is not an error `catch` sees (9.6) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `cancel-stops-a-task-that-never-waits`, `cancelled-tasks-stop-at-their-next-wait`, `cancelled-tasks-run-their-cleanup`, `cancelled-tasks-drop-at-once`, `cancelling-is-not-an-error`, `cancel-keeps-errors-of-calls`, `cancel-ends-a-process`, `waiting-for-a-cancelled-task-fails`, `a-failing-function-cancels-its-tasks`.
