# std.time.parse_time

`time.parse_time(text) -> Time ! DateError`, and with a pattern: reads `09:05`, `09:05:30` and `09:05:30.250`; a fraction has 1 to 9 digits and digits past the third are dropped. Anything else fails with `Invalid(text)`. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#times-as-text).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-hours-and-minutes](basic-hours-and-minutes.kav) | basic | positive | `18:45` |
| n/a | forms | | handling its error is shown in [parse-date](../parse-date/README.md); one way to call it |
| n/a | layout | | made by the tool from other cases |
| [inputs-with-patterns](inputs-with-patterns.kav) | inputs | positive | a variable; `h:mm A`, `HHmm` |
| n/a | types | | it takes `String`s and gives a `Time` |
| [nest-read-the-hour](nest-read-the-hour.kav) | nest | positive | a field inside a condition |
| [chain-to-a-12-hour-clock](chain-to-a-12-hour-clock.kav) | chain | positive | read, then `format` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in the lambda of `map`, with `match` |
| [mix-part-of-the-day-in-a-match](mix-part-of-the-day-in-a-match.kav) | mix | positive | its hour matched against ranges |
| [mix-shifts-in-a-record-through-try.cases.toml](mix-shifts-in-a-record-through-try.cases.toml) | mix | positive, 6 rows | read with `try` into a record in a function that can fail, `match` on `ok` and `err` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | midnight, the last millisecond, fractions |
| [misuse-twelve-hours-without-am-pm](misuse-twelve-hours-without-am-pm.kav) | misuse | negative | `h` without `A` in a pattern written in quotes: a compile error (7.7) |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | impossible minutes and seconds, other shapes, empty |
| [recipes-is-the-shop-open](recipes-is-the-shop-open.kav) | recipes | positive | opening hours |
| [recipes-shift-lengths](recipes-shift-lengths.kav) | recipes | positive | shifts past midnight counted into the next day |
| [recipes-the-next-bus](recipes-the-next-bus.kav) | recipes | positive | the next departure and the wait for it |
| n/a | stages | | no stage changes the result: text written in the code is read while running, and a bad pattern breaks a `require` that is not a comparison with a number (7.7) |
