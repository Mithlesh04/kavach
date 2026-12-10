# std.time.parse_datetime

`time.parse_datetime(text, pattern) -> DateTime ! Error` reads `2026-11-04T09:05:30` (ISO 8601) without a pattern, or the text a pattern writes, into a `DateTime`, which has no zone. It fails with `Invalid(text)` for anything else. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-iso-text](basic-iso-text.kav) | basic | positive | ISO text read and written back |
| [forms-with-a-pattern](forms-with-a-pattern.kav) | forms | positive | with a pattern, by position and by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-text-from-a-template](inputs-text-from-a-template.kav) | inputs | positive | the text from a template |
| n/a | types | | it takes text and gives a `DateTime`; it has no type parameter |
| [nest-the-year](nest-the-year.kav) | nest | positive | `.date.year` of what it gives |
| [chain-then-format](chain-then-format.kav) | chain | positive | `format` with a 12-hour clock |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda `map` runs, with `catch` |
| [mix-a-wall-clock-to-a-moment](mix-a-wall-clock-to-a-moment.kav) | mix | positive | read, made a moment in Berlin, written in Asia/Kolkata |
| [mix-count-log-lines-per-hour.cases.toml](mix-count-log-lines-per-hour.cases.toml) | mix | positive, 4 rows | a `match` gives `DateTime?`, lines counted per hour in a dict with `if let` and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | no seconds, milliseconds, nine digits, midnight, a year's last second, a leap day |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error not handled |
| [fails.cases.toml](fails.cases.toml) | fails | positive, 6 rows | a space, a one-digit hour, a leap second, an offset, no time, a day that doesn't exist |
| [recipes-minutes-between-two-times](recipes-minutes-between-two-times.kav) | recipes | positive | minutes between two times typed as text |
| [recipes-a-hotel-stay](recipes-a-hotel-stay.kav) | recipes | positive | nights by date, hours by moment, from a pattern |
| [recipes-reminders-after-an-event](recipes-reminders-after-an-event.kav) | recipes | positive | reminders a period after a wall-clock time |
| [stages-a-pattern-known-while-compiling](stages-a-pattern-known-while-compiling.kav) | stages | negative | a broken pattern written out is refused at check |
