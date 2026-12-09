# spawn

`spawn` starts a task and gives a `Task<T>`; `.wait()` gives its result as `T ! Error`. The call's arguments are worked out at the spawn. `spawn thread` and `spawn cores` choose how the task runs and take the same things: a call or a block. A program prints the same whichever is chosen. Spec [9.1](../../../../docs/spec/09-concurrency/01-tasks.md#91-tasks), [9.8](../../../../docs/spec/09-concurrency/08-how-tasks-run.md#98-how-tasks-run). `spawn process` has its own folder, [spawn-process](../spawn-process/README.md), as its rules differ.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-then-wait](basic-call-then-wait.kav) | basic | positive | spawn a call, wait for its value |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive, matrix | plain, `thread` and `cores` × call, block, method call, worked-out function × const or typed; run on 1, 2 and all cores |
| n/a | layout | | made by the tool |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | each arm spawns its own task |
| [places-inside-another-task](places-inside-another-task.kav) | places | positive | a task spawns and waits for tasks of its own |
| [mix-with-catch-fallback](mix-with-catch-fallback.kav) | mix | failure | a task's error caught at the wait |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, matrix | 0, 1, 2 and 1000 tasks of each kind, repeated |
| [misuse-arithmetic-on-the-task](misuse-arithmetic-on-the-task.kav) | misuse | negative | `spawn f(x) * 10` multiplies a task |
| [misuse-task-used-as-its-value](misuse-task-used-as-its-value.kav) | misuse | negative | a `Task` is not its value |
| [fails-error-passed-on-with-try](fails-error-passed-on-with-try.kav) | fails | failure | `try` on a failed wait ends `main` with exit code 1 |
| [recipes-load-a-dashboard](recipes-load-a-dashboard.kav) | recipes | positive | two parts worked out at once |
| [stages-same-at-every-core-count.matrix.toml](stages-same-at-every-core-count.matrix.toml) | stages | positive, matrix | plain, `thread` and `cores` tasks summing squares print the same in run and build, on 1, 2 and all cores |
| [stages-thread-prints-in-its-turn](stages-thread-prints-in-its-turn.kav) | stages | positive | a `spawn thread` task a build lets compute ahead still prints in its turn |

Already in the conformance tests, not repeated here ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `spawn-and-wait`, `spawn-takes-its-arguments-when-it-starts`, `a-spawned-function-is-worked-out-at-the-spawn`, `a-spawned-call-through-optional-runs-in-the-task`, `a-spawn-alone-is-waited-for-by-nobody`, `each-spawn-in-a-loop-copies-that-rounds-values`, `each-spawn-chooses-how-it-runs`, `a-panic-stops-only-its-task`, `functions-wait-for-their-tasks`, `tasks-take-turns`.
