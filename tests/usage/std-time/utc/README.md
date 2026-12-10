# std.time.utc

`time.utc(ms: Int) -> DateTime`: the date and time a moment is in UTC; `dt.utc_ms()` gives the moment back. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-day-after-1970](basic-one-day-after-1970.kav) | basic | positive | one day after the moment 0 |
| n/a | forms | | one way to write it: a function of the module with one argument |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-expression](inputs-an-expression.kav) | inputs | positive | a variable and an expression |
| n/a | types | | it takes an `Int` and gives a `DateTime` |
| [nest-weekday-of-the-date](nest-weekday-of-the-date.kav) | nest | positive | its `date` inside a call |
| [chain-there-and-back](chain-there-and-back.kav) | chain | positive | `utc_ms` and `add_days` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-days-between-two-moments](mix-days-between-two-moments.kav) | mix | positive | with `days_until` on the dates |
| [mix-days-of-moments-from-tasks.cases.toml](mix-days-of-moments-from-tasks.cases.toml) | mix | positive, 4 rows | in spawned tasks waited for in order, dates counted in a dict, `if let` on the last |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | milliseconds, a leap day, the ends of years |
| [misuse-text-for-a-moment](misuse-text-for-a-moment.kav) | misuse | negative | text is refused |
| n/a | fails | | the spec names no failure for any `Int` (a moment past year 9999 is written with more digits) |
| [recipes-a-unix-timestamp](recipes-a-unix-timestamp.kav) | recipes | positive | a Unix timestamp shown in UTC |
| [recipes-events-per-day](recipes-events-per-day.kav) | recipes | positive | events counted per UTC day |
| [recipes-the-busiest-hour](recipes-the-busiest-hour.kav) | recipes | positive | tickets counted per UTC hour |
| n/a | stages | | no stage changes the result: it has no `require` and does nothing at build time |

Before 1970 and round trips: conformance [utc-moments-round-trip](../../../conformance/14-standard-library/utc-moments-round-trip.kav).
