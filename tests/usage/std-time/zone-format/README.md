# std.time.Zone.format

`z.format(ms, pattern) -> String` writes the moment `ms` as the clocks in the zone `z` show it, as `pattern` says, with the zone's offset at that moment for `Z` and `ZZ`. An offset of zero is `+00:00`, never `Z`. A pattern that breaks the rules of patterns breaks the `require` of `format`: a panic, or a compile error when the pattern is known while compiling. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#patterns).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-moment-in-berlin](basic-a-moment-in-berlin.kav) | basic | positive | a moment on Berlin's clocks |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `ms:` and `pattern:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | written values, variables, a module constant, a call, a sum, a joined pattern |
| n/a | types | | it takes an `Int` and a `String` and gives a `String`; it has no type parameter |
| [nest-inside-a-template](nest-inside-a-template.kav) | nest | positive | inside a template |
| [chain-then-split](chain-then-split.kav) | chain | positive | split into the day and the time |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda `map` runs, on a 12-hour clock |
| [mix-open-on-the-office-s-day.cases.toml](mix-open-on-the-office-s-day.cases.toml) | mix | positive, 5 rows | a record, `catch` with a UTC fallback, a `match` on the weekday |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | offset zero, before 1970, midnight and noon on 12 hours, summer time, a quarter-hour offset, quotes |
| [misuse-a-datetime-for-the-moment](misuse-a-datetime-for-the-moment.kav) | misuse | negative | a `DateTime` where a moment goes |
| [misuse-no-pattern](misuse-no-pattern.kav) | misuse | negative | no pattern: `iso` writes ISO 8601 |
| [fails-a-pattern-read-while-running](fails-a-pattern-read-while-running.kav) | fails | failure | `HH:MM`, chosen while running, breaks the `require` |
| [recipes-a-mail-date-header](recipes-a-mail-date-header.kav) | recipes | positive | an RFC 2822 date, written and read back |
| [recipes-a-flight-itinerary](recipes-a-flight-itinerary.kav) | recipes | positive | departure and arrival on two zones' clocks |
| [recipes-a-log-across-the-clock-change](recipes-a-log-across-the-clock-change.kav) | recipes | positive | two 01:30s told apart by their offsets |
| [stages-a-pattern-known-while-compiling](stages-a-pattern-known-while-compiling.kav) | stages | negative | the same pattern written in quotes: a compile error |

Not written: offsets with seconds (`+05:21:10`), which only some zones' oldest rules have.
