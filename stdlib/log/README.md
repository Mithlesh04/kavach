# stdlib/log/

`std.log`: logging with events the program defines ([spec 14.12](../../docs/spec/14-standard-library/12-log.md)). Logging needs no capability ([decision 0023](../../docs/decisions/0023-logging-needs-no-capability.md)).

| File | Contents |
|---|---|
| `log.kav` | The `LogEvent` interface, `log.debug`, `log.info`, `log.warn`, `log.error`, the console sink, and `log.sample` with its `LogSampler`, which writes one event in `n` of a type |
