# kavach-toml/log

`[log]`, `[log.levels]` and `[log.otlp]`: which events `std.log` writes, and where ([14.12](../../../../docs/spec/14-standard-library/12-log.md)). The conformance tests in [14-standard-library](../../../conformance/14-standard-library/README.md) cover `level = "warn"`, `console = false` alone, and `[log.levels]` by module and by type.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-level.cases.toml](basic-level.cases.toml) | basic | positive, 3 rows | `level` writes its own level and leaves out the one below |
| [basic-level-debug](basic-level-debug.kav) | basic | positive | `level = "debug"` writes every level |
| [basic-file.cases.toml](basic-file.cases.toml) | basic | positive, 5 rows | `file`, `max_bytes`, `keep`: standard output still shows events |
| [mix-console-false-with-file](mix-console-false-with-file.kav) | mix | positive | `console = false` with a file |
| [mix-levels-type-quieter](mix-levels-type-quieter.kav) | mix | positive | an event type's level wins over `level` |
| [misuse-otlp-needs-endpoint](misuse-otlp-needs-endpoint.kav) | misuse | negative | `[log.otlp]` without `endpoint` |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[log]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | `level`, `[log.levels]` and rotation together |
| n/a | mix | | `[log.otlp]` sending to a collector: needs a fake collector, which the format has no way to give |
| n/a | stages | | read when the program is compiled (14.12), the same for run and build; a case can't change `kavach.toml` between the two |
