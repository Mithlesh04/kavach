# bigint.abs

`b.abs()` gives the absolute value of a `BigInt`; `math.abs(b)` is the same. A `BigInt` has no smallest value, so unlike `Int`'s, its `abs` never overflows: `abs` of the smallest `Int`, as a `BigInt`, is one past the largest `Int` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-large-debt](basic-large-debt.kav) | basic | positive | abs of a value too large for `Int` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.abs` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a sum |
| [chain-then-min](chain-then-min.kav) | chain | positive | abs, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | sizes added up in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero, -1, the smallest `Int`, past `UInt64` |
| [misuse-into-int](misuse-into-int.kav) | misuse | negative | the result is a `BigInt` |
| n/a | fails | | a `BigInt` has no limit, so abs never panics |
| [recipes-ledger-gap](recipes-ledger-gap.kav) | recipes | positive | the gap between two ledger totals |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
