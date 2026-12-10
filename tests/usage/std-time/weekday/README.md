# std.time.Date.weekday

`d.weekday() -> Weekday`: `Monday` to `Sunday`, by the Gregorian calendar for every year. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wednesday](basic-wednesday.kav) | basic | positive | November 4, 2026 |
| n/a | forms | | one way to write it: a method with no arguments |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-parsed-date](inputs-a-parsed-date.kav) | inputs | positive | a date read from text |
| n/a | types | | it takes no argument and gives a `Weekday` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | compared with variants |
| [chain-a-week-of-names](chain-a-week-of-names.kav) | chain | positive | seven days mapped to weekdays |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside the lambda of `count` |
| [mix-match-on-the-day](mix-match-on-the-day.kav) | mix | positive | a `match` on the `Weekday` |
| [mix-a-set-of-days-and-a-filter.cases.toml](mix-a-set-of-days-and-a-filter.cases.toml) | mix | positive, 3 rows | gathered in a set and printed whole, a lambda counts weekends through a `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | year 1, 2000, a leap day, year 9999, 1969 |
| [misuse-compare-with-text](misuse-compare-with-text.kav) | misuse | negative | compared with text |
| n/a | fails | | every date has a weekday |
| [recipes-next-monday](recipes-next-monday.kav) | recipes | positive | the next Monday |
| [recipes-working-days-in-a-span](recipes-working-days-in-a-span.kav) | recipes | positive | working days counted with a `while` loop |
| [recipes-weekend-surcharge](recipes-weekend-surcharge.kav) | recipes | positive | a surcharge on Saturday and Sunday |
| n/a | stages | | no stage changes the result: it takes no argument and does nothing at build time |
