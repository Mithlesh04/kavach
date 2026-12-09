# within

`spawn f(x) within d` gives the task `d`, a `Duration`, to finish. When the time is up it stops at its next stop point (a wait, the start of a call, the end of a loop's round), as if cancelled, and `.wait()` fails with `timed out after <ms> ms`. Spec [9.6](../../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md#96-timeouts-and-cancellation).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-finishes-in-time](basic-finishes-in-time.kav) | basic | positive | a task that ends in time gives its value |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive and failure, matrix | every spawn kind × call or block × three ways to write the limit × in time or stuck |
| n/a | layout | | made by the tool |
| [places-in-a-loop](places-in-a-loop.kav) | places | failure | each round has its own limit |
| [mix-with-drop-cleanup](mix-with-drop-cleanup.kav) | mix | failure | a stopped task runs its `drop` |
| [misuse-a-number-not-a-duration](misuse-a-number-not-a-duration.kav) | misuse | negative | `within 50` has no unit |
| [fails-try-ends-main](fails-try-ends-main.kav) | fails | failure | the time limit's error ends `main` |
| [recipes-price-or-cached](recipes-price-or-cached.kav) | recipes | positive | the cached price when the live one runs out of time |
| [stages-stuck-task-of-every-kind.matrix.toml](stages-stuck-task-of-every-kind.matrix.toml) | stages | positive, matrix | a stuck plain, `thread` or `cores` task, with or without calls, stopped by its limit in run and build, on 1, 2 and all cores |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `a-time-limit-stops-a-stuck-task`.
