# int.checked_div

`x.checked_div(y)` divides two whole numbers of one type, cutting toward zero as `/` does, and gives an optional: the quotient, or `none` for a division by zero or a result that doesn't fit ([5.6](../../../../docs/spec/05-errors.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-split-bill](basic-split-bill.kav) | basic | positive | 100 / 4 |
| n/a | forms | | one form: a method; `/` panics instead |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-parameter-zero](inputs-parameter-zero.kav) | inputs | positive | a divisor of 0 passed in |
| n/a | types | | each whole-number type is a row of the edges table |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | with `??` inside a sum |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | `?.abs()` on the result |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop, a zero among the divisors |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the smallest by -1, by zero, cut toward zero |
| [misuse-used-in-sum](misuse-used-in-sum.kav) | misuse | negative | the optional added to an `Int` |
| n/a | fails | | checked_div never panics, even for a division by zero |
| [recipes-average-order](recipes-average-order.kav) | recipes | positive | an average order value, or a note |
| [recipes-average-per-category](recipes-average-per-category.kav) | recipes | positive | an average per category, none for an empty one |
| [recipes-trip-speed](recipes-trip-speed.kav) | recipes | positive | a trip's speed with its own errors |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `checked-div`: knowing the value while compiling changes nothing |
| [conformance: checked-arithmetic-gives-none-on-overflow](../../../conformance/14-standard-library/checked-arithmetic-gives-none-on-overflow.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: checked-division-is-asked-each-round](../../../conformance/05-errors/checked-division-is-asked-each-round.kav) | basic | conformance | already a conformance test, linked, not copied |
