# float.clamp

`x.clamp(lo, hi)` gives `x` limited to `lo..=hi`, for a `Float` or `Float32`, and `NaN` when any of them is `NaN`. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `clamp` in [int/clamp](../../int/clamp/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-volume](basic-volume.kav) | basic | positive | a volume kept from 0.0 to 1.0 |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-bounds](inputs-variable-bounds.kav) | inputs | positive | bounds from variables |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | clamp inside a subtraction |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | clamp, then abs |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-record-field](mix-record-field.kav) | mix | positive | clamp keeps a record's field in range when a new record is made |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | at each bound, equal bounds, infinities |
| [misuse-one-bound](misuse-one-bound.kav) | misuse | negative | one bound only |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-progress-percent](recipes-progress-percent.kav) | recipes | positive | a progress bar's percent stays from 0 to 100 even when more is done than planned |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`clamp`) | the same result for a constant and for a parameter |
| [conformance: float-min-max-and-clamp](../../../conformance/14-standard-library/float-min-max-and-clamp.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: min-max-and-clamp-give-nan-for-nan](../../../conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
