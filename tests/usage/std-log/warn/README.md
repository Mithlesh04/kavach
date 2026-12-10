# std.log.warn

`log.warn(event)`: writes the event at level `warn`: something unexpected that the program handled. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-retry](basic-a-retry.kav) | basic | positive | one record |
| n/a | forms | | one way to write it: `log.warn(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-event-with-display](inputs-an-event-with-display.kav) | inputs | positive | a `Display` event, from a variable |
| n/a | types | | any type that implements `LogEvent`, as for `info` |
| [nest-in-a-catch](nest-in-a-catch.kav) | nest | positive | in a `catch` |
| n/a | chain | | it gives nothing |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task |
| [mix-a-union-field](mix-a-union-field.kav) | mix | positive | an enum's variant as a field |
| [mix-in-a-match-arm-with-a-guard.cases.toml](../mix-in-a-match-arm-with-a-guard.cases.toml) | mix | positive, 1 row | in a `match` arm with a guard, in a `for` loop over records: row `warn` |
| [mix-before-a-fail.cases.toml](../mix-before-a-fail.cases.toml) | mix | positive, 1 row | before a `fail`, passed on with `try`, caught with a fallback: row `warn` |
| [mix-in-two-spawned-tasks.cases.toml](../mix-in-two-spawned-tasks.cases.toml) | mix | positive, 1 row | in two spawned tasks, in the order they take turns (9.7): row `warn` |
| [mix-in-a-shared-update.cases.toml](../mix-in-a-shared-update.cases.toml) | mix | positive, 1 row | inside a `Shared` value's `update`: row `warn` |
| [mix-on-both-ends-of-a-channel.cases.toml](../mix-on-both-ends-of-a-channel.cases.toml) | mix | positive, 1 row | in a producer task and in the `for` loop that takes from its channel: row `warn` |
| [mix-a-module-constant-event.cases.toml](../mix-a-module-constant-event.cases.toml) | mix | positive, 1 row | an event held in a module constant: row `warn` |
| [mix-a-generic-helper-and-a-closure.cases.toml](../mix-a-generic-helper-and-a-closure.cases.toml) | mix | positive, 1 row | in a generic function bound by `LogEvent`, events made by a closure: row `warn` |
| [mix-a-method-with-a-default.cases.toml](../mix-a-method-with-a-default.cases.toml) | mix | positive, 1 row | in a record's method with a default argument, called by name: row `warn` |
| [mix-a-dict-of-optionals.cases.toml](../mix-a-dict-of-optionals.cases.toml) | mix | positive, 1 row | in the `none` arm, in a loop over a dict of optionals: row `warn` |
| [mix-an-optional-field-read-through.cases.toml](../mix-an-optional-field-read-through.cases.toml) | mix | positive, 1 row | an optional field filled with `?.`: row `warn` |
| [mix-a-while-loop-with-break-and-continue.cases.toml](../mix-a-while-loop-with-break-and-continue.cases.toml) | mix | positive, 1 row | in a `while` loop with `continue` and `break`: row `warn` |
| [mix-an-event-from-an-if-expression.cases.toml](../mix-an-event-from-an-if-expression.cases.toml) | mix | positive, 1 row | an event a function gives, a field chosen by `if`: row `warn` |
| [mix-in-a-tested-function.cases.toml](../mix-in-a-tested-function.cases.toml) | mix | positive, 1 row | in a function a `test` block checks: row `warn` |
| [mix-a-field-of-each-shape.cases.toml](../mix-a-field-of-each-shape.cases.toml) | mix | positive, 2 rows | a tuple, dict, set, frozen list, list of optionals, `Char` or tiny float as a field: rows `an-empty-dict`, `a-char` |
| [edges-an-event-with-no-fields](edges-an-event-with-no-fields.kav) | edges | positive | no fields |
| [misuse-a-level-as-an-argument](misuse-a-level-as-an-argument.kav) | misuse | negative | an extra argument |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-warn-on-each-retry](recipes-warn-on-each-retry.kav) | recipes | positive | a warning for each failed attempt |
| [recipes-low-stock-report](recipes-low-stock-report.kav) | recipes | positive | a warning per low item, from a `match` arm with a guard |
| [recipes-missing-settings-fall-back](recipes-missing-settings-fall-back.kav) | recipes | positive | a warning per missing setting, its default used |
| n/a | stages | | no contract, and the spec gives no stage its own rule for events: every stage writes the same lines |
