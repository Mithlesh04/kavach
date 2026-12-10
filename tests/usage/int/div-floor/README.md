# int.div_floor

`x.div_floor(n)` divides two whole numbers and rounds down, where `/` cuts toward zero: `(-7).div_floor(2)` is `-4`, where `-7 / 2` is `-3`. `n` of 0 panics, as for `/` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). It goes with `mod`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-full-boxes](basic-full-boxes.kav) | basic | positive | 17 items in boxes of 5 |
| [conformance: floor-division-and-decimal-rounding](../../../conformance/14-standard-library/floor-division-and-decimal-rounding.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-div-floor-and-mod-fit-together](../../../conformance/14-standard-library/number-div-floor-and-mod-fit-together.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | an expression as the divisor |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | each whole-number type |
| [nest-in-template](nest-in-template.kav) | nest | positive | inside a template, with `mod` |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | then `abs` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | in a `for` loop over readings |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `div-floor`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | negative sides, each type's smallest, exact quotients |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | an `Int` divisor for an `Int32` |
| [conformance: number-div-floor-is-only-for-whole-numbers](../../../conformance/14-standard-library/number-div-floor-is-only-for-whole-numbers.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | by zero, for each type |
| [conformance: div-floor-by-zero-panics](../../../conformance/14-standard-library/div-floor-by-zero-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-grid-cell](recipes-grid-cell.kav) | recipes | positive | a map point's grid cell |
| [recipes-temperature-buckets](recipes-temperature-buckets.kav) | recipes | positive | readings counted in 10-degree buckets |
| [recipes-search-pages](recipes-search-pages.kav) | recipes | positive | results split into pages |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `div-floor`: knowing the value while compiling changes nothing |
