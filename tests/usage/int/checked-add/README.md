# int.checked_add

`x.checked_add(y)` adds two whole numbers of one type and gives an optional: the sum, or `none` when it doesn't fit the type ([5.6](../../../../docs/spec/05-errors.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Use it where overflow is possible and should be handled; `+` panics instead.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-left](basic-room-left.kav) | basic | positive | 250 + 3 fits a `UInt8` |
| n/a | forms | | one form: a method; `+` panics instead |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | parameters, one sum that fits and one that doesn't |
| n/a | types | | each whole-number type is a row of the edges table |
| [nest-with-default](nest-with-default.kav) | nest | positive | inside `??` |
| [chain-optional-call](chain-optional-call.kav) | chain | positive | `?.` on the result |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | with `if let` and `break` in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | each type's ends, one past them |
| [misuse-used-as-int](misuse-used-as-int.kav) | misuse | negative | the optional used as an `Int` |
| n/a | fails | | checked_add never panics: that is its job |
| [recipes-visit-counter](recipes-visit-counter.kav) | recipes | positive | a counter that stops at its largest value |
| [recipes-restock-shelves](recipes-restock-shelves.kav) | recipes | positive | a restock that can't overflow a shelf |
| [recipes-ledger-overflow](recipes-ledger-overflow.kav) | recipes | positive | an Int32 ledger that reports where it overflows |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `checked-add`: knowing the value while compiling changes nothing |
| [conformance: checked-add](../../../conformance/05-errors/checked-add.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: checked-add-on-a-range-gives-none](../../../conformance/02-types/checked-add-on-a-range-gives-none.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: checked-results-are-asked-each-round](../../../conformance/05-errors/checked-results-are-asked-each-round.kav) | basic | conformance | already a conformance test, linked, not copied |
