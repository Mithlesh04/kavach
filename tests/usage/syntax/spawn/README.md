# spawn

`spawn` starts a task and gives a `Task<T>`; `.wait()` gives its result as `T ! Error`. The call's arguments are worked out at the spawn. `spawn thread` and `spawn cores` choose how the task runs and take the same things: a call or a block. A program prints the same whichever is chosen. Spec [9.1](../../../../docs/spec/09-concurrency/01-tasks.md#91-tasks), [9.8](../../../../docs/spec/09-concurrency/08-how-tasks-run.md#98-how-tasks-run). `spawn process` has its own folder, [spawn-process](../spawn-process/README.md), as its rules differ.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-then-wait](basic-call-then-wait.kav) | basic | positive | spawn a call, wait for its value |
| [forms.matrix.toml](forms.matrix.toml) | forms | positive, matrix | plain, `thread` and `cores` × call, block, method call, worked-out function × const or typed; run on 1, 2 and all cores |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | a task giving every type of values.toml × 6 layouts (one line, arguments over lines, a block over lines, `.wait()` on the next line, comments in the block, inside parentheses over lines), pairwise |
| [layout-spawn-ends-a-line](layout-spawn-ends-a-line.kav) | layout | negative | a line that ends with `spawn` doesn't continue (1.1) |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | literals, a `let` changed after the spawn, calls as arguments worked out at the spawn, a method call, a block, an expression that is no call, a function value, a function worked out from a call, a block reading one field |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a task giving every type from values.toml, its `Task<T>` written or inferred |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | tasks kept in a list by a `for`, spawned blocks that spawn, three deep, an argument that waits for another task, one task from each branch of an `if` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | `(spawn f()).wait()`, then list methods, two waits giving the same, `try` on the wait then arithmetic |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | each arm spawns its own task |
| [places-inside-another-task](places-inside-another-task.kav) | places | positive | a task spawns and waits for tasks of its own |
| [mix-with-catch-fallback](mix-with-catch-fallback.kav) | mix | failure | a task's error caught at the wait |
| [mix-a-panic-in-the-task-releases-first](mix-a-panic-in-the-task-releases-first.kav) | mix | positive; failure under test | a task that panics runs its `Drop` cleanup before `.wait()` gives the error (interpreter only: Cranelift code runs no `drop` on a panic, 5.6) |
| [mix-nested-places.cases.toml](mix-nested-places.cases.toml) | mix | positive, 8 rows | spawn in a function a task calls, a lambda, a closure over a changed `let`, a method on `self`, a `match` arm inside a task, a loop body inside a task, a recursive function (fib 10), and blocks five deep; the value comes back up through every wait |
| [mix-nested-a-parent-ends-while-children-run.cases.toml](mix-nested-a-parent-ends-while-children-run.cases.toml) | mix | positive, 4 rows | a parent returns (with one child, with two), fails with `fail`, or passes a sibling's error on with `try`, while its child waits for a grandchild: both are cancelled and the grandchild's cleanup runs before the caller goes on |
| [mix-nested-a-computing-child-finishes-after-its-parent-returns](mix-nested-a-computing-child-finishes-after-its-parent-returns.kav) | mix | positive | a child that never waits finishes its work when its parent returns, and the return waits for it |
| [mix-nested-a-parent-panics-while-its-child-waits](mix-nested-a-parent-panics-while-its-child-waits.kav) | mix | failure | a spawned parent panics while its child sleeps: the wait gives `panicked: …`, and the child never wakes |
| [mix-return-and-try-in-a-block.cases.toml](mix-return-and-try-in-a-block.cases.toml) | mix | positive, 4 rows | `return`, `try` and `fail` in a spawned block end the task, not the function |
| [edges.matrix.toml](edges.matrix.toml) | edges | positive, matrix | 0, 1, 2 and 1000 tasks of each kind, repeated |
| [edges-own-values-drop-before-its-tasks](edges-own-values-drop-before-its-tasks.kav) | edges | positive | a function's values drop before the tasks it left running, its parameters after |
| [misuse-arithmetic-on-the-task](misuse-arithmetic-on-the-task.kav) | misuse | negative | `spawn f(x) * 10` multiplies a task |
| [misuse-task-used-as-its-value](misuse-task-used-as-its-value.kav) | misuse | negative | a `Task` is not its value |
| [misuse-nested-an-inner-wait-left-unhandled](misuse-nested-an-inner-wait-left-unhandled.kav) | misuse | negative | inside a spawned block, an inner task's wait used in arithmetic without `catch` |
| [misuse-break-out-of-a-block](misuse-break-out-of-a-block.kav) | misuse | negative | `break` can't leave the block for a loop around it |
| [misuse-a-task-a-lambda-gives-back](misuse-a-task-a-lambda-gives-back.kav) | misuse | warning | a task given back by the lambda that spawned it: a warning |
| [misuse-a-task-stopped-at-its-first-wait](misuse-a-task-stopped-at-its-first-wait.kav) | misuse | warning | a task nobody waits for: a warning |
| [fails-error-passed-on-with-try](fails-error-passed-on-with-try.kav) | fails | failure | `try` on a failed wait ends `main` with exit code 1 |
| [fails-an-argument-panics-in-the-spawning-code](fails-an-argument-panics-in-the-spawning-code.kav) | fails | failure | an argument worked out at the spawn panics in the spawning function, after the first task's value printed |
| [recipes-load-a-dashboard](recipes-load-a-dashboard.kav) | recipes | positive | two parts worked out at once |
| [recipes-nested-sum-a-folder-tree](recipes-nested-sum-a-folder-tree.kav) | recipes | positive | a task per folder spawns a task per sub-folder and adds their sizes |
| [stages-same-at-every-core-count.matrix.toml](stages-same-at-every-core-count.matrix.toml) | stages | positive, matrix | plain, `thread` and `cores` tasks summing squares print the same in run and build, on 1, 2 and all cores |
| [stages-thread-prints-in-its-turn](stages-thread-prints-in-its-turn.kav) | stages | positive | a `spawn thread` task a build lets compute ahead still prints in its turn |

Already in the conformance tests, not repeated here ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `spawn-and-wait`, `spawn-takes-its-arguments-when-it-starts`, `a-spawned-function-is-worked-out-at-the-spawn`, `a-spawned-call-through-optional-runs-in-the-task`, `a-spawn-alone-is-waited-for-by-nobody`, `each-spawn-in-a-loop-copies-that-rounds-values`, `each-spawn-chooses-how-it-runs`, `a-panic-stops-only-its-task`, `functions-wait-for-their-tasks`, `tasks-take-turns`, `a-waiting-cores-task-gives-its-worker-to-others` (a tree of `spawn cores` tasks that wait, 9.8).
