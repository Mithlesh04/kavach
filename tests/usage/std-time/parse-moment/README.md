# std.time.parse_moment

`time.parse_moment(text) -> Int ! DateError`, and with a pattern: a date and time with `Z` or an offset, as the moment in milliseconds since 1970-01-01 UTC. Text with no offset fails with `Invalid(text)`, as a time with no zone is no moment. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#times-as-text).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-second-after-1970](basic-one-second-after-1970.kav) | basic | positive | `1970-01-01T00:00:01Z` |
| n/a | forms | | handling its error is shown in [parse-date](../parse-date/README.md); one way to call it |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-pattern-with-an-offset](inputs-a-pattern-with-an-offset.kav) | inputs | positive | a variable; `Z` and `ZZ` fields |
| n/a | types | | it takes `String`s and gives an `Int` |
| [nest-as-a-utc-date-time](nest-as-a-utc-date-time.kav) | nest | positive | inside `time.utc` |
| [chain-shift-by-an-hour](chain-shift-by-an-hour.kav) | chain | positive | read, add, write |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in the lambda of `map`, with `catch` |
| [mix-compare-with-a-duration](mix-compare-with-a-duration.kav) | mix | positive | a gap compared with a `Duration` |
| [mix-clock-in-and-out-as-union-variants.cases.toml](mix-clock-in-and-out-as-union-variants.cases.toml) | mix | positive, 4 rows | moments as union payloads, matched in a `for` loop to add a `Duration` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0 with offsets, before 1970, an offset with seconds |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | hour 24, no time, `+0530`, no date |
| [recipes-minutes-between-two-log-lines](recipes-minutes-between-two-log-lines.kav) | recipes | positive | minutes between two log lines |
| [recipes-merge-logs-from-three-zones](recipes-merge-logs-from-three-zones.kav) | recipes | positive | lines with three offsets merged in UTC order |
| [recipes-skip-stamps-without-an-offset](recipes-skip-stamps-without-an-offset.kav) | recipes | positive | a stamp without an offset skipped |
| n/a | stages | | no stage changes the result: text written in the code is read while running, as text from outside is |
