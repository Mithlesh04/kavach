# int.checked_mul

`x.checked_mul(y)` multiplies two whole numbers of one type and gives an optional: the product, or `none` when it doesn't fit ([5.6](../../../../docs/spec/05-errors.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-order-total](basic-order-total.kav) | basic | positive | 1200 * 3 fits an `Int32` |
| n/a | forms | | one form: a method; `*` panics instead |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-expression](inputs-expression.kav) | inputs | positive | an expression as the argument |
| n/a | types | | each whole-number type is a row of the edges table |
| [nest-in-if](nest-in-if.kav) | nest | positive | compared with `none` in an `if` |
| [chain-twice](chain-twice.kav) | chain | positive | `?.checked_mul` after `checked_mul` |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | with `if let` and `break` in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | the smallest reached, one past, times zero and one |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an `Int` argument for an `Int32` |
| n/a | fails | | checked_mul never panics |
| [recipes-order-total](recipes-order-total.kav) | recipes | positive | an order's total, or a refusal |
| [recipes-room-areas](recipes-room-areas.kav) | recipes | positive | room areas in Int32, too large ones reported |
| [recipes-order-limit](recipes-order-limit.kav) | recipes | positive | an order total that refuses a line too large |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `checked-mul`: knowing the value while compiling changes nothing |
| [conformance: checked-arithmetic-gives-none-on-overflow](../../../conformance/14-standard-library/checked-arithmetic-gives-none-on-overflow.kav) | basic | conformance | already a conformance test, linked, not copied |
