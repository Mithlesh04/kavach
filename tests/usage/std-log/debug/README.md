# std.log.debug

`log.debug(event)`: writes the event at level `debug`, the lowest. The lowest level written is `info` unless `kavach.toml` sets another, so by default debug events are left out. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#levels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-left-out-by-default](basic-left-out-by-default.kav) | basic | positive | left out at the default level |
| n/a | forms | | one way to write it: `log.debug(event)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-a-call](inputs-a-variable-and-a-call.kav) | inputs | positive | a variable, a call, with `level = "debug"` |
| n/a | types | | any type that implements `LogEvent`, as for `info` |
| [nest-in-a-loop-among-info](nest-in-a-loop-among-info.kav) | nest | positive | in a loop, among info events |
| n/a | chain | | it gives nothing |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in a `match` arm |
| [mix-one-event-type-set-to-debug](mix-one-event-type-set-to-debug.kav) | mix | positive | `[log.levels]` turns on one type |
| [mix-in-a-match-arm-with-a-guard.cases.toml](../mix-in-a-match-arm-with-a-guard.cases.toml) | mix | positive, 1 row | in a `match` arm with a guard, in a `for` loop over records: row `debug` |
| [mix-before-a-fail.cases.toml](../mix-before-a-fail.cases.toml) | mix | positive, 1 row | before a `fail`, passed on with `try`, caught with a fallback: row `debug` |
| [mix-in-two-spawned-tasks.cases.toml](../mix-in-two-spawned-tasks.cases.toml) | mix | positive, 1 row | in two spawned tasks, in the order they take turns (9.7): row `debug` |
| [mix-in-a-shared-update.cases.toml](../mix-in-a-shared-update.cases.toml) | mix | positive, 1 row | inside a `Shared` value's `update`: row `debug` |
| [mix-on-both-ends-of-a-channel.cases.toml](../mix-on-both-ends-of-a-channel.cases.toml) | mix | positive, 1 row | in a producer task and in the `for` loop that takes from its channel: row `debug` |
| [mix-a-module-constant-event.cases.toml](../mix-a-module-constant-event.cases.toml) | mix | positive, 1 row | an event held in a module constant: row `debug` |
| [mix-a-generic-helper-and-a-closure.cases.toml](../mix-a-generic-helper-and-a-closure.cases.toml) | mix | positive, 1 row | in a generic function bound by `LogEvent`, events made by a closure: row `debug` |
| [mix-a-method-with-a-default.cases.toml](../mix-a-method-with-a-default.cases.toml) | mix | positive, 1 row | in a record's method with a default argument, called by name: row `debug` |
| [mix-a-dict-of-optionals.cases.toml](../mix-a-dict-of-optionals.cases.toml) | mix | positive, 1 row | in the `none` arm, in a loop over a dict of optionals: row `debug` |
| [mix-an-optional-field-read-through.cases.toml](../mix-an-optional-field-read-through.cases.toml) | mix | positive, 1 row | an optional field filled with `?.`: row `debug` |
| [mix-a-while-loop-with-break-and-continue.cases.toml](../mix-a-while-loop-with-break-and-continue.cases.toml) | mix | positive, 1 row | in a `while` loop with `continue` and `break`: row `debug` |
| [mix-an-event-from-an-if-expression.cases.toml](../mix-an-event-from-an-if-expression.cases.toml) | mix | positive, 1 row | an event a function gives, a field chosen by `if`: row `debug` |
| [mix-in-a-tested-function.cases.toml](../mix-in-a-tested-function.cases.toml) | mix | positive, 1 row | in a function a `test` block checks: row `debug` |
| [mix-a-field-of-each-shape.cases.toml](../mix-a-field-of-each-shape.cases.toml) | mix | positive, 2 rows | a tuple, dict, set, frozen list, list of optionals, `Char` or tiny float as a field: rows `a-tuple`, `a-list-of-optionals` |
| [edges-a-secret-field](edges-a-secret-field.kav) | edges | positive | a secret at the lowest level |
| [misuse-text-for-an-event](misuse-text-for-an-event.kav) | misuse | negative | text |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-trace-a-price-lookup](recipes-trace-a-price-lookup.kav) | recipes | positive | details of a lookup, turned on by the owner |
| [recipes-cache-hits-and-misses](recipes-cache-hits-and-misses.kav) | recipes | positive | a debug event per cache lookup, turned on with `level = "debug"` |
| [recipes-settings-parsed-quietly](recipes-settings-parsed-quietly.kav) | recipes | positive | debug events left out at the default level, the info event written |
| n/a | stages | | no contract; unlike the built-in `debug(…)` (1.10), which native code leaves out, the spec gives `log.debug` no rule of its own at any stage |

Off by default, and `level = "debug"`: conformance [log-debug-is-off-by-default](../../../conformance/14-standard-library/log-debug-is-off-by-default.kav), [kavach-toml/log](../../kavach-toml/log/README.md).
