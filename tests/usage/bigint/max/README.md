# bigint.max

`b.max(c)` gives the larger of two `BigInt`s; `math.max(b, c)` is the same ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-larger-total](basic-larger-total.kav) | basic | positive | the larger of two values past `Int` |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.max` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression-argument](inputs-expression-argument.kav) | inputs | positive | an expression as the argument |
| n/a | types | | takes and gives only `BigInt`; the other whole numbers are in [int](../../int/README.md) |
| [nest-in-list](nest-in-list.kav) | nest | positive | inside a list literal |
| [chain-then-min](chain-then-min.kav) | chain | positive | max, then min |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda given to `map` |
| [mix-if](mix-if.kav) | mix | positive | an `if` tells which value max picked |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | equal values, one apart, a huge value |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a `Float` argument |
| n/a | fails | | max never panics |
| [recipes-high-score](recipes-high-score.kav) | recipes | positive | the high score over all rounds |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: bigint-has-abs-min-max-and-clamp](../../../conformance/02-types/bigint-has-abs-min-max-and-clamp.kav) | edges | conformance | already a conformance test, linked, not copied |
