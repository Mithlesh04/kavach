# list.index_of

`items.index_of(x: T) -> Int?` gives the position of the first item equal to `x`, or `none` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Text has its own `index_of(part)`, a different item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-day-position](basic-day-position.kav) | basic | positive | the position of a day |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, `+`, a call result, `#1`, a missing value |
| [nest-letter-positions](nest-letter-positions.kav) | nest | positive | index_of inside map |
| [chain-after-map](chain-after-map.kav) | chain | positive | map, then index_of |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `if let` in a `for`, `match` on `none`, values and a range, `?.` on a dict, `fail` and `try`, a generic bound, tuples in `while`, tasks, a default argument, records, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | empty, repeats, Chars, Bools, smallest Int, Unicode, case, NaN |
| [misuse-camel-case](misuse-camel-case.kav) | misuse | negative | `indexOf` |
| [misuse-test-not-value](misuse-test-not-value.kav) | misuse | negative | a test instead of a value |
| n/a | fails | | index_of never fails while running |
| [recipes-move-to-next-stage](recipes-move-to-next-stage.kav) | recipes | positive | the stage after the current one |
| [recipes-place-in-a-queue](recipes-place-in-a-queue.kav) | recipes | positive | a person's place in a queue, or not in it |
| [recipes-day-after-n-days](recipes-day-after-n-days.kav) | recipes | positive | the weekday some days after another |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: list-index-of-compares-by-value](../../../conformance/14-standard-library/list-index-of-compares-by-value.kav) | types | positive | records, tuples, text and lists by value |
| [conformance: find-and-index-of-give-none-when-missing](../../../conformance/14-standard-library/find-and-index-of-give-none-when-missing.kav) | edges | positive | missing value, first of several, empty list |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items, and none equal |
