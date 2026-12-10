# std.log.error

`log.error(event)`: writes the event at level `error`, the highest: something that failed. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-failed-payment](basic-a-failed-payment.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.error(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-error-value-as-a-field](inputs-an-error-value-as-a-field.kav) | inputs | positive | an error value written into a field |
| n/a | types | | any type that implements `LogEvent`, as for `info` |
| [nest-in-a-match-arm](nest-in-a-match-arm.kav) | nest | positive | in a `match` arm of a `catch` |
| n/a | chain | | it gives nothing |
| [places-in-a-method](places-in-a-method.kav) | places | positive | in a type's method |
| [mix-a-record-inside-the-event](mix-a-record-inside-the-event.kav) | mix | positive | a record as a field |
| [mix-in-a-match-arm-with-a-guard.cases.toml](../mix-in-a-match-arm-with-a-guard.cases.toml) | mix | positive, 1 row | in a `match` arm with a guard, in a `for` loop over records: row `error` |
| [mix-before-a-fail.cases.toml](../mix-before-a-fail.cases.toml) | mix | positive, 1 row | before a `fail`, passed on with `try`, caught with a fallback: row `error` |
| [mix-in-two-spawned-tasks.cases.toml](../mix-in-two-spawned-tasks.cases.toml) | mix | positive, 1 row | in two spawned tasks, in the order they take turns (9.7): row `error` |
| [mix-in-a-shared-update.cases.toml](../mix-in-a-shared-update.cases.toml) | mix | positive, 1 row | inside a `Shared` value's `update`: row `error` |
| [mix-on-both-ends-of-a-channel.cases.toml](../mix-on-both-ends-of-a-channel.cases.toml) | mix | positive, 1 row | in a producer task and in the `for` loop that takes from its channel: row `error` |
| [mix-a-module-constant-event.cases.toml](../mix-a-module-constant-event.cases.toml) | mix | positive, 1 row | an event held in a module constant: row `error` |
| [mix-a-generic-helper-and-a-closure.cases.toml](../mix-a-generic-helper-and-a-closure.cases.toml) | mix | positive, 1 row | in a generic function bound by `LogEvent`, events made by a closure: row `error` |
| [mix-a-method-with-a-default.cases.toml](../mix-a-method-with-a-default.cases.toml) | mix | positive, 1 row | in a record's method with a default argument, called by name: row `error` |
| [mix-a-dict-of-optionals.cases.toml](../mix-a-dict-of-optionals.cases.toml) | mix | positive, 1 row | in the `none` arm, in a loop over a dict of optionals: row `error` |
| [mix-an-optional-field-read-through.cases.toml](../mix-an-optional-field-read-through.cases.toml) | mix | positive, 1 row | an optional field filled with `?.`: row `error` |
| [mix-a-while-loop-with-break-and-continue.cases.toml](../mix-a-while-loop-with-break-and-continue.cases.toml) | mix | positive, 1 row | in a `while` loop with `continue` and `break`: row `error` |
| [mix-an-event-from-an-if-expression.cases.toml](../mix-an-event-from-an-if-expression.cases.toml) | mix | positive, 1 row | an event a function gives, a field chosen by `if`: row `error` |
| [mix-in-a-tested-function.cases.toml](../mix-in-a-tested-function.cases.toml) | mix | positive, 1 row | in a function a `test` block checks: row `error` |
| [mix-a-field-of-each-shape.cases.toml](../mix-a-field-of-each-shape.cases.toml) | mix | positive, 2 rows | a tuple, dict, set, frozen list, list of optionals, `Char` or tiny float as a field: rows `a-set`, `a-tiny-float` |
| [edges-a-secret-field](edges-a-secret-field.kav) | edges | positive | only a secret field |
| [misuse-a-panic-message](misuse-a-panic-message.kav) | misuse | negative | a template |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-skip-bad-rows](recipes-skip-bad-rows.kav) | recipes | positive | an error per bad row, the rest imported |
| [recipes-failed-payments](recipes-failed-payments.kav) | recipes | positive | an error event holding each payment's failure |
| [recipes-only-errors-in-production](recipes-only-errors-in-production.kav) | recipes | positive | `level = "error"` leaves the warnings out |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |
