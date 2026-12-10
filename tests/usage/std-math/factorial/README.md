# std.math.factorial

`math.factorial(n)` is `n!` for an `Int` from 0 to 20; larger values don't fit in `Int`, and any `n` outside 0 to 20 breaks its `require`: `factorial(-1)` panics ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-orders](basic-orders.kav) | basic | positive | 6! is 720 |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | the argument by its name, `n:` |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | factorial of a call's result |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | factorials in a quotient |
| [chain-is-even](chain-is-even.kav) | chain | positive | factorial, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-int-match-guard.cases.toml](../mix-int-match-guard.cases.toml) | mix | positive, 1 row | the row `factorial`: matched by literal arms and an arm with a guard |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `factorial`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `factorial`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `factorial`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `factorial`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-while-break.cases.toml](../mix-int-while-break.cases.toml) | mix | positive, 1 row | the row `factorial`: the test of an `if` in a `while` loop that ends with `break` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `factorial`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | 1, 10, 19 |
| [conformance: math-factorial-stops-at-20](../../../conformance/14-standard-library/math-factorial-stops-at-20.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a Float argument |
| [fails-past-twenty](fails-past-twenty.kav) | fails | failure | 21! doesn't fit in Int, which factorial gives, so it panics |
| [recipes-seating](recipes-seating.kav) | recipes | positive | five guests can sit in a row in 5! ways, and round a table in 4! ways |
| [recipes-anagram-count](recipes-anagram-count.kav) | recipes | positive | arrangements of a word's letters |
| [recipes-series-for-e](recipes-series-for-e.kav) | recipes | positive | a series of factorials that nears e |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 2 rows | -1 and 21 known while compiling break the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 1 row | the same value through a parameter: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
