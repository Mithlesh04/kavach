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
| [edges-a-secret-field](edges-a-secret-field.kav) | edges | positive | a secret at the lowest level |
| [misuse-text-for-an-event](misuse-text-for-an-event.kav) | misuse | negative | text |
| n/a | fails | | logging never fails: no error and no `require` |
| [recipes-trace-a-price-lookup](recipes-trace-a-price-lookup.kav) | recipes | positive | details of a lookup, turned on by the owner |
| n/a | stages | | no contract; unlike the built-in `debug(…)` (1.10), which native code leaves out, the spec gives `log.debug` no rule of its own at any stage |

Off by default, and `level = "debug"`: conformance [log-debug-is-off-by-default](../../../conformance/14-standard-library/log-debug-is-off-by-default.kav), [kavach-toml/log](../../kavach-toml/log/README.md).
