# float.abs

`x.abs()` gives the absolute value of a `Float` or `Float32`, in its own type. It never panics: `-inf` gives `inf`, and `-0.0` gives `0.0` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Whole numbers have their own `abs` in [int/abs](../../int/abs/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-negative-drift](basic-negative-drift.kav) | basic | positive | abs of -0.125 is 0.125 |
| [forms-function](forms-function.kav) | forms | positive | method and `math` function forms |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | abs of a call's result |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | abs of a difference inside a product |
| [chain-then-min](chain-then-min.kav) | chain | positive | abs, then min |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | a for loop adds up how far each move went, whatever its direction |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | negative zero, minus infinity, the lowest and smallest values |
| [misuse-whole-number-result](misuse-whole-number-result.kav) | misuse | negative | abs keeps the float type |
| n/a | fails | | a float's abs never panics |
| [recipes-within-tolerance](recipes-within-tolerance.kav) | recipes | positive | a machined part passes when it is within a tolerance of its target size |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 2 rows (`abs`, `abs-Float32`) | the same result for a constant and for a parameter |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-abs-on-every-number-type](../../../conformance/14-standard-library/number-abs-on-every-number-type.kav) | basic | conformance | already a conformance test, linked, not copied |
