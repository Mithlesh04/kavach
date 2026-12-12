# std-log

Usage cases for `std.log`: events at four levels, traces and spans, metrics and sampling. It needs no capability. Spec [14.12](../../../docs/spec/14-standard-library/12-log.md).

Unless a case gives a `kavach.toml`, it runs with the default settings: the lowest level written is `info`, events go to standard output, and no collector is set, so spans and metrics are sent nowhere. Cases check the lines written, the trace ids the program can read, and the contracts.

| Folder | Item | About |
|---|---|---|
| [info](info/README.md) | `std.log.info` | events at level info |
| [debug](debug/README.md) | `std.log.debug` | events at level debug, left out by default |
| [warn](warn/README.md) | `std.log.warn` | events at level warn |
| [error](error/README.md) | `std.log.error` | events at level error |
| [span](span/README.md) | `std.log.span` | a block as one span of a trace |
| [trace-id](trace-id/README.md) | `std.log.trace_id` | the current trace's id |
| [traceparent](traceparent/README.md) | `std.log.traceparent` | the current span's W3C header |
| [name-span](name-span/README.md) | `std.log.name_span` | renaming the current span |
| [count](count/README.md) | `std.log.count` | counters |
| [gauge](gauge/README.md) | `std.log.gauge` | latest values |
| [histogram](histogram/README.md) | `std.log.histogram` | how values spread |
| [sample](sample/README.md) | `std.log.sample` | one event in every `n` |
| [mix-in-a-match-arm-with-a-guard.cases.toml](mix-in-a-match-arm-with-a-guard.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a `match` arm with a guard |
| [mix-before-a-fail.cases.toml](mix-before-a-fail.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: before a `fail`, with `try` and `catch` |
| [mix-in-two-spawned-tasks.cases.toml](mix-in-two-spawned-tasks.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in two spawned tasks, in turn order |
| [mix-in-a-shared-update.cases.toml](mix-in-a-shared-update.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: inside a `Shared` value's `update` |
| [mix-on-both-ends-of-a-channel.cases.toml](mix-on-both-ends-of-a-channel.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: on both ends of a channel |
| [mix-a-module-constant-event.cases.toml](mix-a-module-constant-event.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: an event in a module constant |
| [mix-a-generic-helper-and-a-closure.cases.toml](mix-a-generic-helper-and-a-closure.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a generic function, events from a closure |
| [mix-a-method-with-a-default.cases.toml](mix-a-method-with-a-default.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a method with a default argument |
| [mix-a-dict-of-optionals.cases.toml](mix-a-dict-of-optionals.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a loop over a dict of optionals |
| [mix-an-optional-field-read-through.cases.toml](mix-an-optional-field-read-through.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: an optional field filled with `?.` |
| [mix-a-while-loop-with-break-and-continue.cases.toml](mix-a-while-loop-with-break-and-continue.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a `while` loop with `continue` and `break` |
| [mix-an-event-from-an-if-expression.cases.toml](mix-an-event-from-an-if-expression.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: an event from a function's `if` |
| [mix-in-a-tested-function.cases.toml](mix-in-a-tested-function.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 4 rows: in a function a `test` block checks |
| [mix-a-field-of-each-shape.cases.toml](mix-a-field-of-each-shape.cases.toml) | `std.log.debug`, `info`, `warn`, `error` | mix, 8 rows: a field of each collection shape |

`[log]` settings appear where a case needs them, given with `File: kavach.toml`; the settings themselves are covered in [kavach-toml/log](../kavach-toml/log/README.md).

## Not covered yet

- `[log.otlp]`: what reaches a collector needs a fake collector, which the format has no way to give.
- Colors on a terminal, files, rotation, `KAVACH_TRACE` and Tracy: they write outside standard output.
