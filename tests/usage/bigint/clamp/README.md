# bigint.clamp

`b.clamp(lo, hi)` gives a `BigInt` limited to `lo..=hi`; `math.clamp(b, lo, hi)` is the same. `lo` above `hi` breaks its contract: a panic ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cap-a-total](basic-cap-a-total.kav) | basic | positive | a huge total capped at the largest `UInt64` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.clamp` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-variable-bounds](inputs-variable-bounds.kav) | inputs | positive | bounds from variables |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-conversion](nest-in-conversion.kav) | nest | positive | inside `Int(…)`, so the conversion can't panic |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | clamp, then abs |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | deposits clamped and added in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | equal bounds, at the high bound, inside |
| [misuse-int-bound](misuse-int-bound.kav) | misuse | negative | an `Int` bound |
| [fails-low-above-high](fails-low-above-high.kav) | fails | failure | `lo` above `hi` panics |
| [recipes-store-as-counter](recipes-store-as-counter.kav) | recipes | positive | a total clamped into `UInt64` before it is stored |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [stages-known-bounds](stages-known-bounds.kav) | stages | negative | known bounds, low above high, are refused while compiling |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
| [conformance: clamp-with-lo-above-hi-panics](../../../conformance/14-standard-library/clamp-with-lo-above-hi-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
