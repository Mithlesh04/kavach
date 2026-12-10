# int.checked_sub

`x.checked_sub(y)` takes one whole number from another of the same type and gives an optional: the difference, or `none` when it doesn't fit the type, such as below 0 for an unsigned type ([5.6](../../../../docs/spec/05-errors.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seats-left](basic-seats-left.kav) | basic | positive | 3 - 2 fits a `UInt8` |
| n/a | forms | | one form: a method; `-` panics instead |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a call's result as the argument |
| n/a | types | | each whole-number type is a row of the edges table |
| [nest-in-if-let](nest-in-if-let.kav) | nest | positive | inside an `if let` |
| [chain-then-default](chain-then-default.kav) | chain | positive | `?.checked_sub`, then `??` |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | with `if let` in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | below zero, each type's ends |
| [misuse-no-argument](misuse-no-argument.kav) | misuse | negative | no argument |
| n/a | fails | | checked_sub never panics |
| [recipes-days-left](recipes-days-left.kav) | recipes | positive | days left before a deadline, or overdue |
| [recipes-withdrawals](recipes-withdrawals.kav) | recipes | positive | withdrawals that never go below zero |
| [recipes-book-seats](recipes-book-seats.kav) | recipes | positive | seat bookings that fail when sold out |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `checked-sub`: knowing the value while compiling changes nothing |
| [conformance: checked-arithmetic-gives-none-on-overflow](../../../conformance/14-standard-library/checked-arithmetic-gives-none-on-overflow.kav) | basic | conformance | already a conformance test, linked, not copied |
