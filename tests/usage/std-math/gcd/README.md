# std.math.gcd

`math.gcd(a, b)` is the greatest common divisor of two `Int`s; `gcd(0, 0)` is `0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tile-size](basic-tile-size.kav) | basic | positive | gcd of 48 and 36 |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | a call's result |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | gcd inside divisions |
| [chain-is-even](chain-is-even.kav) | chain | positive | gcd, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | primes, a divisor, equal, the largest Int, both zero |
| [misuse-float-arguments](misuse-float-arguments.kav) | misuse | negative | Float arguments |
| n/a | fails |  | the spec names no input that fails |
| [recipes-aspect-ratio](recipes-aspect-ratio.kav) | recipes | positive | a screen's size is reduced to its aspect ratio by the greatest common divisor |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
