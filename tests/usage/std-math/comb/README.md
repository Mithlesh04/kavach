# std.math.comb

`math.comb(n, k)` is, for `Int`s not below 0, the ways to choose `k` of `n` things in any order, as an `Int?`: 0 when `k` is above `n`, and `none` when the result doesn't fit in `Int`. A negative `n` or `k` breaks a contract ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-teams](basic-teams.kav) | basic | positive | 3 of 10 |
| [conformance: math-isqrt-comb-and-perm](../../../conformance/14-standard-library/math-isqrt-comb-and-perm.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-comb-and-perm-past-int-are-none](../../../conformance/14-standard-library/math-comb-and-perm-past-int-are-none.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | a call's result |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | Pascal's rule |
| [chain-or-default](chain-or-default.kav) | chain | positive | comb, ??, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-int-optional.cases.toml](../mix-int-optional.cases.toml) | mix | positive, 1 row | the row `comb`: its `Int?` matched with a `none` arm, and read through `?.` and `??` |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `comb`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `comb`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `comb`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `comb`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `comb`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | all, all but one, 0 of 0, k past n, past Int |
| [misuse-optional-as-int](misuse-optional-as-int.kav) | misuse | negative | the optional added to |
| [fails-negative.cases.toml](fails-negative.cases.toml) | fails | failure, 2 rows | a negative n or k |
| [recipes-lottery-odds](recipes-lottery-odds.kav) | recipes | positive | the odds of a lottery where 6 numbers are picked from 49, in any order |
| [recipes-committees](recipes-committees.kav) | recipes | positive | committees picked from a team |
| [recipes-faulty-items](recipes-faulty-items.kav) | recipes | positive | the chance of faulty items in a batch |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 2 rows | negative values known while compiling break the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 2 rows | the same values through parameters: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
