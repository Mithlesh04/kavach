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

`[log]` settings appear where a case needs them, given with `File: kavach.toml`; the settings themselves are covered in [kavach-toml/log](../kavach-toml/log/README.md).

## Not covered yet

- `[log.otlp]`: what reaches a collector needs a fake collector, which the format has no way to give.
- Colors on a terminal, files, rotation, `KAVACH_TRACE` and Tracy: they write outside standard output.
