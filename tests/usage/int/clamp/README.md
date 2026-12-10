# int.clamp

`x.clamp(lo, hi)` gives `x` limited to `lo..=hi`, for whole numbers of one type. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Floats have their own `clamp`, with the `NaN` rule, in [float/clamp](../../float/clamp/README.md); `math.clamp(x, lo, hi)` is in [std-math/clamp](../../std-math/clamp/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-volume](basic-volume.kav) | basic | positive | 140 limited to 0..=100 |
| [forms-function-form](forms-function-form.kav) | forms | positive | the method and `math.clamp` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-variables](inputs-variables.kav) | inputs | positive | ends from variables, the value from a call |
| n/a | types | | each whole-number type is a row of the edges and fails tables |
| [nest-in-lambda](nest-in-lambda.kav) | nest | positive | clamp inside `map` |
| [chain-then-pow](chain-then-pow.kav) | chain | positive | clamp, then pow |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop, capping hours |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `clamp`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | at each end, equal ends, each type's ends, a range |
| [misuse-one-end](misuse-one-end.kav) | misuse | negative | only one end given |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | lo above hi panics |
| [recipes-progress-percent](recipes-progress-percent.kav) | recipes | positive | a progress percent kept from 0 to 100 |
| [recipes-volume-keys](recipes-volume-keys.kav) | recipes | positive | volume keys kept within 0 to 100 |
| [recipes-star-ratings](recipes-star-ratings.kav) | recipes | positive | star ratings kept within 1 to 5 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `clamp`: knowing the value while compiling changes nothing |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-clamp-keeps-both-ends](../../../conformance/14-standard-library/number-clamp-keeps-both-ends.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: clamp-with-lo-above-hi-panics](../../../conformance/14-standard-library/clamp-with-lo-above-hi-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
