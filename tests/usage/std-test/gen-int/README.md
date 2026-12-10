# std.test.Gen.int

`gen.int(from: Int, to: Int) -> Int` gives an `Int` from `from` to `to`, both included ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seat-rows](basic-seat-rows.kav) | basic | positive | Seat rows from 1 to 30 always make a label of 5 or 6 characters |
| [forms-gen-named-arguments.cases.toml](../forms-gen-named-arguments.cases.toml) | forms | positive, 1 row | its argument by name: row `int` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-bounds-from-constants](inputs-bounds-from-constants.kav) | inputs | positive | The bounds from module constants, one in an expression |
| n/a | types | | takes two `Int`s and gives an `Int`; it has no type parameter |
| [nest-sum-of-two-dice](nest-sum-of-two-dice.kav) | nest | positive | Two calls inside a sum |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | `abs` on the number it gives |
| [places-gen-in-a-lambda.cases.toml](../places-gen-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs, inside `sample`: row `int` |
| [mix-gen-with-match.cases.toml](../mix-gen-with-match.cases.toml) | mix | positive, 1 row | a `match` on what it gives picks a field: row `int` |
| [mix-gen-in-a-union-payload.cases.toml](../mix-gen-in-a-union-payload.cases.toml) | mix | positive, 1 row | fills a union variant's payload, chosen by an `if` on a row up to a module constant: row `int` |
| [mix-gen-in-a-loop-with-break.cases.toml](../mix-gen-in-a-loop-with-break.cases.toml) | mix | positive, 1 row | fills a list in a `for` loop a draw may `break`: row `int` |
| [edges-only-negative](edges-only-negative.kav) | edges | positive | A range of negative numbers only |
| [conformance: test-gen-int-stays-in-its-range](../../../conformance/14-standard-library/test-gen-int-stays-in-its-range.kav) | edges | positive | A range of one number, and one across 0 |
| [misuse-float-bounds](misuse-float-bounds.kav) | misuse | negative | The bounds are whole numbers |
| [misuse-whole-int-range](misuse-whole-int-range.kav) | misuse | negative | From the smallest `Int` to the largest: the distance doesn't fit an `Int` |
| [conformance: test-gen-int-from-above-to-fails](../../../conformance/14-standard-library/test-gen-int-from-above-to-fails.kav) | fails | failure | `from` above `to` fails the run |
| [recipes-order-line-totals](recipes-order-line-totals.kav) | recipes | positive | Order lines always total from 50 to 10000 |
| [recipes-sale-price-never-above-the-price](recipes-sale-price-never-above-the-price.kav) | recipes | positive | a sale price never above the price |
| [recipes-cell-index-on-a-grid](recipes-cell-index-on-a-grid.kav) | recipes | positive | a grid cell's index in range |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
