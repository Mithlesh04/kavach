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
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | `level` under a header, as a dotted key, an inline table, a literal string, a quoted key; a type's level as a dotted key and an inline table |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | `level` and `[log.levels]` values for two event types |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | `[log.levels]` by module and by type: the type's level wins over its module's |
| [places.cases.toml](places.cases.toml) | places | positive, 2 rows | `[log]` in a workspace root or a member: each package's own |
| [basic-max-bytes](basic-max-bytes.kav) | basic | positive | a small `max_bytes` starts the file again while the program runs; standard output shows every event |
| [basic-keep](basic-keep.kav) | basic | positive | `keep = 1` with rotation: standard output shows every event |
| [misuse-rotation-key-spelling.cases.toml](misuse-rotation-key-spelling.cases.toml) | misuse | negative, 5 rows | `max_byte`, `maxbytes`, `max-bytes`, `keeps` and `kept` |
| [misuse-keep-of-nothing.cases.toml](misuse-keep-of-nothing.cases.toml) | misuse | negative, 2 rows | `keep = 0` and below |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | `max_bytes = 1`, `keep = 1`, the largest `max_bytes`, deep, spaced and Unicode file paths |
| [recipes-service-logging](recipes-service-logging.kav) | recipes | positive | a service's screen and rotated file logging, with a chatty type kept quiet |
| [recipes-file-only-logging](recipes-file-only-logging.kav) | recipes | positive | events only in a small rotated file |
| [recipes-debug-for-one-module](recipes-debug-for-one-module.kav) | recipes | positive | `warn` overall, `debug` for the billing module |
| n/a | types | | each key takes one TOML type (10.11), in [inputs](inputs.cases.toml) and the basic cases; another type isn't covered (group README), except `[log.otlp]` without `endpoint` ([misuse-otlp-needs-endpoint](misuse-otlp-needs-endpoint.kav)) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | the spec names no failure while running that comes from `[log]`: what happens when the log file can't be written isn't said (14.12); see the report |
| [fails-a-file-that-cant-be-opened](fails-a-file-that-cant-be-opened.kav) | fails | failure | a log file that can't be opened: a panic at the first event |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | mix | | `[log.otlp]` sending to a collector: needs a fake collector, which the format has no way to give |
| n/a | basic | | which rotated files remain (`app.log.1` and on): each file line starts with the time (14.12), so no `Expect-file` can hold a file's text, and when a line reaches the file isn't said |
| n/a | stages | | read when the program is compiled (14.12), the same for run and build; a case can't change `kavach.toml` between the two |
