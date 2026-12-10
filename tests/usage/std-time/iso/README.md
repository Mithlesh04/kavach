# std.time.Date.iso

`d.iso() -> String` writes the date as ISO 8601 text: `2026-11-04`, the month and day in two digits. JSON writes a `Date` the same way (2.12). Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-day-as-text](basic-a-day-as-text.kav) | basic | positive | a made date written out |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a date made in place, a module constant, a function's result, a variable |
| n/a | types | | it is a method of `Date` only and gives a `String`; `Time` and `DateTime` have their own `iso` |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a template |
| [chain-then-split](chain-then-split.kav) | chain | positive | split at its dashes |
| [places-a-lambda-over-a-list](places-a-lambda-over-a-list.kav) | places | positive | in a lambda `map` runs |
| [mix-group-by-month](mix-group-by-month.kav) | mix | positive | a dict keyed by month, a `match` on the weekday |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | first and last days, a leap day, 1970, year 9999 |
| [misuse-no-pattern](misuse-no-pattern.kav) | misuse | negative | a pattern given, which `format` takes |
| n/a | fails | | it never fails: every `Date` that exists has its text (14.4) |
| [recipes-a-dated-backup-name](recipes-a-dated-backup-name.kav) | recipes | positive | backup names that sort by date |
| [recipes-expenses-per-day](recipes-expenses-per-day.kav) | recipes | positive | spending per day, keyed by ISO text |
| [recipes-orders-after-a-cutoff](recipes-orders-after-a-cutoff.kav) | recipes | positive | ISO text compared in date order |
| [stages-today-under-an-example](stages-today-under-an-example.kav) | stages | positive | today's iso under an example's frozen clock |

Not written: years before 1000 or after 9999, whose ISO form 14.4 doesn't give.
