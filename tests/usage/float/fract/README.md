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
| [mix-record-method.cases.toml](../mix-record-method.cases.toml) | mix | positive, 1 row | the row `fract`: inside a record's method |
| [mix-dict-of-tuples.cases.toml](../mix-dict-of-tuples.cases.toml) | mix | positive, 1 row | the row `fract`: in tuples kept in a dict, printed whole |
| [mix-lambda-closure.cases.toml](../mix-lambda-closure.cases.toml) | mix | positive, 1 row | the row `fract`: in a lambda that closes over a local |
| [mix-spawn-wait.cases.toml](../mix-spawn-wait.cases.toml) | mix | positive, 1 row | the row `fract`: in two spawned tasks, waited for in order |
| [mix-if-let.cases.toml](../mix-if-let.cases.toml) | mix | positive, 1 row | the row `fract`: under an `if let` with an `else` |
| [mix-optional-chain.cases.toml](../mix-optional-chain.cases.toml) | mix | positive, 1 row | the row `fract`: called through `?.`, with `??` for none |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `fract`: on a union variant's payload in a `match` |
| [mix-named-default.cases.toml](../mix-named-default.cases.toml) | mix | positive, 1 row | the row `fract`: with default and named arguments |
| [mix-module-constant-example.cases.toml](../mix-module-constant-example.cases.toml) | mix | positive, 1 row | the row `fract`: a module constant in an `example` |
| [mix-frozen-list.cases.toml](../mix-frozen-list.cases.toml) | mix | positive, 1 row | the row `fract`: mapped over a frozen list |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `fract`: matched by arms with guards |
| [mix-while-break.cases.toml](../mix-while-break.cases.toml) | mix | positive, 1 row | the row `fract`: the test of a `break` in a `while` loop |
| [mix-error-try.cases.toml](../mix-error-try.cases.toml) | mix | positive, 1 row | the row `fract`: in a function that fails, called with `try`, caught in `main` |
| [mix-block-if.cases.toml](../mix-block-if.cases.toml) | mix | positive, 1 row | the row `fract`: in a block's last value, then an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | negatives, the smallest values, the last halves a float holds |
| [misuse-whole-number-result](misuse-whole-number-result.kav) | misuse | negative | the result is a float |
| n/a | fails | | fract never panics; `NaN` and infinities give `NaN` |
| [recipes-hours-and-minutes](recipes-hours-and-minutes.kav) | recipes | positive | hours given as a float are shown as whole hours and minutes |
| [recipes-animation-frame](recipes-animation-frame.kav) | recipes | positive | the frame of a looping animation |
| [recipes-tile-and-offset](recipes-tile-and-offset.kav) | recipes | positive | a map position as tile and offset |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row (`fract`) | the same result for a constant and for a parameter |
| [conformance: fract-is-the-part-above-the-floor](../../../conformance/14-standard-library/fract-is-the-part-above-the-floor.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: float-fract-of-nan-and-infinity-is-nan](../../../conformance/14-standard-library/float-fract-of-nan-and-infinity-is-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
