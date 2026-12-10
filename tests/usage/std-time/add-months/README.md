# std.time.Date.add_months

`d.add_months(n: Int) -> Date`: the date `n` months later, or earlier for a negative `n`; a month too short for the day gives its last day. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-months-later](basic-two-months-later.kav) | basic | positive | into the next year |
| n/a | forms | | one way to write it: a method with one argument |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-negative-variable](inputs-a-negative-variable.kav) | inputs | positive | a negative variable, a call |
| n/a | types | | it takes an `Int` and gives a `Date` |
| [nest-read-the-day](nest-read-the-day.kav) | nest | positive | a field of the result |
| [chain-one-month-twice](chain-one-month-twice.kav) | chain | positive | one month twice is not two months |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | the value of a `match` arm |
| [mix-from-the-start-in-a-for-loop](mix-from-the-start-in-a-for-loop.kav) | mix | positive | counted from the start in a `for` loop |
| [mix-renewals-of-a-record-with-an-optional-end.cases.toml](mix-renewals-of-a-record-with-an-optional-end.cases.toml) | mix | positive, 4 rows | a record's optional end, a `while` loop with `if let` and `break` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, a shorter month, year ends, a leap day, negative |
| [misuse-the-singular-name](misuse-the-singular-name.kav) | misuse | negative | `add_month` is no method |
| n/a | fails | | the spec names no failure |
| [recipes-a-subscription-renewal](recipes-a-subscription-renewal.kav) | recipes | positive | when a subscription renews |
| [recipes-bill-from-the-start-date](recipes-bill-from-the-start-date.kav) | recipes | positive | months counted from the start, against chaining |
| [recipes-warranty-ends](recipes-warranty-ends.kav) | recipes | positive | warranties from a leap day of purchase |
| n/a | stages | | no stage changes the result: it has no `require` on a number (7.7) and does nothing at build time |
