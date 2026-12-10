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
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `gcd`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `gcd`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `gcd`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `gcd`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `gcd`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `gcd`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `gcd`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | primes, a divisor, equal, the largest Int, both zero |
| [misuse-float-arguments](misuse-float-arguments.kav) | misuse | negative | Float arguments |
| n/a | fails |  | the spec names no input that fails |
| [recipes-aspect-ratio](recipes-aspect-ratio.kav) | recipes | positive | a screen's size is reduced to its aspect ratio by the greatest common divisor |
| [recipes-simplest-ratios](recipes-simplest-ratios.kav) | recipes | positive | ratios in their simplest form |
| [recipes-largest-tiles](recipes-largest-tiles.kav) | recipes | positive | the largest tiles for a floor |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
