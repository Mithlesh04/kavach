# within

`spawn f(x) within d` gives the task `d`, a `Duration`, to finish. When the time is up it stops at its next stop point (a wait, the start of a call, the end of a loop's round), as if cancelled, and `.wait()` fails with `timed out after <ms> ms`. Spec [9.6](../../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md#96-timeouts-and-cancellation).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-finishes-in-time](basic-finishes-in-time.kav) | basic | positive | a task that ends in time gives its value |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive and failure, matrix | every spawn kind × call or block × three ways to write the limit × in time or stuck |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 4 rows | after arguments or a block over lines, the limit over lines in parentheses, a block comment over lines before it |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 2 rows | `within` at the start of the next line, or at the end of a line (1.1) |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | the limit in seconds, ms, minutes, a `const`, a `let`, a whole-number expression with a unit, a call, a sum |
| [inputs-order](inputs-order.kav) | inputs | positive | the arguments are worked out first, then the limit |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a call or a block giving every type from values.toml |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | a limited task in a limited block, in a list, as another's argument, with `.timeout` on its wait, from each branch of an `if` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | waited at once, then methods, waited twice |
| [places-in-a-loop](places-in-a-loop.kav) | places | failure | each round has its own limit |
| [mix-with-drop-cleanup](mix-with-drop-cleanup.kav) | mix | failure | a stopped task runs its `drop` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a day-long limit, a limit in seconds reported in ms, cancelled before its limit, its own error before the limit |
| [misuse-a-number-not-a-duration](misuse-a-number-not-a-duration.kav) | misuse | negative | `within 50` has no unit |
| [fails-try-ends-main](fails-try-ends-main.kav) | fails | failure | the time limit's error ends `main` |
| [recipes-price-or-cached](recipes-price-or-cached.kav) | recipes | positive | the cached price when the live one runs out of time |
| [stages-stuck-task-of-every-kind.matrix.toml](stages-stuck-task-of-every-kind.matrix.toml) | stages | positive, matrix | a stuck plain, `thread` or `cores` task, with or without calls, stopped by its limit in run and build, on 1, 2 and all cores |
| [mix-nested-limits-caught-at-each-level.cases.toml](mix-nested-limits-caught-at-each-level.cases.toml) | mix | positive, 7 rows | limited tasks two and three deep, each level catching: which level runs out and what each sees |
| [mix-nested-limits-passed-up-with-try.cases.toml](mix-nested-limits-passed-up-with-try.cases.toml) | mix | positive, 7 rows | the same with `try` at each level: equal limits, any level shortest, main sees the one error |
| [mix-nested-calls-under-one-limit.cases.toml](mix-nested-calls-under-one-limit.cases.toml) | mix | positive, 5 rows | three calls under one `within`, alone or with a shorter or longer `.timeout` or `within` in the middle |
| [mix-nested-tasks-cancelled-with-the-cut.cases.toml](mix-nested-tasks-cancelled-with-the-cut.cases.toml) | mix | positive, 5 rows | tasks started one or two levels under a limited task, inner limits longer or shorter, the parent cancelled: each task's `drop` runs |
| [mix-nested-handed-out-task-is-cancelled](mix-nested-handed-out-task-is-cancelled.kav) | mix | positive | a limited block hands out its helper, which is cancelled as the block ends |
| [mix-nested-select-after-and-limits.cases.toml](mix-nested-select-after-and-limits.cases.toml) | mix | positive, 4 rows | a `select` with `after` in a limited task: `after` sooner, the limit sooner, `after 0.ms`, no limit |
| [mix-nested-refused.cases.toml](mix-nested-refused.cases.toml) | mix | negative, 5 rows | one call down: the wait not handled, `try` where nothing may fail, a bare number, text or a float as the limit |
| [mix-a-childs-time-limit.cases.toml](mix-a-childs-time-limit.cases.toml) | mix | positive, 4 rows | a child, and a child's child, that only computes; a sooner limit of its own; through `.timeout` |
| [recipes-gather-quotes-each-with-a-limit](recipes-gather-quotes-each-with-a-limit.kav) | recipes | positive | one limit for the whole gathering, a shorter one for each quote |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `a-time-limit-stops-a-stuck-task`.
