# std.time.days_in_month

`time.days_in_month(year: Int, month: Int) -> Int`: the month's length in that year, by the Gregorian calendar. It has `require month >= 1 and month <= 12`. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-february](basic-february.kav) | basic | positive | February 2026 |
| n/a | forms | | one way to write it: a function of the module with two arguments |
| n/a | layout | | made by the tool from other cases |
| [inputs-every-month-in-a-loop](inputs-every-month-in-a-loop.kav) | inputs | positive | a loop variable |
| n/a | types | | it takes `Int`s and gives an `Int` |
| [nest-the-last-day-of-a-month](nest-the-last-day-of-a-month.kav) | nest | positive | as a `Date`'s day |
| [chain-days-in-a-year](chain-days-in-a-year.kav) | chain | positive | `map`, then `sum` |
| [places-in-a-require](places-in-a-require.kav) | places | positive | in a function's `require` |
| [mix-match-on-february](mix-match-on-february.kav) | mix | positive | its result matched |
| [mix-months-grouped-by-length-in-a-dict.cases.toml](mix-months-grouped-by-length-in-a-dict.cases.toml) | mix | positive, 4 rows | months grouped by length in a dict of lists, a range's `sum` with a lambda |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | years 1 and 9999, 2400 and 2100 |
| [misuse-the-year-left-out](misuse-the-year-left-out.kav) | misuse | negative | one argument |
| [fails-month-thirteen-worked-out](fails-month-thirteen-worked-out.kav) | fails | failure | a month of 13 worked out while running breaks the `require`: a panic |
| [recipes-a-daily-budget](recipes-a-daily-budget.kav) | recipes | positive | a budget per day |
| [recipes-a-quarter-s-days](recipes-a-quarter-s-days.kav) | recipes | positive | each month of a quarter and the quarter's days |
| [recipes-prorated-rent](recipes-prorated-rent.kav) | recipes | positive | the first month's rent for the days lived there |
| [stages-a-known-month-of-zero](stages-a-known-month-of-zero.kav) | stages | negative | a month of 0 known while compiling is refused (7.7) |
