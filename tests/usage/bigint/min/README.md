# bigint.min

`b.min(c)` gives the smaller of two `BigInt`s; `math.min(b, c)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-smaller-total](basic-smaller-total.kav) | basic | positive | the smaller of two values past `Int` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.min` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-argument](inputs-call-argument.kav) | inputs | positive | a call's result as the argument |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-product](nest-in-product.kav) | nest | positive | inside a product |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | min, then abs |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | the smallest total in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | equal values, one apart, a huge negative |
| [misuse-int-argument](misuse-int-argument.kav) | misuse | negative | an `Int` argument |
| n/a | fails | | min never panics |
| [recipes-batches](recipes-batches.kav) | recipes | positive | a huge amount moved in batches of at most a set size |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
