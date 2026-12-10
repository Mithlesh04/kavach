# std.time.DateTime.format

`dt.format(pattern: String) -> String`, and the same on a `Date` and a `Time`: the text the pattern makes, its letters being fields with English names, other text written as it is. A pattern that breaks the rules breaks `format`'s `require`, a panic. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#patterns).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-day-month-year](basic-day-month-year.kav) | basic | positive | `DD/MM/YYYY HH:mm` |
| n/a | forms | | one way to write it: a method with one argument; the `Date` and `Time` methods are in `inputs` |
| n/a | layout | | made by the tool from other cases |
| [inputs-patterns-from-names-and-calls](inputs-patterns-from-names-and-calls.kav) | inputs | positive | a constant, a call; a `Date` and a `Time` |
| n/a | types | | it takes a `String` and gives a `String` |
| [nest-in-interpolation](nest-in-interpolation.kav) | nest | positive | two calls inside a message |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `format` then `upper` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside the lambda of `map` |
| [mix-patterns-in-a-for-loop](mix-patterns-in-a-for-loop.kav) | mix | positive | patterns from a list in a `for` loop |
| [mix-a-style-chosen-by-a-default-argument.cases.toml](mix-a-style-chosen-by-a-default-argument.cases.toml) | mix | positive, 5 rows | a pattern picked by `match` from a default named argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | midnight, noon, zero milliseconds, quotes, the moment 0 |
| [misuse-hours-in-a-date](misuse-hours-in-a-date.kav) | misuse | negative | an hour in a `Date`'s pattern written in quotes: a compile error (7.7) |
| [fails-pattern-worked-out-while-running](fails-pattern-worked-out-while-running.kav) | fails | failure | the same pattern worked out while running panics; conformance covers `mm`, `h`, `Z` and unknown letters ([time-patterns-*](../../../conformance/14-standard-library/time-patterns-have-only-their-fields.kav)) |
| [recipes-an-http-date-header](recipes-an-http-date-header.kav) | recipes | positive | an HTTP date header |
| [recipes-log-line-timestamps](recipes-log-line-timestamps.kav) | recipes | positive | UTC timestamps down to the millisecond |
| [recipes-a-receipt-in-two-styles](recipes-a-receipt-in-two-styles.kav) | recipes | positive | a long and a short style from one date and time |
| n/a | stages | | no stage changes the result: a pattern's `require` is not a comparison with a number, so a bad pattern written in the code panics while running, as one worked out does (7.7) |
