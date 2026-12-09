# spawn process

`spawn process f(args)` runs a call of a function in an operating-system process of its own. The arguments and the result are copied in and out, so they can't be `Shared` values, channels, tasks, functions or agents. What it prints comes out in turn, and its error or panic comes out of `.wait()`. Every case here needs `Needs: process`. Spec [9.8](../../../../docs/spec/09-concurrency/08-how-tasks-run.md#98-how-tasks-run).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-in-text-out](basic-text-in-text-out.kav) | basic | positive | text goes in, text comes back |
| n/a | forms | | one form only: a call of a function by its name (9.8) |
| n/a | layout | | made by the tool |
| [types.cases.toml](types.cases.toml) | types | positive, every row of values.toml | each built-in type goes in and comes back the same |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | one process per round, waited for in order |
| [mix-with-union-result](mix-with-union-result.kav) | mix | positive | a union comes back and is matched |
| [misuse-passes-a-function](misuse-passes-a-function.kav) | misuse | negative | a lambda can't go to another process |
| [recipes-parse-reports-apart](recipes-parse-reports-apart.kav) | recipes | positive and failure | each report read in its own process, a failed one falls back |
| [stages-prints-in-its-turn](stages-prints-in-its-turn.kav) | stages | positive | the process's line comes out in its turn, in run and build alike |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `spawn-process-runs-a-call-in-its-own-process`, `spawn-process-takes-a-call` (a block is refused), `spawn-process-refuses-a-shared`, `spawn-process-refuses-a-channel-end`, `spawn-process-passes-bytes`, `a-process-error-comes-out-of-wait`, `a-process-panic-fails-its-task`, `cancel-ends-a-process`.

Not written: `spawn process` of a generic function (an open question in chapter 9).
