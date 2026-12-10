# std.log.info

`log.info(event)`: writes the event at level `info`, as one line on standard output: `INFO`, a space, and the event in its printed form (1.11). Only values of types that implement `LogEvent` can be logged. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-event](basic-an-event.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.info(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-a-call](inputs-a-variable-and-a-call.kav) | inputs | positive | a variable, a call |
| n/a | types | | any type that implements `LogEvent`; the field types are in `edges` |
| [nest-in-a-loop-with-a-call-inside](nest-in-a-loop-with-a-call-inside.kav) | nest | positive | in a loop, between prints |
| n/a | chain | | it gives nothing, so nothing follows it |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `for_each` |
| [mix-an-event-type-set-lower](mix-an-event-type-set-lower.kav) | mix | positive | `[log.levels]` writes one type below `level` |
| [mix-in-a-match-arm-with-a-guard.cases.toml](../mix-in-a-match-arm-with-a-guard.cases.toml) | mix | positive, 1 row | in a `match` arm with a guard, in a `for` loop over records: row `info` |
| [mix-before-a-fail.cases.toml](../mix-before-a-fail.cases.toml) | mix | positive, 1 row | before a `fail`, passed on with `try`, caught with a fallback: row `info` |
| [mix-in-two-spawned-tasks.cases.toml](../mix-in-two-spawned-tasks.cases.toml) | mix | positive, 1 row | in two spawned tasks, in the order they take turns (9.7): row `info` |
| [mix-in-a-shared-update.cases.toml](../mix-in-a-shared-update.cases.toml) | mix | positive, 1 row | inside a `Shared` value's `update`: row `info` |
| [mix-on-both-ends-of-a-channel.cases.toml](../mix-on-both-ends-of-a-channel.cases.toml) | mix | positive, 1 row | in a producer task and in the `for` loop that takes from its channel: row `info` |
| [mix-a-module-constant-event.cases.toml](../mix-a-module-constant-event.cases.toml) | mix | positive, 1 row | an event held in a module constant: row `info` |
| [mix-a-generic-helper-and-a-closure.cases.toml](../mix-a-generic-helper-and-a-closure.cases.toml) | mix | positive, 1 row | in a generic function bound by `LogEvent`, events made by a closure: row `info` |
| [mix-a-method-with-a-default.cases.toml](../mix-a-method-with-a-default.cases.toml) | mix | positive, 1 row | in a record's method with a default argument, called by name: row `info` |
| [mix-a-dict-of-optionals.cases.toml](../mix-a-dict-of-optionals.cases.toml) | mix | positive, 1 row | in the `none` arm, in a loop over a dict of optionals: row `info` |
| [mix-an-optional-field-read-through.cases.toml](../mix-an-optional-field-read-through.cases.toml) | mix | positive, 1 row | an optional field filled with `?.`: row `info` |
| [mix-a-while-loop-with-break-and-continue.cases.toml](../mix-a-while-loop-with-break-and-continue.cases.toml) | mix | positive, 1 row | in a `while` loop with `continue` and `break`: row `info` |
| [mix-an-event-from-an-if-expression.cases.toml](../mix-an-event-from-an-if-expression.cases.toml) | mix | positive, 1 row | an event a function gives, a field chosen by `if`: row `info` |
| [mix-in-a-tested-function.cases.toml](../mix-in-a-tested-function.cases.toml) | mix | positive, 1 row | in a function a `test` block checks: row `info` |
| [mix-a-field-of-each-shape.cases.toml](../mix-a-field-of-each-shape.cases.toml) | mix | positive, 2 rows | a tuple, dict, set, frozen list, list of optionals, `Char` or tiny float as a field: rows `a-dict`, `a-frozen-list` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty text, mixed scripts, a list, `none`, `0.00` |
| [misuse-a-list-of-events](misuse-a-list-of-events.kav) | misuse | negative | a list of events |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-log-each-order-placed](recipes-log-each-order-placed.kav) | recipes | positive | one event per order placed |
| [recipes-region-totals-from-csv-rows](recipes-region-totals-from-csv-rows.kav) | recipes | positive | CSV rows totaled per region, an event per region |
| [recipes-sign-ups-with-a-secret-email](recipes-sign-ups-with-a-secret-email.kav) | recipes | positive | a sign-up event whose email is a secret field |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |

Text refused, a record that isn't an event, secrets hidden, `Display`, no capability: conformance [log-takes-only-events](../../../conformance/14-standard-library/log-takes-only-events.kav), [log-a-record-without-log-event-cant-be-logged](../../../conformance/14-standard-library/log-a-record-without-log-event-cant-be-logged.kav), [log-hides-secrets](../../../conformance/14-standard-library/log-hides-secrets.kav), [log-display-chooses-the-written-form](../../../conformance/14-standard-library/log-display-chooses-the-written-form.kav), [log-needs-no-capability](../../../conformance/14-standard-library/log-needs-no-capability.kav).
