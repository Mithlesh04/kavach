# drop

A type that implements `Drop` has `fn drop(self)`, its cleanup. A value of such a type, or one that holds one, lives until the end of the block that holds it, even after its last use; there `drop` runs, once per value, the values a block made dropping last made first. `return`, `break`, `continue` and `fail` end the blocks they leave. A value given to `_` or made without a name drops at the end of its statement. A panic in the main task, `cli.exit`, Ctrl+C and `SIGTERM` run no `drop`. Spec [6.1](../../../../docs/spec/06-memory.md#61-level-1-automatic), [9.6](../../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md), [5.6](../../../../docs/spec/05-errors.md#56-panics).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-guard-released-at-the-end](basic-guard-released-at-the-end.kav) | basic | positive | a guard's `drop` runs when `main` ends |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | held by a `_name`, by a name that is read, by a `let` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | inside a record field, a tuple, an optional that holds one, an optional that is `none`, a list |
| [places.cases.toml](places.cases.toml) | places | positive, 4 rows | an `if` block, a `match` arm's block, a function called twice, each round of a `while` |
| [mix-a-lock-released-on-fail](mix-a-lock-released-on-fail.kav) | mix | positive | a lock released on return and on `fail`, before `catch` |
| [mix-parameters-dropped-on-return-and-on-fail](mix-parameters-dropped-on-return-and-on-fail.kav) | mix | positive | However a function ends, its block's values drop first and then its parameters, the last one first. |
| [edges-a-thousand-in-a-loop](edges-a-thousand-in-a-loop.kav) | edges | positive | 1 000 values, each dropped at the end of its round |
| [misuse-no-drop-method](misuse-no-drop-method.kav) | misuse | negative | `: Drop` without `fn drop(self)` |
| [fails-a-panic-in-main-runs-no-drop](fails-a-panic-in-main-runs-no-drop.kav) | fails | failure | a panic in `main` ends the program before any `drop` |
| [fails-a-drop-that-panics-in-a-task](fails-a-drop-that-panics-in-a-task.kav) | fails | failure | a `drop` that panics stops its task; the others still run |
| [recipes-sections-of-a-job](recipes-sections-of-a-job.kav) | recipes | positive | a job's sections print where they begin and end |
| [types: conformance](../../../conformance/06-memory/README.md) | types | conformance | a generic type and a union that implement `Drop`: [drop-runs-for-generic-types](../../../conformance/06-memory/drop-runs-for-generic-types.kav), [drop-runs-for-unions](../../../conformance/06-memory/drop-runs-for-unions.kav), linked, not copied |
| n/a | layout | | made by the tool from the cases above |
| n/a | inputs | | `drop` takes only `self`, and the language calls it, never the program |
| n/a | chain | | `drop` gives nothing, so nothing follows it |
| n/a | stages | | `drop` runs once per value in every way of running a program (6.1): `kavach run`, `run --native` and `kavach build` print the same |

Already conformance tests, so not written again: reverse order ([drops-in-reverse-order](../../../conformance/06-memory/drops-in-reverse-order.kav)), temporaries and a new value ([drop-of-a-temporary](../../../conformance/06-memory/drop-of-a-temporary.kav)), `_` ([drop-given-to-underscore-warns](../../../conformance/06-memory/drop-given-to-underscore-warns.kav)), copies ([drop-runs-once-for-copies](../../../conformance/06-memory/drop-runs-once-for-copies.kav)), `fail` ([drop-runs-when-fail-leaves](../../../conformance/06-memory/drop-runs-when-fail-leaves.kav)), capabilities where a value is made ([drop-needs-are-needed-where-made](../../../conformance/06-memory/drop-needs-are-needed-where-made.kav)), `cli.exit` ([drop-does-not-run-on-cli-exit](../../../conformance/06-memory/drop-does-not-run-on-cli-exit.kav)), a panic in a task ([drop-runs-as-a-panic-unwinds](../../../conformance/06-memory/drop-runs-as-a-panic-unwinds.kav)), and the tasks and loops of 6.1 and 9.1. Cancelled tasks are in [task/cancel](../../task/cancel/README.md), and `cli.exit` in [std-cli/exit](../../std-cli/exit/README.md).
