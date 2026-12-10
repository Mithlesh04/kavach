# int.mod

`x.mod(n)` gives the remainder that goes with `div_floor`, which has the sign of `n`: `(-7).mod(3)` is `2`, where `-7 % 3` is `-1`. `n` of 0 panics, as for `%`; the smallest `Int`'s `mod(-1)` is 0 ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-clock](basic-clock.kav) | basic | positive | 26 hours is 2 o'clock |
| [conformance: floor-division-and-decimal-rounding](../../../conformance/14-standard-library/floor-division-and-decimal-rounding.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-div-floor-and-mod-fit-together](../../../conformance/14-standard-library/number-div-floor-and-mod-fit-together.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method; `%` is [rem](../rem/README.md) |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a negative call result |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | each whole-number type |
| [nest-in-index](nest-in-index.kav) | nest | positive | inside a list index |
| [chain-then-pow](chain-then-pow.kav) | chain | positive | then `pow` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | a rota read in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `mod`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | negative sides, each type's ends |
| [conformance: mod-of-the-smallest-int-by-minus-one-is-zero](../../../conformance/14-standard-library/mod-of-the-smallest-int-by-minus-one-is-zero.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | by zero, for each type |
| [conformance: mod-by-zero-panics](../../../conformance/14-standard-library/mod-by-zero-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-clock-time](recipes-clock-time.kav) | recipes | positive | minutes shown as a clock time |
| [recipes-weekday-of-a-date](recipes-weekday-of-a-date.kav) | recipes | positive | weekdays of dates around today |
| [recipes-slide-carousel](recipes-slide-carousel.kav) | recipes | positive | a carousel that wraps both ways |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `mod`: knowing the value while compiling changes nothing |
