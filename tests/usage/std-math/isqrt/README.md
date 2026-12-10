# std.math.isqrt

`math.isqrt(n)` is, for an `Int` not below 0, the whole square root: the largest whole number whose square is at most `n`, worked out in whole numbers, so exact for every `Int`: `isqrt(17)` is `4`. A negative `n` breaks its contract: a panic ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-grid-side](basic-grid-side.kav) | basic | positive | isqrt(17) is 4 |
| [conformance: math-isqrt-comb-and-perm](../../../conformance/14-standard-library/math-isqrt-comb-and-perm.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | the argument by its name, `n:` |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | isqrt of a call's result |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-is-square](nest-is-square.kav) | nest | positive | isqrt inside a comparison |
| [chain-is-odd](chain-is-odd.kav) | chain | positive | isqrt, then is_odd |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `isqrt`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `isqrt`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `isqrt`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `isqrt`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `isqrt`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `isqrt`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `isqrt`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | around squares, past 53 bits |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a Float argument |
| [fails-negative](fails-negative.kav) | fails | failure | isqrt of a negative number breaks its contract: a panic |
| [conformance: math-isqrt-of-a-negative-number-panics](../../../conformance/14-standard-library/math-isqrt-of-a-negative-number-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-photo-grid](recipes-photo-grid.kav) | recipes | positive | photos are laid out in a grid as near square as their count allows |
| [recipes-perfect-squares](recipes-perfect-squares.kav) | recipes | positive | perfect squares, exact past a Float |
| [recipes-draw-a-disc](recipes-draw-a-disc.kav) | recipes | positive | a disc drawn in text |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 1 row | a negative value known while compiling breaks the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 1 row | the same value through a parameter: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
