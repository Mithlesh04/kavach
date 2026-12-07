# decimal.abs

`d.abs()` gives the absolute value of a plain `Decimal`, keeping its places. A `Decimal` has no size limit, so it never overflows ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)). `math.abs(d)` is the same ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). A `Decimal<digits: d, places: p>`'s methods are not built yet (2.1), so its case is marked `Known-bug`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-refund](basic-refund.kav) | basic | positive | abs of -19.90 is 19.90 |
| [forms-math-function](forms-math-function.kav) | forms | positive | the method and `math.abs` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-fixed-places](types-fixed-places.kav) | types | positive, known bug | on a `Decimal<digits: 10, places: 2>` |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | inside a sum |
| [chain-then-round](chain-then-round.kav) | chain | positive | abs, then round |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-if](mix-for-if.kav) | mix | positive | counted in a `for` loop with an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | zero with places, tiny and huge values |
| [misuse-into-float](misuse-into-float.kav) | misuse | negative | the result is a `Decimal` |
| n/a | fails | | a `Decimal` has no limit, so abs never panics |
| [recipes-largest-gap](recipes-largest-gap.kav) | recipes | positive | the largest gap between budget and spending |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, a row of the group table | the same result from a known constant and from a parameter |
| [conformance: number-abs-on-every-number-type](../../../conformance/14-standard-library/number-abs-on-every-number-type.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-abs-min-max-clamp-are-the-methods](../../../conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav) | forms | conformance | already a conformance test, linked, not copied |
