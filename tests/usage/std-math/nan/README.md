# std.math.nan

`math.nan` is `NaN` as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). `NaN` equals nothing, itself too (1.8), so code tests for it with `x.is_nan()` (14.2).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-missing-reading](basic-missing-reading.kav) | basic | positive | NaN for a missing reading |
| n/a | forms | | a constant has one spelling |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a constant takes no input |
| n/a | types | | a `Float` constant; as a `Float32` it is in edges |
| [nest-in-max](nest-in-max.kav) | nest | positive | NaN inside math.max |
| [chain-clamp](chain-clamp.kav) | chain | positive | NaN, then clamp |
| [places-module-constant](places-module-constant.kav) | places | positive | math.nan in a module constant |
| [mix-sort](mix-sort.kav) | mix | positive | a list with NaN sorts it last |
| [mix-match-guard](mix-match-guard.kav) | mix | positive | text that isn't a number caught as NaN, skipped by a match guard |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | arithmetic, comparisons and filters with NaN |
| [misuse-decimal](misuse-decimal.kav) | misuse | negative | NaN given to a Decimal |
| n/a | fails | | reading a constant can't fail |
| [recipes-skip-missing-readings](recipes-skip-missing-readings.kav) | recipes | positive | the average of readings without the missing ones |
| [recipes-conversion-rates](recipes-conversion-rates.kav) | recipes | positive | conversion rates with NaN for no visits |
| [recipes-missing-prices](recipes-missing-prices.kav) | recipes | positive | items with no price as NaN |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
| [conformance: math-tau-inf-and-nan](../../../conformance/14-standard-library/math-tau-inf-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
