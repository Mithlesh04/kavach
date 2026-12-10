# std.time.Date.days_until

`d.days_until(other: Date) -> Int`: the days from `d` to `other`, negative when `other` comes first. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-days-to-a-holiday](basic-days-to-a-holiday.kav) | basic | positive | November 4 to December 25 |
| n/a | forms | | one way to write it: a method with one argument |
| n/a | layout | | made by the tool from other cases |
| [inputs-the-other-date-from-a-call](inputs-the-other-date-from-a-call.kav) | inputs | positive | from a call, written in place, earlier |
| n/a | types | | it takes a `Date` and gives an `Int` |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | weeks and days |
| [chain-after-add-days](chain-after-add-days.kav) | chain | positive | `add_days` then `days_until` |
| [places-in-a-require](places-in-a-require.kav) | places | positive | in a function's `require` |
| [mix-overdue-in-an-if-expression](mix-overdue-in-an-if-expression.kav) | mix | positive | its sign picks the branch of an `if` |
| [mix-countdown-from-a-module-constant.cases.toml](mix-countdown-from-a-module-constant.cases.toml) | mix | positive, 3 rows | from a module constant, matched with guards, for each entry of a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | the same day, back, leap and common years, 1970, a century |
| [misuse-text-for-a-date](misuse-text-for-a-date.kav) | misuse | negative | text is refused |
| n/a | fails | | every two dates give a number of days |
| [recipes-days-left-in-a-trial](recipes-days-left-in-a-trial.kav) | recipes | positive | days left in a trial |
| [recipes-overdue-invoices](recipes-overdue-invoices.kav) | recipes | positive | overdue, due today or days left, in `match` arms |
| [recipes-upcoming-events](recipes-upcoming-events.kav) | recipes | positive | events still to come, nearest first |
| n/a | stages | | no stage changes the result: it has no `require` on a number (7.7) and does nothing at build time |
