# std.time.Date.add_days

`d.add_days(n: Int) -> Date`: the date `n` days later, or earlier for a negative `n`. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-thirty-days-later](basic-thirty-days-later.kav) | basic | positive | 30 days after November 4 |
| n/a | forms | | one way to write it: a method with one argument |
| n/a | layout | | made by the tool from other cases |
| [inputs-from-a-variable-and-an-expression](inputs-from-a-variable-and-an-expression.kav) | inputs | positive | an expression, a negative variable, a call |
| n/a | types | | it takes an `Int` and gives a `Date` |
| [nest-weekday-of-the-next-day](nest-weekday-of-the-next-day.kav) | nest | positive | inside interpolation |
| [chain-forward-then-back](chain-forward-then-back.kav) | chain | positive | forward then back gives the same date |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-skip-the-weekend-in-a-while-loop](mix-skip-the-weekend-in-a-while-loop.kav) | mix | positive | in a `while` loop with `weekday` |
| [mix-weekend-check-in-a-lambda-and-match.cases.toml](mix-weekend-check-in-a-lambda-and-match.cases.toml) | mix | positive, 4 rows | in a lambda that keeps the start, each result matched on its weekday in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zero, year and month ends, leap days, before 1970 |
| [misuse-a-duration-for-days](misuse-a-duration-for-days.kav) | misuse | negative | a `Duration` is refused |
| n/a | fails | | the spec names no failure: every whole number of days gives a date (a result past year 9999 is not specified) |
| [recipes-invoice-due-date](recipes-invoice-due-date.kav) | recipes | positive | an invoice's due date |
| [recipes-a-delivery-window](recipes-a-delivery-window.kav) | recipes | positive | three to five days after an order, with weekdays |
| [recipes-a-sprint-plan](recipes-a-sprint-plan.kav) | recipes | positive | two-week sprints, each start and end |
| n/a | stages | | no stage changes the result: it has no `require` on a number (7.7) and does nothing at build time |
