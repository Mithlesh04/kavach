# float.fract

`x.fract()` is `x - math.floor(x)`: the part of a float above the whole number at or below it, as WGSL's `fract`, so it is never negative ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). For a negative number too small to hold apart from 1, the subtraction rounds to `1.0`: `(-5e-324).fract()` is `1.0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-half-hour](basic-half-hour.kav) | basic | positive | fract of 7.5 is 0.5 |
| n/a | forms | | one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-float32](types-float32.kav) | types | positive | on a `Float32` |
| [nest-in-conversion](nest-in-conversion.kav) | nest | positive | inside `Int(…)`, as minutes |
| [chain-then-max](chain-then-max.kav) | chain | positive | fract, then max |
| [places-lambda](places-lambda.kav) | places | positive | inside a lambda |
| [mix-if-whole](mix-if-whole.kav) | mix | positive | an if tells a whole number of hours from a part, by comparing fract with 0.0 |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | negatives, the smallest values, the last halves a float holds |
| [misuse-whole-number-result](misuse-whole-number-result.kav) | misuse | negative | the result is a float |
| n/a | fails | | fract never panics; `NaN` and infinities give `NaN` |
| [recipes-hours-and-minutes](recipes-hours-and-minutes.kav) | recipes | positive | hours given as a float are shown as whole hours and minutes |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`fract`) | the same result for a constant and for a parameter |
| [conformance: fract-is-the-part-above-the-floor](../../../conformance/14-standard-library/fract-is-the-part-above-the-floor.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-fract-of-nan-and-infinity-is-nan](../../../conformance/14-standard-library/float-fract-of-nan-and-infinity-is-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
