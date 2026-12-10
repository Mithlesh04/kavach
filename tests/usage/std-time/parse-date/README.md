# std.time.parse_date

`time.parse_date(text) -> Date ! DateError`, and `time.parse_date(text, pattern)`: the date the text says, ISO 8601 without a pattern; fails with `Invalid(text)` for anything else, an impossible date too. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#times-as-text).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-iso-text](basic-iso-text.kav) | basic | positive | `2026-12-25` |
| [forms-try-catch-and-match](forms-try-catch-and-match.kav) | forms | positive | the error handled with `catch` and with `match` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-pattern-and-a-variable](inputs-a-pattern-and-a-variable.kav) | inputs | positive | a variable, three patterns |
| n/a | types | | it takes `String`s and gives a `Date` |
| [nest-weekday-of-the-text](nest-weekday-of-the-text.kav) | nest | positive | used inside a call |
| [chain-read-move-write](chain-read-move-write.kav) | chain | positive | read, `add_days`, `format` |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | in a `for` loop, skipping bad text |
| [mix-a-field-of-a-record](mix-a-field-of-a-record.kav) | mix | positive | fills a field of a user's record |
| [mix-skip-bad-lines-with-catch-and-continue.cases.toml](mix-skip-bad-lines-with-catch-and-continue.cases.toml) | mix | positive, 4 rows | bad lines skipped with `catch` and `continue`, good dates joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | year 1, year 9999, a leap day |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | impossible days, other shapes, extra text |
| [recipes-days-to-a-date-typed-by-a-user](recipes-days-to-a-date-typed-by-a-user.kav) | recipes | positive | a date typed in a form |
| [recipes-sort-a-csv-by-date](recipes-sort-a-csv-by-date.kav) | recipes | positive | rows with an unreadable date skipped, the rest sorted |
| [recipes-age-on-a-day](recipes-age-on-a-day.kav) | recipes | positive | ages worked out from birth dates |
| n/a | stages | | no stage changes the result: text written in the code is read while running, as text from outside is, and a bad pattern breaks a `require` that is not a comparison with a number (7.7) |

More refused texts, and patterns read back: conformance [parse-date-refuses-anything-else](../../../conformance/14-standard-library/parse-date-refuses-anything-else.kav), [time-patterns-read-what-they-write](../../../conformance/14-standard-library/time-patterns-read-what-they-write.kav).
