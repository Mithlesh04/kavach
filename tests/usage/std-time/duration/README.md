# std.time.Duration

A length of time: a record with one field, `ms`. A whole number followed by `ms`, `seconds`, `minutes`, `hours` or `days` makes one, and durations add, subtract, scale by a whole number and compare. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seconds-to-ms](basic-seconds-to-ms.kav) | basic | positive | 30 seconds is 30000 ms |
| n/a | forms | | one way to write one: a whole number and a unit (12.7); the type written out is a `declare` matter |
| n/a | layout | | made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, an expression and a call before a unit |
| n/a | types | | only an `Int` takes a unit; a `Float` is refused (misuse) |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | durations inside a comparison and interpolation |
| [chain-scale-then-add](chain-scale-then-add.kav) | chain | positive | scale, add, then read `ms` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant read by two functions |
| [mix-total-in-a-for-loop](mix-total-in-a-for-loop.kav) | mix | positive | `+=` in a `for` loop |
| [mix-slowest-step-in-a-record.cases.toml](mix-slowest-step-in-a-record.cases.toml) | mix | positive, 5 rows | a record's field, a generic `Comparable` function, `+=` in a `for` loop, a `match` with guards |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zero, one, below zero, scaled by 0 and a negative |
| [misuse-fraction-before-a-unit](misuse-fraction-before-a-unit.kav) | misuse | negative | `1.5.seconds` is refused |
| [conformance: durations-stay-within-their-range](../../../conformance/14-standard-library/durations-stay-within-their-range.kav), [a-unit-too-large-overflows](../../../conformance/14-standard-library/a-unit-too-large-overflows.kav) | fails | conformance | past ±10^15 ms and past `Int` |
| [recipes-playlist-length](recipes-playlist-length.kav) | recipes | positive | a playlist's length as minutes and seconds |
| [recipes-a-weekly-timesheet](recipes-a-weekly-timesheet.kav) | recipes | positive | a week's shifts added, the total against a 40-hour limit |
| [recipes-a-retry-backoff-schedule](recipes-a-retry-backoff-schedule.kav) | recipes | positive | doubling waits capped at five seconds |
| [stages-known-past-the-range.cases.toml](stages-known-past-the-range.cases.toml) | stages | negative, 2 rows | a product past 10^15 ms, and days past `Int`, known while compiling: compile errors (7.7) |
