# std.math.mix

`math.mix(a, b, t)` is for `Float32`, as a `gpu fn`: the point `t` of the way from `a` to `b`, `a + (b - a) * t` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). The cases call it on the CPU, with values whose sums are exact.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-halfway](basic-halfway.kav) | basic | positive | halfway from 10 to 20 |
| n/a | forms | | one form, `math.mix(a, b, t)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | ends and amount from parameters |
| n/a | types | | for `Float32` only; a `Float` is the misuse case |
| [nest-in-mix](nest-in-mix.kav) | nest | positive | mix inside mix |
| [chain-clamp](chain-clamp.kav) | chain | positive | mix, then clamp |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | mix inside a lambda |
| [mix-gpu-fn](mix-gpu-fn.kav) | mix | positive | mix inside a gpu fn |
| [mix-float32-record-method.cases.toml](../mix-float32-record-method.cases.toml) | mix | positive, 1 row | the row `mix`: in a record's method on `Float32` fields, with `if`/`else` in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the ends, past them, three quarters |
| [misuse-float64](misuse-float64.kav) | misuse | negative | a 64-bit Float |
| n/a | fails | | plain arithmetic on `Float32`s: it never panics |
| [recipes-blend-colours](recipes-blend-colours.kav) | recipes | positive | two colours blended a quarter of the way |
| [recipes-crossfade](recipes-crossfade.kav) | recipes | positive | a cross-fade between two songs |
| [recipes-gradient-colour](recipes-gradient-colour.kav) | recipes | positive | a colour gradient between stops |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-smoothstep-and-mix](../../../conformance/14-standard-library/math-smoothstep-and-mix.kav) | basic | conformance | already a conformance test, linked, not copied |
